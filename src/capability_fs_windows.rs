use std::ffi::{CStr, CString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

static TEMPORARY_FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct Directory {
    root: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataKind {
    File,
    Directory,
    Symlink,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata {
    pub kind: MetadataKind,
    pub len: u64,
    pub modified_millis: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeStats {
    pub block_size: u64,
    pub total_blocks: u64,
    pub free_blocks: u64,
    pub available_blocks: u64,
}

impl Directory {
    pub fn open_ambient(path: &Path) -> io::Result<Self> {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                "path is not a directory",
            ));
        }
        Ok(Self {
            root: path.to_path_buf(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    pub fn open_child(&self, name: &CStr) -> io::Result<Self> {
        let segment = validate_leaf_component(name)?;
        let child = self.root.join(segment);
        let meta = fs::symlink_metadata(&child)?;
        if !meta.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                "child is not a directory",
            ));
        }
        Ok(Self { root: child })
    }

    pub fn volume_stats(&self, components: &[CString]) -> io::Result<VolumeStats> {
        let path = self.resolve(components)?;
        let query_dir = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(&self.root).to_path_buf()
        };
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = query_dir
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        #[link(name = "kernel32")]
        extern "system" {
            fn GetDiskFreeSpaceExW(
                lp_directory_name: *const u16,
                lp_free_bytes_available_to_caller: *mut u64,
                lp_total_number_of_bytes: *mut u64,
                lp_total_number_of_free_bytes: *mut u64,
            ) -> i32;
        }
        let mut available_bytes = 0u64;
        let mut total_bytes = 0u64;
        let mut free_bytes = 0u64;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut available_bytes,
                &mut total_bytes,
                &mut free_bytes,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        let block_size = 4096u64;
        Ok(VolumeStats {
            block_size,
            total_blocks: total_bytes / block_size,
            free_blocks: free_bytes / block_size,
            available_blocks: available_bytes / block_size,
        })
    }

    pub fn metadata(&self, components: &[CString]) -> io::Result<Metadata> {
        let path = self.resolve(components)?;
        let meta = fs::symlink_metadata(&path)?;
        Ok(metadata_from_std(&meta))
    }

    pub fn can_access(&self, components: &[CString], write: bool) -> io::Result<bool> {
        let path = match self.resolve(components) {
            Ok(p) => p,
            Err(_) => return Ok(false),
        };
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(_) => return Ok(false),
        };
        if meta.file_type().is_symlink() {
            return Ok(false);
        }
        if write {
            Ok(!meta.permissions().readonly())
        } else {
            Ok(true)
        }
    }

    pub fn open_read(&self, components: &[CString]) -> io::Result<File> {
        let path = self.resolve_leaf(components)?;
        File::open(path).map_err(normalize_io_error)
    }

    pub fn read(&self, components: &[CString]) -> io::Result<Vec<u8>> {
        let path = self.resolve_leaf(components)?;
        fs::read(path).map_err(normalize_io_error)
    }

    pub fn open_truncate(&self, components: &[CString]) -> io::Result<File> {
        let path = self.resolve_leaf(components)?;
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .map_err(normalize_io_error)
    }

    pub fn open_append(&self, components: &[CString]) -> io::Result<File> {
        let path = self.resolve_leaf(components)?;
        OpenOptions::new()
            .write(true)
            .append(true)
            .open(path)
            .map_err(normalize_io_error)
    }

    pub fn create_new(&self, components: &[CString]) -> io::Result<File> {
        let path = self.resolve_leaf(components)?;
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(normalize_io_error)
    }

    pub fn mkdir(&self, components: &[CString]) -> io::Result<()> {
        let path = self.resolve_leaf(components)?;
        fs::create_dir(path)
    }

    pub fn mkdir_all(&self, components: &[CString]) -> io::Result<bool> {
        let path = self.resolve(components)?;
        if path.exists() {
            return Ok(false);
        }
        fs::create_dir_all(path)?;
        Ok(true)
    }

    pub fn remove(&self, components: &[CString]) -> io::Result<()> {
        let path = self.resolve_leaf(components)?;
        let meta = fs::symlink_metadata(&path)?;
        if meta.is_dir() {
            fs::remove_dir(path)
        } else {
            fs::remove_file(path)
        }
    }

    pub fn rename(
        &self,
        from_components: &[CString],
        to: &Directory,
        to_components: &[CString],
    ) -> io::Result<()> {
        let from = self.resolve_leaf(from_components)?;
        let dest = to.resolve_leaf(to_components)?;
        fs::rename(from, dest)
    }

    pub fn rename_noreplace(
        &self,
        from_components: &[CString],
        to: &Directory,
        to_components: &[CString],
    ) -> io::Result<()> {
        let from = self.resolve_leaf(from_components)?;
        let dest = to.resolve_leaf(to_components)?;
        if dest.exists() {
            return Err(io::Error::from(io::ErrorKind::AlreadyExists));
        }
        fs::rename(from, dest)
    }

    pub fn read_dir_names(&self, components: &[CString]) -> io::Result<Vec<String>> {
        let path = self.resolve(components)?;
        let mut names = Vec::new();
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            if let Some(name) = entry.file_name().to_str() {
                if name != "." && name != ".." {
                    names.push(name.to_owned());
                }
            }
        }
        Ok(names)
    }

    pub fn atomic_replace(&self, components: &[CString], bytes: &[u8]) -> io::Result<()> {
        let dest = self.resolve_leaf(components)?;
        let parent = dest
            .parent()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing parent"))?;
        let seq = TEMPORARY_FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temp_path = parent.join(format!(".winedroid-tmp-{}-{seq}", std::process::id()));
        let result = (|| {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp_path)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
            if dest.exists() {
                let _ = fs::remove_file(&dest);
            }
            fs::rename(&temp_path, &dest)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp_path);
        }
        result
    }

    pub fn parent_directory_and_leaf(
        &self,
        components: &[CString],
    ) -> io::Result<(Directory, CString)> {
        if components.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "empty path components",
            ));
        }
        let parent_path = self.resolve(&components[..components.len() - 1])?;
        let leaf = components.last().expect("non-empty").clone();
        let _ = validate_leaf_component(&leaf)?;
        Ok((Directory { root: parent_path }, leaf))
    }

    fn resolve(&self, components: &[CString]) -> io::Result<PathBuf> {
        let mut depth: usize = 0;
        let mut out = self.root.clone();
        for component in components {
            let s = component
                .to_str()
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "non-UTF-8 component"))?;
            if s.is_empty() || s.contains('/') || s.contains('\\') {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid path component",
                ));
            }
            if s == "." {
                let meta = fs::symlink_metadata(&out).map_err(normalize_io_error)?;
                if !meta.is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::NotADirectory,
                        "Not a directory",
                    ));
                }
            } else if s == ".." {
                let meta = fs::symlink_metadata(&out).map_err(normalize_io_error)?;
                if !meta.is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::NotADirectory,
                        "Not a directory",
                    ));
                }
                if depth == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "path escapes directory root",
                    ));
                }
                depth -= 1;
                out.pop();
            } else {
                depth += 1;
                out.push(s);
            }
        }
        Ok(out)
    }

    fn resolve_leaf(&self, components: &[CString]) -> io::Result<PathBuf> {
        if components.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected leaf path",
            ));
        }
        self.resolve(components)
    }
}

fn normalize_io_error(error: io::Error) -> io::Error {
    match error.kind() {
        io::ErrorKind::NotFound => {
            io::Error::new(io::ErrorKind::NotFound, "No such file or directory")
        }
        _ => error,
    }
}

fn validate_leaf_component(name: &CStr) -> io::Result<&str> {
    let s = name
        .to_str()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "non-UTF-8 leaf"))?;
    if s.is_empty() || s == "." || s == ".." || s.contains('/') || s.contains('\\') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid leaf component",
        ));
    }
    Ok(s)
}

fn metadata_from_std(meta: &fs::Metadata) -> Metadata {
    let kind = if meta.file_type().is_symlink() {
        MetadataKind::Symlink
    } else if meta.is_dir() {
        MetadataKind::Directory
    } else if meta.is_file() {
        MetadataKind::File
    } else {
        MetadataKind::Other
    };
    let modified_millis = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Metadata {
        kind,
        len: meta.len(),
        modified_millis,
    }
}
