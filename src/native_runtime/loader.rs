use std::collections::HashMap;
use std::os::raw::c_void;

use crate::error::{Result, WinedroidError};

use super::reloc::{
    decode_packed_relocations, Relocation, R_X86_64_GLOB_DAT, R_X86_64_JUMP_SLOT, R_X86_64_RELATIVE,
};
use super::shims;

const ELF_HEADER_SIZE: usize = 0x40;
const PROGRAM_HEADER_SIZE: usize = 0x38;
const SECTION_HEADER_SIZE: usize = 0x40;
const SYMBOL_SIZE: usize = 0x18;
const RELA_SIZE: usize = 0x18;
const PAGE_SIZE: usize = 0x1000;

const PT_LOAD: u32 = 1;
const PT_DYNAMIC: u32 = 2;
const PT_GNU_RELRO: u32 = 0x6474_e552;
const PF_X: u32 = 1;
const PF_W: u32 = 2;
const PF_R: u32 = 4;

const SHT_DYNSYM: u32 = 11;

const DT_NULL: u64 = 0;
const DT_PLTRELSZ: u64 = 2;
const DT_STRTAB: u64 = 5;
const DT_SYMTAB: u64 = 6;
const DT_RELA: u64 = 7;
const DT_RELASZ: u64 = 8;
const DT_STRSZ: u64 = 10;
const DT_SYMENT: u64 = 11;
const DT_INIT: u64 = 12;
const DT_JMPREL: u64 = 23;
const DT_PLTREL: u64 = 20;
const DT_INIT_ARRAY: u64 = 25;
const DT_INIT_ARRAYSZ: u64 = 27;
const DT_RELAENT: u64 = 9;
const DT_ANDROID_RELA: u64 = 0x6000_0011;
const DT_ANDROID_RELASZ: u64 = 0x6000_0012;

const SHN_UNDEF: u16 = 0;
const SHN_ABS: u16 = 0xfff1;
const STB_WEAK: u8 = 2;

const EM_X86_64: u16 = 62;
const EM_AARCH64: u16 = 183;

#[cfg(target_arch = "x86_64")]
const HOST_ELF_MACHINE: u16 = EM_X86_64;
#[cfg(target_arch = "aarch64")]
const HOST_ELF_MACHINE: u16 = EM_AARCH64;

const R_X86_64_64: u32 = 1;
const R_X86_64_PC32: u32 = 2;
const R_X86_64_32: u32 = 10;
const R_X86_64_32S: u32 = 11;
const R_X86_64_IRELATIVE: u32 = 37;

const R_AARCH64_ABS64: u32 = 257;
const R_AARCH64_ABS32: u32 = 258;
const R_AARCH64_PREL32: u32 = 261;
const R_AARCH64_GLOB_DAT: u32 = 1025;
const R_AARCH64_JUMP_SLOT: u32 = 1026;
const R_AARCH64_RELATIVE: u32 = 1027;
const R_AARCH64_IRELATIVE: u32 = 1032;

#[derive(Debug, Clone, Copy)]
struct ProgramHeader {
    kind: u32,
    flags: u32,
    offset: u64,
    vaddr: u64,
    filesz: u64,
    memsz: u64,
}

#[derive(Debug, Clone, Copy)]
struct SectionHeader {
    kind: u32,
    addr: u64,
    offset: u64,
    size: u64,
    entsize: u64,
}

#[derive(Debug, Clone, Copy)]
struct DynamicEntry {
    tag: u64,
    value: u64,
}

#[derive(Debug, Clone, Copy)]
struct Symbol {
    name_offset: u32,
    info: u8,
    section_index: u16,
    value: u64,
}

pub(crate) struct LoadedObject {
    base: usize,
    map_length: usize,
    symbols: HashMap<String, usize>,
    pub(crate) init_array_length: usize,
}

