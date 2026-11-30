use std::collections::HashMap;
use std::os::raw::c_void;
use std::sync::{Mutex, OnceLock};

/// Host memory behind a `java.nio.ByteBuffer`, so native code can address it
/// through `GetDirectBufferAddress` while the DEX side keeps its own position
/// and limit.
struct DirectMemory {
    bytes: Box<[u8]>,
}

fn buffers() -> &'static Mutex<HashMap<String, DirectMemory>> {
    static BUFFERS: OnceLock<Mutex<HashMap<String, DirectMemory>>> = OnceLock::new();
    BUFFERS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(crate) fn create(identity: &str, capacity: usize) {
    buffers()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(
            identity.to_owned(),
            DirectMemory {
                bytes: vec![0; capacity].into_boxed_slice(),
            },
        );
}

pub(crate) fn create_with_bytes(identity: &str, bytes: Vec<u8>) {
    buffers()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(
            identity.to_owned(),
            DirectMemory {
                bytes: bytes.into_boxed_slice(),
            },
        );
}

pub(crate) fn capacity(identity: &str) -> Option<usize> {
    buffers()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(identity)
        .map(|memory| memory.bytes.len())
}

pub(crate) fn pointer(identity: &str) -> *mut c_void {
    buffers()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get_mut(identity)
        .map(|memory| memory.bytes.as_mut_ptr().cast())
        .unwrap_or(std::ptr::null_mut())
}

pub(crate) fn read(identity: &str, offset: usize, length: usize) -> Option<Vec<u8>> {
    let buffers = buffers()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let memory = buffers.get(identity)?;
    let end = offset.checked_add(length)?;
    memory.bytes.get(offset..end).map(<[u8]>::to_vec)
}

pub(crate) fn write(identity: &str, offset: usize, data: &[u8]) -> bool {
    let mut buffers = buffers()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(memory) = buffers.get_mut(identity) else {
        return false;
    };
    let Some(end) = offset.checked_add(data.len()) else {
        return false;
    };
    let Some(target) = memory.bytes.get_mut(offset..end) else {
        return false;
    };
    target.copy_from_slice(data);
    true
}
