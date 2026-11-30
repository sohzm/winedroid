use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};
use std::sync::OnceLock;

const EGL_LIBRARY: &str = "libEGL.so.1";
const GLES_LIBRARY: &str = "libGLESv2.so.2";

struct HostLibraries {
    egl: *mut c_void,
    gles: *mut c_void,
}

unsafe impl Send for HostLibraries {}
unsafe impl Sync for HostLibraries {}

fn host_libraries() -> &'static HostLibraries {
    static HOST_LIBRARIES: OnceLock<HostLibraries> = OnceLock::new();
    HOST_LIBRARIES.get_or_init(|| {
        let egl = CString::new(EGL_LIBRARY).expect("static name");
        let gles = CString::new(GLES_LIBRARY).expect("static name");
        HostLibraries {
            egl: unsafe { libc::dlopen(egl.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) },
            gles: unsafe { libc::dlopen(gles.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) },
        }
    })
}

fn dlsym(handle: *mut c_void, name: &str) -> Option<usize> {
    if handle.is_null() {
        return None;
    }
    let name = CString::new(name).ok()?;
    let address = unsafe { libc::dlsym(handle, name.as_ptr()) };
    (!address.is_null()).then_some(address as usize)
}

fn host_dlsym(name: &str) -> Option<usize> {
    let name = CString::new(name).ok()?;
    let address = unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) };
    (!address.is_null()).then_some(address as usize)
}

pub(crate) fn resolve(name: &str) -> Option<usize> {
    if let Some(address) = shim(name) {
        return Some(address);
    }
    if let Some(address) = dlsym(host_libraries().egl, name) {
        return Some(address);
    }
    if let Some(address) = dlsym(host_libraries().gles, name) {
        return Some(address);
    }
    host_dlsym(name)
}

fn shim(name: &str) -> Option<usize> {
    let table: &[(&str, usize)] = &[
        ("__errno", __errno as *const () as usize),
        (
            "__android_log_print",
            __android_log_print as *const () as usize,
        ),
        (
            "__android_log_vprint",
            __android_log_vprint as *const () as usize,
        ),
        (
            "__android_log_write",
            __android_log_write as *const () as usize,
        ),
        (
            "__system_property_get",
            __system_property_get as *const () as usize,
        ),
        (
            "__system_property_find",
            __system_property_find as *const () as usize,
        ),
        (
            "android_set_abort_message",
            android_set_abort_message as *const () as usize,
        ),
        ("__strlen_chk", __strlen_chk as *const () as usize),
        ("__fwrite_chk", __fwrite_chk as *const () as usize),
        ("__write_chk", __write_chk as *const () as usize),
        ("__gnu_strerror_r", __gnu_strerror_r as *const () as usize),
        (
            "AAssetManager_fromJava",
            AAssetManager_fromJava as *const () as usize,
        ),
        (
            "AAssetManager_open",
            AAssetManager_open as *const () as usize,
        ),
        ("AAsset_close", AAsset_close as *const () as usize),
        ("AAsset_getBuffer", AAsset_getBuffer as *const () as usize),
        ("AAsset_getLength", AAsset_getLength as *const () as usize),
        (
            "AAsset_isAllocated",
            AAsset_isAllocated as *const () as usize,
        ),
        ("ALooper_acquire", ALooper_acquire as *const () as usize),
        ("ALooper_addFd", ALooper_addFd as *const () as usize),
        ("ALooper_forThread", ALooper_forThread as *const () as usize),
        ("ALooper_pollOnce", ALooper_pollOnce as *const () as usize),
        ("ALooper_prepare", ALooper_prepare as *const () as usize),
        ("ALooper_release", ALooper_release as *const () as usize),
        ("ALooper_removeFd", ALooper_removeFd as *const () as usize),
        ("ALooper_wake", ALooper_wake as *const () as usize),
        (
            "ANativeWindow_fromSurface",
            ANativeWindow_fromSurface as *const () as usize,
        ),
        (
            "ANativeWindow_getFormat",
            ANativeWindow_getFormat as *const () as usize,
        ),
        (
            "ANativeWindow_getHeight",
            ANativeWindow_getHeight as *const () as usize,
        ),
        (
            "ANativeWindow_getWidth",
            ANativeWindow_getWidth as *const () as usize,
        ),
        (
            "ANativeWindow_lock",
            ANativeWindow_lock as *const () as usize,
        ),
        (
            "ANativeWindow_release",
            ANativeWindow_release as *const () as usize,
        ),
        (
            "ANativeWindow_unlockAndPost",
            ANativeWindow_unlockAndPost as *const () as usize,
        ),
        (
            "AndroidBitmap_getInfo",
            AndroidBitmap_getInfo as *const () as usize,
        ),
        (
            "AndroidBitmap_lockPixels",
            AndroidBitmap_lockPixels as *const () as usize,
        ),
        (
            "AndroidBitmap_unlockPixels",
            AndroidBitmap_unlockPixels as *const () as usize,
        ),
        ("eglCreateImageKHR", eglCreateImageKHR as *const () as usize),
        (
            "eglDestroyImageKHR",
            eglDestroyImageKHR as *const () as usize,
        ),
        (
            "glEGLImageTargetTexture2DOES",
            glEGLImageTargetTexture2DOES as *const () as usize,
        ),
    ];
    table
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, address)| *address)
}

