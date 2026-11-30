use std::os::raw::c_void;
use std::sync::{Mutex, OnceLock};

/// Host-side implementation of Android's `AChoreographer`: the Flutter engine
/// posts a frame callback here and the DEX main loop delivers the vsync tick.
pub(crate) type FrameCallback = unsafe extern "C" fn(i64, *mut c_void);

struct PendingCallback {
    callback: FrameCallback,
    data: usize,
}

unsafe impl Send for PendingCallback {}

fn pending() -> &'static Mutex<Vec<PendingCallback>> {
    static PENDING: OnceLock<Mutex<Vec<PendingCallback>>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn post(callback: usize, data: *mut c_void) {
    if callback == 0 {
        return;
    }
    let callback: FrameCallback = unsafe { std::mem::transmute(callback) };
    pending()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(PendingCallback {
            callback,
            data: data as usize,
        });
}

pub(crate) fn has_pending() -> bool {
    !pending()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .is_empty()
}

/// Delivers one vsync tick to every callback queued since the previous tick.
pub(crate) fn pump(frame_time_nanos: i64) -> usize {
    let callbacks: Vec<PendingCallback> = {
        let mut pending = pending()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        pending.drain(..).collect()
    };
    let mut delivered = 0;
    for pending in callbacks {
        unsafe { (pending.callback)(frame_time_nanos, pending.data as *mut c_void) };
        delivered += 1;
    }
    delivered
}

pub(crate) fn monotonic_nanos() -> i64 {
    let mut now = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now) };
    now.tv_sec
        .saturating_mul(1_000_000_000)
        .saturating_add(now.tv_nsec)
}