impl LoadedObject {
    pub(crate) fn symbol(&self, name: &str) -> Option<usize> {
        self.symbols.get(name).copied()
    }
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| WinedroidError::new("ELF read past end of file"))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| WinedroidError::new("ELF read past end of file"))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_u64(bytes: &[u8], offset: usize) -> Result<u64> {
    let slice = bytes
        .get(offset..offset + 8)
        .ok_or_else(|| WinedroidError::new("ELF read past end of file"))?;
    Ok(u64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}

fn align_down(value: u64, alignment: u64) -> u64 {
    value & !(alignment - 1)
}

fn align_up(value: u64, alignment: u64) -> u64 {
    (value + alignment - 1) & !(alignment - 1)
}

pub(crate) fn load_shared_object(bytes: &[u8], run_initializers: bool) -> Result<LoadedObject> {
    if bytes.len() < ELF_HEADER_SIZE || &bytes[..4] != b"\x7fELF" {
        return Err(WinedroidError::new("not an ELF image"));
    }
    if bytes[4] != 2 || bytes[5] != 1 {
        return Err(WinedroidError::new(
            "only little-endian ELF64 shared objects are supported",
        ));
    }
    let object_type = read_u16(bytes, 0x10)?;
    if object_type != 3 {
        return Err(WinedroidError::new(format!(
            "ELF type {object_type} is not a shared object"
        )));
    }
    let machine = read_u16(bytes, 0x12)?;
    if machine != HOST_ELF_MACHINE {
        return Err(WinedroidError::new(format!(
            "ELF machine {machine} does not match the host ELF machine {HOST_ELF_MACHINE}"
        )));
    }

    let program_offset = read_u64(bytes, 0x20)? as usize;
    let program_entry_size = read_u16(bytes, 0x36)? as usize;
    let program_count = read_u16(bytes, 0x38)? as usize;
    let section_offset = read_u64(bytes, 0x28)? as usize;
    let section_entry_size = read_u16(bytes, 0x3a)? as usize;
    let section_count = read_u16(bytes, 0x3c)? as usize;

    let mut program_headers = Vec::with_capacity(program_count);
    for index in 0..program_count {
        let offset = program_offset + index * program_entry_size;
        program_headers.push(ProgramHeader {
            kind: read_u32(bytes, offset)?,
            flags: read_u32(bytes, offset + 4)?,
            offset: read_u64(bytes, offset + 8)?,
            vaddr: read_u64(bytes, offset + 0x10)?,
            filesz: read_u64(bytes, offset + 0x20)?,
            memsz: read_u64(bytes, offset + 0x28)?,
        });
    }

    let mut section_headers = Vec::with_capacity(section_count);
    for index in 0..section_count {
        let offset = section_offset + index * section_entry_size;
        section_headers.push(SectionHeader {
            kind: read_u32(bytes, offset + 4)?,
            addr: read_u64(bytes, offset + 0x10)?,
            offset: read_u64(bytes, offset + 0x18)?,
            size: read_u64(bytes, offset + 0x20)?,
            entsize: read_u64(bytes, offset + 0x38)?,
        });
    }

    let loads: Vec<ProgramHeader> = program_headers
        .iter()
        .copied()
        .filter(|header| header.kind == PT_LOAD)
        .collect();
    if loads.is_empty() {
        return Err(WinedroidError::new("ELF image has no loadable segments"));
    }

    let min_vaddr = loads
        .iter()
        .map(|header| align_down(header.vaddr, PAGE_SIZE as u64))
        .min()
        .expect("loads are not empty");
    let max_vaddr = loads
        .iter()
        .map(|header| header.vaddr.saturating_add(header.memsz))
        .max()
        .expect("loads are not empty");
    let map_length = align_up(max_vaddr - min_vaddr, PAGE_SIZE as u64) as usize;

    let mapped = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            map_length,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            -1,
            0,
        )
    };
    if mapped == libc::MAP_FAILED {
        return Err(WinedroidError::new(format!(
            "mmap of {} bytes failed: {}",
            map_length,
            std::io::Error::last_os_error()
        )));
    }
    let base = mapped as usize;
    let load_bias = base as i64 - min_vaddr as i64;

    for header in &loads {
        let destination = (header.vaddr as i64 + load_bias) as usize;
        let source_start = header.offset as usize;
        let source_end = source_start
            .checked_add(header.filesz as usize)
            .ok_or_else(|| WinedroidError::new("ELF segment overflows"))?;
        let source = bytes
            .get(source_start..source_end)
            .ok_or_else(|| WinedroidError::new("ELF segment extends past end of file"))?;
        unsafe {
            std::ptr::copy_nonoverlapping(source.as_ptr(), destination as *mut u8, source.len());
        }
        let zero_start = destination + source.len();
        let zero_length = (header.memsz - header.filesz) as usize;
        if zero_length > 0 {
            unsafe {
                std::ptr::write_bytes(zero_start as *mut u8, 0, zero_length);
            }
        }
    }

    let dynamic_vaddr = program_headers
        .iter()
        .find(|header| header.kind == PT_DYNAMIC)
        .map(|header| header.vaddr)
        .ok_or_else(|| WinedroidError::new("ELF image has no dynamic segment"))?;
    let dynamic_address = (dynamic_vaddr as i64 + load_bias) as usize;
    let mut dynamic = Vec::new();
    let mut cursor = dynamic_address;
    loop {
        let tag = unsafe { std::ptr::read_unaligned(cursor as *const u64) };
        let value = unsafe { std::ptr::read_unaligned((cursor + 8) as *const u64) };
        cursor += 16;
        if tag == DT_NULL {
            break;
        }
        dynamic.push(DynamicEntry { tag, value });
    }

    let dynamic_value = |wanted: u64| {
        dynamic
            .iter()
            .find(|entry| entry.tag == wanted)
            .map(|entry| entry.value)
    };

    let strtab = dynamic_value(DT_STRTAB)
        .ok_or_else(|| WinedroidError::new("ELF image has no dynamic string table"))?;
    let strtab_address = (strtab as i64 + load_bias) as usize;
    let strtab_size = dynamic_value(DT_STRSZ).unwrap_or(0) as usize;
    if strtab_size == 0 {
        return Err(WinedroidError::new(
            "ELF image has an empty dynamic string table",
        ));
    }
    let strtab_bytes =
        unsafe { std::slice::from_raw_parts(strtab_address as *const u8, strtab_size) };
    let string_at = |offset: u32| -> Option<String> {
        let start = offset as usize;
        if start >= strtab_bytes.len() {
            return None;
        }
        let end = strtab_bytes[start..]
            .iter()
            .position(|byte| *byte == 0)
            .map(|position| start + position)?;
        Some(String::from_utf8_lossy(&strtab_bytes[start..end]).into_owned())
    };

    let symbol_size = dynamic_value(DT_SYMENT).unwrap_or(SYMBOL_SIZE as u64) as usize;
    if symbol_size != SYMBOL_SIZE {
        return Err(WinedroidError::new(format!(
            "unsupported ELF symbol entry size {symbol_size}"
        )));
    }
    let symbol_table = dynamic_value(DT_SYMTAB)
        .ok_or_else(|| WinedroidError::new("ELF image has no dynamic symbol table"))?;
    let symbol_address = (symbol_table as i64 + load_bias) as usize;
    let symbol_section = section_headers
        .iter()
        .find(|section| section.kind == SHT_DYNSYM)
        .ok_or_else(|| WinedroidError::new("ELF image has no .dynsym section"))?;
    let symbol_count = (symbol_section.size / SYMBOL_SIZE as u64) as usize;

    let mut symbols: HashMap<String, usize> = HashMap::new();
    let mut dynamic_symbols = Vec::with_capacity(symbol_count);
    for index in 0..symbol_count {
        let offset = symbol_address + index * SYMBOL_SIZE;
        let symbol = Symbol {
            name_offset: unsafe { std::ptr::read_unaligned(offset as *const u32) },
            info: unsafe { std::ptr::read_unaligned((offset + 4) as *const u8) },
            section_index: unsafe { std::ptr::read_unaligned((offset + 6) as *const u16) },
            value: unsafe { std::ptr::read_unaligned((offset + 8) as *const u64) },
        };
        dynamic_symbols.push(symbol);
        if symbol.section_index == SHN_UNDEF || symbol.name_offset == 0 {
            continue;
        }
        let Some(name) = string_at(symbol.name_offset) else {
            continue;
        };
        let address = if symbol.section_index == SHN_ABS {
            symbol.value as usize
        } else {
            (symbol.value as i64 + load_bias) as usize
        };
        symbols.insert(name, address);
    }

    {
        let mut external_symbols: HashMap<String, usize> = HashMap::new();
        let mut resolve_symbol = |index: u32| -> Result<usize> {
            let Some(symbol) = dynamic_symbols.get(index as usize).copied() else {
                return Err(WinedroidError::new(format!(
                    "relocation references symbol {index} outside the dynamic symbol table"
                )));
            };
            if let Some(name) = string_at(symbol.name_offset) {
                if let Some(address) = symbols.get(&name) {
                    return Ok(*address);
                }
                if let Some(address) = external_symbols.get(&name) {
                    return Ok(*address);
                }
                if let Some(address) = shims::resolve(&name) {
                    external_symbols.insert(name, address);
                    return Ok(address);
                }
                if symbol.section_index == SHN_UNDEF && (symbol.info >> 4) == STB_WEAK {
                    return Ok(0);
                }
                return Err(WinedroidError::new(format!(
                    "unresolved native symbol `{name}`"
                )));
            }
            if symbol.value != 0 {
                return Ok((symbol.value as i64 + load_bias) as usize);
            }
            Err(WinedroidError::new(format!(
                "relocation references unnamed symbol {index}"
            )))
        };

        let target_address = |offset: u64| -> usize { (offset as i64 + load_bias) as usize };

        let mut apply = |relocation: Relocation| -> Result<()> {
            let target = target_address(relocation.offset);
            match relocation.kind {
                R_X86_64_RELATIVE => unsafe {
                    std::ptr::write_unaligned(
                        target as *mut u64,
                        (load_bias + relocation.addend) as u64,
                    );
                },
                R_X86_64_GLOB_DAT | R_X86_64_JUMP_SLOT => {
                    let address = resolve_symbol(relocation.symbol)? as i64;
                    unsafe {
                        std::ptr::write_unaligned(target as *mut u64, address as u64);
                    }
                }
                R_X86_64_64 => {
                    let address = resolve_symbol(relocation.symbol)? as i64;
                    let value = address.wrapping_add(relocation.addend);
                    unsafe {
                        std::ptr::write_unaligned(target as *mut u64, value as u64);
                    }
                }
                R_X86_64_32 => {
                    let address = resolve_symbol(relocation.symbol)? as i64;
                    let value = address.wrapping_add(relocation.addend);
                    unsafe {
                        std::ptr::write_unaligned(target as *mut u32, value as u32);
                    }
                }
                R_X86_64_32S => {
                    let address = resolve_symbol(relocation.symbol)? as i64;
                    let value = address.wrapping_add(relocation.addend);
                    unsafe {
                        std::ptr::write_unaligned(target as *mut i32, value as i32);
                    }
                }
                R_X86_64_PC32 | R_AARCH64_PREL32 => {
                    let address = resolve_symbol(relocation.symbol)? as i64;
                    let value = address
                        .wrapping_add(relocation.addend)
                        .wrapping_sub(target as i64);
                    unsafe {
                        std::ptr::write_unaligned(target as *mut i32, value as i32);
                    }
                }
                R_AARCH64_GLOB_DAT | R_AARCH64_JUMP_SLOT => {
                    let address = resolve_symbol(relocation.symbol)? as i64;
                    unsafe {
                        std::ptr::write_unaligned(target as *mut u64, address as u64);
                    }
                }
                R_AARCH64_RELATIVE => unsafe {
                    std::ptr::write_unaligned(
                        target as *mut u64,
                        (load_bias + relocation.addend) as u64,
                    );
                },
                R_AARCH64_ABS64 => {
                    let address = resolve_symbol(relocation.symbol)? as i64;
                    let value = address.wrapping_add(relocation.addend);
                    unsafe {
                        std::ptr::write_unaligned(target as *mut u64, value as u64);
                    }
                }
                R_AARCH64_ABS32 => {
                    let address = resolve_symbol(relocation.symbol)? as i64;
                    let value = address.wrapping_add(relocation.addend);
                    unsafe {
                        std::ptr::write_unaligned(target as *mut u32, value as u32);
                    }
                }
                R_X86_64_IRELATIVE | R_AARCH64_IRELATIVE => {
                    let resolver = (load_bias + relocation.addend) as usize;
                    let resolver: unsafe extern "C" fn() -> usize =
                        unsafe { std::mem::transmute(resolver) };
                    let address = unsafe { resolver() };
                    unsafe {
                        std::ptr::write_unaligned(target as *mut u64, address as u64);
                    }
                }
                other => {
                    return Err(WinedroidError::new(format!(
                        "unsupported ELF relocation type {other} for machine {machine}"
                    )));
                }
            }
            Ok(())
        };

        if let (Some(rela), Some(size)) = (dynamic_value(DT_RELA), dynamic_value(DT_RELASZ)) {
            let rela_address = (rela as i64 + load_bias) as usize;
            for index in 0..(size / RELA_SIZE as u64) as usize {
                let offset = rela_address + index * RELA_SIZE;
                apply(Relocation {
                    offset: unsafe { std::ptr::read_unaligned(offset as *const u64) },
                    kind: (unsafe { std::ptr::read_unaligned((offset + 8) as *const u64) }
                        & 0xffff_ffff) as u32,
                    symbol: ((unsafe { std::ptr::read_unaligned((offset + 8) as *const u64) })
                        >> 32) as u32,
                    addend: unsafe { std::ptr::read_unaligned((offset + 16) as *const i64) },
                })?;
            }
        }

        if let (Some(packed), Some(size)) = (
            dynamic_value(DT_ANDROID_RELA),
            dynamic_value(DT_ANDROID_RELASZ),
        ) {
            let packed_address = (packed as i64 + load_bias) as usize;
            let packed_bytes =
                unsafe { std::slice::from_raw_parts(packed_address as *const u8, size as usize) };
            for relocation in decode_packed_relocations(packed_bytes)? {
                apply(relocation)?;
            }
        }

        if let (Some(jmprel), Some(size)) = (dynamic_value(DT_JMPREL), dynamic_value(DT_PLTRELSZ)) {
            let rela_type = dynamic_value(DT_PLTREL).unwrap_or(DT_RELA);
            if rela_type != DT_RELA {
                return Err(WinedroidError::new(
                    "only RELA PLT relocations are supported",
                ));
            }
            let jmprel_address = (jmprel as i64 + load_bias) as usize;
            for index in 0..(size / RELA_SIZE as u64) as usize {
                let offset = jmprel_address + index * RELA_SIZE;
                let info = unsafe { std::ptr::read_unaligned((offset + 8) as *const u64) };
                apply(Relocation {
                    offset: unsafe { std::ptr::read_unaligned(offset as *const u64) },
                    kind: (info & 0xffff_ffff) as u32,
                    symbol: (info >> 32) as u32,
                    addend: unsafe { std::ptr::read_unaligned((offset + 16) as *const i64) },
                })?;
            }
        }

        if dynamic_value(DT_RELAENT).is_some_and(|size| size != RELA_SIZE as u64) {
            return Err(WinedroidError::new("unsupported RELA entry size"));
        }
    }

    for header in &loads {
        let start = align_down(header.vaddr, PAGE_SIZE as u64);
        let end = align_up(header.vaddr + header.memsz, PAGE_SIZE as u64);
        let mut protection = libc::PROT_READ;
        if header.flags & PF_W != 0 {
            protection |= libc::PROT_WRITE;
        }
        if header.flags & PF_X != 0 {
            protection |= libc::PROT_EXEC;
        }
        unsafe {
            libc::mprotect(
                (start as i64 + load_bias) as *mut c_void,
                (end - start) as usize,
                protection,
            );
        }
    }

    for header in program_headers
        .iter()
        .filter(|header| header.kind == PT_GNU_RELRO)
    {
        let start = align_down(header.vaddr, PAGE_SIZE as u64);
        let end = align_up(header.vaddr + header.memsz, PAGE_SIZE as u64);
        unsafe {
            libc::mprotect(
                (start as i64 + load_bias) as *mut c_void,
                (end - start) as usize,
                libc::PROT_READ,
            );
        }
    }

    let mut init_array_length = 0usize;
    if run_initializers {
        if let Some(init) = dynamic_value(DT_INIT) {
            let address = (init as i64 + load_bias) as usize;
            let function: unsafe extern "C" fn() = unsafe { std::mem::transmute(address) };
            unsafe { function() };
        }
        if let (Some(array), Some(size)) =
            (dynamic_value(DT_INIT_ARRAY), dynamic_value(DT_INIT_ARRAYSZ))
        {
            let count = (size / 8) as usize;
            init_array_length = count;
            for index in 0..count {
                let entry = (array as i64 + load_bias) as usize + index * 8;
                let function = unsafe { std::ptr::read_unaligned(entry as *const usize) };
                if function == 0 || function == usize::MAX {
                    continue;
                }
                let function: unsafe extern "C" fn() = unsafe { std::mem::transmute(function) };
                unsafe { function() };
            }
        }
    }

    Ok(LoadedObject {
        base,
        map_length,
        symbols,
        init_array_length,
    })
}

