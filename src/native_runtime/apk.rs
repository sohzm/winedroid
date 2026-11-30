use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::apk::ApkArchive;

use super::load_shared_object;
use super::LoadedObject;

struct LibraryEntry {
    name: String,
    object: &'static LoadedObject,
}

fn apk_path() -> &'static Mutex<Option<PathBuf>> {
    static PATH: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
    PATH.get_or_init(|| Mutex::new(None))
}

fn libraries() -> &'static Mutex<Vec<LibraryEntry>> {
    static LIBRARIES: OnceLock<Mutex<Vec<LibraryEntry>>> = OnceLock::new();
    LIBRARIES.get_or_init(|| Mutex::new(Vec::new()))
}

fn assets() -> &'static Mutex<HashMap<String, std::sync::Arc<Vec<u8>>>> {
    static ASSETS: OnceLock<Mutex<HashMap<String, std::sync::Arc<Vec<u8>>>>> = OnceLock::new();
    ASSETS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(crate) fn set_apk_path(path: &Path) {
    *apk_path()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(path.to_path_buf());
}

pub(crate) fn apk_configured() -> bool {
    apk_path()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .is_some()
}

fn selected_abi_entry(entries: &[crate::apk::ApkEntry]) -> Option<String> {
    let mut abi_names: Vec<String> = entries
        .iter()
        .filter_map(|entry| {
            entry
                .name
                .strip_prefix("lib/")
                .and_then(|rest| rest.split('/').next())
                .map(str::to_owned)
        })
        .collect();
    abi_names.sort();
    abi_names.dedup();
    let inventory = crate::abi::AbiInventory::from_names(&abi_names);
    let host = crate::abi::HostPlatform::detect();
    crate::abi::select_guest_abi(&host, &inventory).map(|abi| abi.as_str().to_owned())
}

pub(crate) fn load_library(name: &str) -> Option<&'static LoadedObject> {
    {
        let libraries = libraries()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(entry) = libraries.iter().find(|entry| entry.name == name) {
            return Some(entry.object);
        }
    }

    let path = apk_path()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()?;
    let mut archive = ApkArchive::open(&path).ok()?;
    let entries = archive.entries().ok()?;
    let abi = selected_abi_entry(&entries)?;
    let entry_name = format!("lib/{abi}/lib{name}.so");
    let bytes = archive.read_required_file(&entry_name).ok()?;
    let object = match load_shared_object(&bytes, true) {
        Ok(object) => object,
        Err(error) => {
            eprintln!("native runtime: failed to load {entry_name}: {error}");
            return None;
        }
    };
    let object: &'static LoadedObject = Box::leak(Box::new(object));
    if let Some(address) = object.symbol("JNI_OnLoad") {
        let jni_on_load: unsafe extern "C" fn(
            *mut std::os::raw::c_void,
            *mut std::os::raw::c_void,
        ) -> i32 = unsafe { std::mem::transmute(address) };
        let version = unsafe { jni_on_load(super::java_vm_pointer(), std::ptr::null_mut()) };
        if version < super::JNI_VERSION_1_4 {
            return None;
        }
    }
    libraries()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(LibraryEntry {
            name: name.to_owned(),
            object,
        });
    Some(object)
}

pub(crate) fn load_library_for_file(file_name: &str) -> Option<usize> {
    let name = file_name
        .rsplit('/')
        .next()?
        .strip_prefix("lib")?
        .strip_suffix(".so")?;
    load_library(name)?;
    library_handle(name)
}

pub(crate) fn library_handle(name: &str) -> Option<usize> {
    let libraries = libraries()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    libraries
        .iter()
        .position(|entry| entry.name == name)
        .map(|index| index + 1)
}

pub(crate) fn symbol_in_handle(handle: usize, name: &str) -> Option<usize> {
    let libraries = libraries()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    libraries.get(handle.checked_sub(1)?)?.object.symbol(name)
}

pub(crate) fn symbol_in_any_library(name: &str) -> Option<usize> {
    let libraries = libraries()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    libraries.iter().find_map(|entry| entry.object.symbol(name))
}

pub(crate) fn open_asset(name: &str) -> Option<std::sync::Arc<Vec<u8>>> {
    if let Some(bytes) = assets()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(name)
    {
        return Some(bytes.clone());
    }

    let path = apk_path()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()?;
    let mut archive = ApkArchive::open(&path).ok()?;
    let entry_name = format!("assets/{name}");
    let bytes = std::sync::Arc::new(archive.read_required_file(&entry_name).ok()?);
    assets()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(name.to_owned(), bytes.clone());
    Some(bytes)
}