unsafe extern "C" fn __errno() -> *mut c_int {
    unsafe { libc::__errno_location() }
}

unsafe fn log_line(priority: c_int, tag: *const c_char, message: *const c_char) {
    let tag = if tag.is_null() {
        String::new()
    } else {
        unsafe { std::ffi::CStr::from_ptr(tag) }
            .to_string_lossy()
            .into_owned()
    };
    let message = if message.is_null() {
        String::new()
    } else {
        unsafe { std::ffi::CStr::from_ptr(message) }
            .to_string_lossy()
            .into_owned()
    };
    eprintln!("[android:{priority}] {tag}: {message}");
}

unsafe extern "C" fn __android_log_print(
    priority: c_int,
    tag: *const c_char,
    format: *const c_char,
) -> c_int {
    unsafe { log_line(priority, tag, format) };
    0
}

unsafe extern "C" fn __android_log_vprint(
    priority: c_int,
    tag: *const c_char,
    format: *const c_char,
    _arguments: *mut c_void,
) -> c_int {
    unsafe { log_line(priority, tag, format) };
    0
}

unsafe extern "C" fn __android_log_write(
    priority: c_int,
    tag: *const c_char,
    text: *const c_char,
) -> c_int {
    unsafe { log_line(priority, tag, text) };
    0
}

unsafe extern "C" fn __system_property_get(_name: *const c_char, value: *mut c_char) -> c_int {
    if !value.is_null() {
        unsafe { *value = 0 };
    }
    0
}

unsafe extern "C" fn __system_property_find(_name: *const c_char) -> *const c_void {
    std::ptr::null()
}

unsafe extern "C" fn android_set_abort_message(_message: *const c_char) {}

unsafe extern "C" fn __strlen_chk(string: *const c_char, _buffer_length: usize) -> usize {
    unsafe { libc::strlen(string) }
}

unsafe extern "C" fn __fwrite_chk(
    pointer: *const c_void,
    size: usize,
    count: usize,
    stream: *mut c_void,
    _buffer_length: usize,
) -> usize {
    unsafe { libc::fwrite(pointer, size, count, stream.cast()) }
}

unsafe extern "C" fn __write_chk(
    descriptor: c_int,
    buffer: *const c_void,
    count: usize,
    _buffer_length: usize,
) -> isize {
    unsafe { libc::write(descriptor, buffer, count) }
}

unsafe extern "C" fn __gnu_strerror_r(
    error: c_int,
    buffer: *mut c_char,
    length: usize,
) -> *mut c_char {
    unsafe {
        libc::strerror_r(error, buffer, length);
    }
    buffer
}

unsafe extern "C" fn AAssetManager_fromJava(
    _environment: *mut c_void,
    _manager: *mut c_void,
) -> *mut c_void {
    std::ptr::null_mut()
}

unsafe extern "C" fn AAssetManager_open(
    _manager: *mut c_void,
    _filename: *const c_char,
    _mode: c_int,
) -> *mut c_void {
    std::ptr::null_mut()
}

unsafe extern "C" fn AAsset_close(_asset: *mut c_void) {}

unsafe extern "C" fn AAsset_getBuffer(_asset: *mut c_void) -> *const c_void {
    std::ptr::null()
}

unsafe extern "C" fn AAsset_getLength(_asset: *mut c_void) -> i64 {
    0
}

unsafe extern "C" fn AAsset_isAllocated(_asset: *mut c_void) -> c_int {
    0
}

unsafe extern "C" fn ALooper_acquire(_looper: *mut c_void) {}

unsafe extern "C" fn ALooper_release(_looper: *mut c_void) {}

unsafe extern "C" fn ALooper_forThread() -> *mut c_void {
    std::ptr::null_mut()
}

unsafe extern "C" fn ALooper_prepare(_opts: c_int) -> *mut c_void {
    std::ptr::null_mut()
}

unsafe extern "C" fn ALooper_pollOnce(
    _timeout: c_int,
    _out_fd: *mut c_int,
    _out_events: *mut c_int,
    _out_data: *mut *mut c_void,
) -> c_int {
    -1
}