#[cfg(test)]
mod tests {
    use std::os::raw::c_void;

    #[test]
    #[ignore]
    fn spike_loads_android_shared_object() {
        let Ok(path) = std::env::var("WINEDROID_NATIVE_SPIKE_SO") else {
            return;
        };
        let bytes = std::fs::read(&path).expect("read shared object");
        let run_initializers = std::env::var("WINEDROID_NATIVE_SPIKE_SKIP_INIT").is_err();
        let object = crate::native_runtime::load_shared_object(&bytes, run_initializers)
            .expect("load shared object");
        eprintln!(
            "native spike: loaded base={:#x} init_array={} jni_on_load={:?}",
            object.base,
            object.init_array_length,
            object.symbol("JNI_OnLoad")
        );
        if let Some(address) = object.symbol("JNI_OnLoad") {
            let jni_on_load: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32 =
                unsafe { std::mem::transmute(address) };
            let version = unsafe {
                jni_on_load(
                    crate::native_runtime::java_vm_pointer(),
                    std::ptr::null_mut(),
                )
            };
            eprintln!(
                "native spike: JNI_OnLoad -> {:#x}, registered {} natives",
                version,
                crate::native_runtime::jni::registered().len()
            );
            if let Some(function) = crate::native_runtime::find_native(
                "io/flutter/embedding/engine/FlutterJNI",
                "nativePrefetchDefaultFontManager",
                "()V",
            ) {
                let arguments = [
                    crate::native_runtime::environment_pointer() as u64,
                    crate::native_runtime::class_reference(
                        "Lio/flutter/embedding/engine/FlutterJNI;",
                    ) as u64,
                ];
                let result = crate::native_runtime::invoke_native(function, &arguments);
                eprintln!("native spike: nativePrefetchDefaultFontManager -> {result:?}");
            }
        }
    }
}
