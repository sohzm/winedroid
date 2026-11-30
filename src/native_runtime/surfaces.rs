use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Clone)]
pub(crate) struct SurfaceFrame {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) rgba: Vec<u8>,
}

pub(crate) struct NativeWindow {
    pub(crate) identity: String,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) format: i32,
    pub(crate) locked: Option<Vec<u8>>,
}

fn sizes() -> &'static Mutex<HashMap<String, (i32, i32)>> {
    static SIZES: OnceLock<Mutex<HashMap<String, (i32, i32)>>> = OnceLock::new();
    SIZES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn frames() -> &'static Mutex<HashMap<String, SurfaceFrame>> {
    static FRAMES: OnceLock<Mutex<HashMap<String, SurfaceFrame>>> = OnceLock::new();
    FRAMES.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(crate) fn create_surface(identity: &str, width: i32, height: i32) {
    sizes()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(identity.to_owned(), (width, height));
}

pub(crate) fn surface_size(identity: &str) -> Option<(i32, i32)> {
    sizes()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(identity)
        .copied()
}

pub(crate) fn window_for_identity(identity: &str) -> *mut NativeWindow {
    let Some((width, height)) = surface_size(identity) else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(NativeWindow {
        identity: identity.to_owned(),
        width,
        height,
        format: 1,
        locked: None,
    }))
}

pub(crate) fn publish_frame(identity: &str, width: i32, height: i32, rgba: Vec<u8>) {
    frames()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(
            identity.to_owned(),
            SurfaceFrame {
                width,
                height,
                rgba,
            },
        );
}

pub(crate) fn take_frames() -> Vec<(String, SurfaceFrame)> {
    let mut frames = frames()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    frames.drain().collect()
}