unsafe extern "C" fn ALooper_addFd(
    _looper: *mut c_void,
    _fd: c_int,
    _ident: c_int,
    _events: c_int,
    _callback: *mut c_void,
    _data: *mut c_void,
) -> c_int {
    -1
}

unsafe extern "C" fn ALooper_removeFd(_looper: *mut c_void, _fd: c_int) -> c_int {
    0
}

unsafe extern "C" fn ALooper_wake(_looper: *mut c_void) {}

unsafe extern "C" fn ANativeWindow_fromSurface(
    _environment: *mut c_void,
    _surface: *mut c_void,
) -> *mut c_void {
    std::ptr::null_mut()
}

unsafe extern "C" fn ANativeWindow_getFormat(_window: *mut c_void) -> c_int {
    0
}

unsafe extern "C" fn ANativeWindow_getWidth(_window: *mut c_void) -> c_int {
    0
}

unsafe extern "C" fn ANativeWindow_getHeight(_window: *mut c_void) -> c_int {
    0
}

unsafe extern "C" fn ANativeWindow_lock(
    _window: *mut c_void,
    _buffer: *mut c_void,
    _dirty: *mut c_void,
) -> c_int {
    -1
}

unsafe extern "C" fn ANativeWindow_unlockAndPost(_window: *mut c_void) -> c_int {
    -1
}

unsafe extern "C" fn ANativeWindow_release(_window: *mut c_void) {}

unsafe extern "C" fn AndroidBitmap_getInfo(
    _environment: *mut c_void,
    _bitmap: *mut c_void,
    _info: *mut c_void,
) -> c_int {
    -1
}

unsafe extern "C" fn AndroidBitmap_lockPixels(
    _environment: *mut c_void,
    _bitmap: *mut c_void,
    _pixels: *mut *mut c_void,
) -> c_int {
    -1
}

unsafe extern "C" fn AndroidBitmap_unlockPixels(
    _environment: *mut c_void,
    _bitmap: *mut c_void,
) -> c_int {
    -1
}

fn host_egl_proc(name: &str) -> Option<usize> {
    dlsym(host_libraries().egl, name)
}

unsafe extern "C" fn eglCreateImageKHR(
    display: *mut c_void,
    context: *mut c_void,
    target: u32,
    buffer: *mut c_void,
    attributes: *const c_int,
) -> *mut c_void {
    static FUNCTION: OnceLock<usize> = OnceLock::new();
    let address = *FUNCTION.get_or_init(|| {
        host_egl_proc("eglCreateImage")
            .or_else(|| host_egl_proc("eglCreateImageKHR"))
            .unwrap_or(0)
    });
    if address == 0 {
        return std::ptr::null_mut();
    }
    let function: unsafe extern "C" fn(
        *mut c_void,
        *mut c_void,
        u32,
        *mut c_void,
        *const c_int,
    ) -> *mut c_void = unsafe { std::mem::transmute(address) };
    unsafe { function(display, context, target, buffer, attributes) }
}

unsafe extern "C" fn eglDestroyImageKHR(display: *mut c_void, image: *mut c_void) -> c_int {
    static FUNCTION: OnceLock<usize> = OnceLock::new();
    let address = *FUNCTION.get_or_init(|| {
        host_egl_proc("eglDestroyImage")
            .or_else(|| host_egl_proc("eglDestroyImageKHR"))
            .unwrap_or(0)
    });
    if address == 0 {
        return 0;
    }
    let function: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int =
        unsafe { std::mem::transmute(address) };
    unsafe { function(display, image) }
}

unsafe extern "C" fn glEGLImageTargetTexture2DOES(target: u32, image: *mut c_void) {
    static FUNCTION: OnceLock<usize> = OnceLock::new();
    let address = *FUNCTION.get_or_init(|| {
        host_egl_proc("glEGLImageTargetTexture2DOES")
            .or_else(|| dlsym(host_libraries().gles, "glEGLImageTargetTexture2DOES"))
            .or_else(|| {
                let get_proc_address = host_egl_proc("eglGetProcAddress")?;
                let get_proc_address: unsafe extern "C" fn(*const c_char) -> *mut c_void =
                    unsafe { std::mem::transmute(get_proc_address) };
                let name = CString::new("glEGLImageTargetTexture2DOES").ok()?;
                let address = unsafe { get_proc_address(name.as_ptr()) };
                (!address.is_null()).then_some(address as usize)
            })
            .unwrap_or(0)
    });
    if address == 0 {
        return;
    }
    let function: unsafe extern "C" fn(u32, *mut c_void) = unsafe { std::mem::transmute(address) };
    unsafe { function(target, image) }
}
