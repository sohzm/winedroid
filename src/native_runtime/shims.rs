use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::sync::OnceLock;

const EGL_LIBRARY: &str = "libEGL.so.1";
const GLES_LIBRARY: &str = "libGLESv2.so.2";

/// Handle returned for `libandroid.so`: the host implements the NDK surface
/// (looper, native window, choreographer) itself.
const ANDROID_LIBRARY_HANDLE: usize = 0xA11D;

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

fn handle_dlsym(handle: *mut c_void, name: &str) -> Option<usize> {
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
    if let Some(address) = handle_dlsym(host_libraries().egl, name) {
        return Some(address);
    }
    if let Some(address) = handle_dlsym(host_libraries().gles, name) {
        return Some(address);
    }
    if let Some(address) = host_dlsym(name) {
        return Some(address);
    }
    // Software-rendering engines still reference GL entry points; when the host
    // has no EGL/GLES to resolve them, bind a stub that reports failure.
    if is_graphics_entry_point(name) {
        return Some(graphics_stub as *const () as usize);
    }
    None
}

fn is_graphics_entry_point(name: &str) -> bool {
    name.starts_with("egl")
        || name.starts_with("glX")
        || (name.starts_with("gl")
            && name
                .chars()
                .nth(2)
                .is_some_and(|character| character.is_ascii_uppercase()))
}

unsafe extern "C" fn graphics_stub() -> usize {
    0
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
        ("AAsset_read", AAsset_read as *const () as usize),
        ("AAsset_seek", AAsset_seek as *const () as usize),
        (
            "AAsset_getRemainingLength",
            AAsset_getRemainingLength as *const () as usize,
        ),
        (
            "AChoreographer_getInstance",
            AChoreographer_getInstance as *const () as usize,
        ),
        (
            "AChoreographer_postFrameCallback",
            AChoreographer_postFrameCallback as *const () as usize,
        ),
        (
            "AChoreographer_postFrameCallback64",
            AChoreographer_postFrameCallback64 as *const () as usize,
        ),
        ("fopen", fopen_shim as *const () as usize),
        ("fopen64", fopen_shim as *const () as usize),
        ("open", open_shim as *const () as usize),
        ("open64", open_shim as *const () as usize),
        ("openat", openat_shim as *const () as usize),
        ("openat64", openat_shim as *const () as usize),
        ("dlopen", dlopen as *const () as usize),
        ("dlsym", dlsym as *const () as usize),
        ("dlerror", dlerror as *const () as usize),
        ("dlclose", dlclose as *const () as usize),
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
    argument0: u64,
    argument1: u64,
    argument2: u64,
    argument3: u64,
    argument4: u64,
) -> c_int {
    if !format.is_null() {
        let pattern = unsafe { CStr::from_ptr(format) }.to_string_lossy();
        let message = format_log_message(
            &pattern,
            &[argument0, argument1, argument2, argument3, argument4],
        );
        let tag = if tag.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(tag) }
                .to_string_lossy()
                .into_owned()
        };
        for line in message.lines() {
            eprintln!("[android:{priority}] {tag}: {line}");
        }
        return 0;
    }
    0
}

/// Renders the integer/pointer format directives Android and Skia use in
/// log format strings. Floats never appear in these messages.
fn format_log_message(format: &str, arguments: &[u64]) -> String {
    let mut message = String::new();
    let mut chars = format.chars().peekable();
    let mut index = 0usize;
    while let Some(character) = chars.next() {
        if character != '%' {
            message.push(character);
            continue;
        }
        match chars.peek().copied() {
            Some('%') => {
                chars.next();
                message.push('%');
            }
            Some('s') => {
                chars.next();
                let pointer = arguments.get(index).copied().unwrap_or(0);
                index += 1;
                if pointer != 0 {
                    message.push_str(
                        &unsafe { CStr::from_ptr(pointer as *const c_char) }.to_string_lossy(),
                    );
                }
            }
            Some('d') | Some('i') => {
                chars.next();
                let value = arguments.get(index).copied().unwrap_or(0) as u32 as i32;
                index += 1;
                message.push_str(&value.to_string());
            }
            Some('u') => {
                chars.next();
                let value = arguments.get(index).copied().unwrap_or(0) as u32;
                index += 1;
                message.push_str(&value.to_string());
            }
            Some('x') | Some('X') => {
                chars.next();
                let value = arguments.get(index).copied().unwrap_or(0) as u32;
                index += 1;
                message.push_str(&format!("{value:x}"));
            }
            Some('c') => {
                chars.next();
                let value = arguments.get(index).copied().unwrap_or(0) as u32;
                index += 1;
                if let Some(character) = char::from_u32(value) {
                    message.push(character);
                }
            }
            Some('.') => {
                chars.next();
                if chars.peek() == Some(&'*') {
                    chars.next();
                }
                if chars.peek() == Some(&'s') {
                    chars.next();
                }
                let length = arguments.get(index).copied().unwrap_or(0) as i64;
                index += 1;
                let pointer = arguments.get(index).copied().unwrap_or(0);
                index += 1;
                if pointer != 0 && length > 0 {
                    let bytes = unsafe {
                        std::slice::from_raw_parts(pointer as *const u8, length as usize)
                    };
                    message.push_str(&String::from_utf8_lossy(bytes));
                }
            }
            _ => message.push('%'),
        }
    }
    message
}

extern "C" {
    fn vsnprintf(
        buffer: *mut c_char,
        size: usize,
        format: *const c_char,
        arguments: *mut c_void,
    ) -> c_int;
}

unsafe extern "C" fn __android_log_vprint(
    priority: c_int,
    tag: *const c_char,
    format: *const c_char,
    arguments: *mut c_void,
) -> c_int {
    if format.is_null() {
        return 0;
    }
    let mut buffer = vec![0u8; 4096];
    let written = unsafe {
        vsnprintf(
            buffer.as_mut_ptr().cast::<c_char>(),
            buffer.len(),
            format,
            arguments,
        )
    };
    if written > 0 {
        let text = CString::new(&buffer[..buffer.len().min(written as usize)]).unwrap_or_default();
        unsafe { log_line(priority, tag, text.as_ptr()) };
    } else {
        unsafe { log_line(priority, tag, format) };
    }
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

struct AssetHandle {
    data: std::sync::Arc<Vec<u8>>,
    cursor: usize,
}

unsafe extern "C" fn AAssetManager_fromJava(
    _environment: *mut c_void,
    _manager: *mut c_void,
) -> *mut c_void {
    if crate::native_runtime::apk_configured() {
        std::ptr::NonNull::<c_void>::dangling().as_ptr()
    } else {
        std::ptr::null_mut()
    }
}

unsafe extern "C" fn AAssetManager_open(
    _manager: *mut c_void,
    filename: *const c_char,
    _mode: c_int,
) -> *mut c_void {
    if filename.is_null() {
        return std::ptr::null_mut();
    }
    let name = unsafe { CStr::from_ptr(filename) }.to_string_lossy();
    let Some(data) = crate::native_runtime::open_asset(&name) else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(AssetHandle { data, cursor: 0 })).cast()
}

unsafe extern "C" fn AAsset_close(asset: *mut c_void) {
    if !asset.is_null() {
        drop(unsafe { Box::from_raw(asset as *mut AssetHandle) });
    }
}

unsafe extern "C" fn AAsset_getBuffer(asset: *mut c_void) -> *const c_void {
    if asset.is_null() {
        return std::ptr::null();
    }
    let asset = unsafe { &*(asset as *const AssetHandle) };
    asset.data.as_ptr().cast()
}

unsafe extern "C" fn AAsset_getLength(asset: *mut c_void) -> i64 {
    if asset.is_null() {
        return 0;
    }
    let asset = unsafe { &*(asset as *const AssetHandle) };
    asset.data.len() as i64
}

unsafe extern "C" fn AAsset_isAllocated(_asset: *mut c_void) -> c_int {
    0
}

unsafe extern "C" fn AAsset_getRemainingLength(asset: *mut c_void) -> i64 {
    if asset.is_null() {
        return 0;
    }
    let asset = unsafe { &*(asset as *const AssetHandle) };
    (asset.data.len() - asset.cursor) as i64
}

unsafe extern "C" fn AAsset_read(asset: *mut c_void, buffer: *mut c_void, count: usize) -> isize {
    if asset.is_null() || buffer.is_null() {
        return -1;
    }
    let asset = unsafe { &mut *(asset as *mut AssetHandle) };
    let available = asset.data.len() - asset.cursor;
    let length = available.min(count);
    unsafe {
        std::ptr::copy_nonoverlapping(
            asset.data.as_ptr().add(asset.cursor),
            buffer as *mut u8,
            length,
        );
    }
    asset.cursor += length;
    length as isize
}

unsafe extern "C" fn AAsset_seek(asset: *mut c_void, offset: i64, whence: c_int) -> i64 {
    if asset.is_null() {
        return -1;
    }
    let asset = unsafe { &mut *(asset as *mut AssetHandle) };
    let base = match whence {
        0 => 0i64,
        1 => asset.cursor as i64,
        2 => asset.data.len() as i64,
        _ => return -1,
    };
    let target = base
        .saturating_add(offset)
        .clamp(0, asset.data.len() as i64);
    asset.cursor = target as usize;
    target
}

fn redirected_path(path: *const c_char) -> Option<&'static CStr> {
    if path.is_null() {
        return None;
    }
    let path = unsafe { CStr::from_ptr(path) };
    crate::native_runtime::fonts::redirect_system_path(path)
}

unsafe extern "C" fn fopen_shim(path: *const c_char, mode: *const c_char) -> *mut c_void {
    let path = redirected_path(path).map_or(path, CStr::as_ptr);
    unsafe { libc::fopen(path, mode) as *mut c_void }
}

unsafe extern "C" fn open_shim(path: *const c_char, flags: c_int, mode: c_int) -> c_int {
    let path = redirected_path(path).map_or(path, CStr::as_ptr);
    unsafe { libc::open(path, flags, mode) }
}

unsafe extern "C" fn openat_shim(
    dirfd: c_int,
    path: *const c_char,
    flags: c_int,
    mode: c_int,
) -> c_int {
    let path = redirected_path(path).map_or(path, CStr::as_ptr);
    unsafe { libc::openat(dirfd, path, flags, mode) }
}

unsafe extern "C" fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void {
    if !filename.is_null() {
        let name = unsafe { CStr::from_ptr(filename) }.to_string_lossy();
        if name == "libandroid.so" {
            return ANDROID_LIBRARY_HANDLE as *mut c_void;
        }
        if name == "libEGL.so" {
            let egl = host_libraries().egl;
            // Impeller's proc table is only built when both libEGL and
            // libandroid open. Software rendering never calls EGL, so when the
            // host has no EGL the host NDK namespace stands in for it.
            return if egl.is_null() {
                ANDROID_LIBRARY_HANDLE as *mut c_void
            } else {
                egl
            };
        }
        if let Some(handle) = crate::native_runtime::load_library_for_file(&name) {
            return handle as *mut c_void;
        }
    }
    static REAL: OnceLock<usize> = OnceLock::new();
    let address = *REAL.get_or_init(|| host_dlsym("dlopen").unwrap_or(0));
    if address == 0 {
        return std::ptr::null_mut();
    }
    let function: unsafe extern "C" fn(*const c_char, c_int) -> *mut c_void =
        unsafe { std::mem::transmute(address) };
    unsafe { function(filename, flags) }
}

unsafe extern "C" fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void {
    if symbol.is_null() {
        return std::ptr::null_mut();
    }
    let name = unsafe { CStr::from_ptr(symbol) }.to_string_lossy();
    let handle_value = handle as usize;
    if handle_value == ANDROID_LIBRARY_HANDLE {
        return shim(&name).map_or(std::ptr::null_mut(), |address| address as *mut c_void);
    }
    if handle_value != 0 && handle_value < 0x10000 {
        return crate::native_runtime::symbol_in_handle(handle_value, &name)
            .map_or(std::ptr::null_mut(), |address| address as *mut c_void);
    }
    if handle_value == 0 || handle_value == usize::MAX {
        if let Some(address) = crate::native_runtime::symbol_in_any_library(&name) {
            return address as *mut c_void;
        }
    }
    static REAL: OnceLock<usize> = OnceLock::new();
    let address = *REAL.get_or_init(|| host_dlsym("dlsym").unwrap_or(0));
    if address == 0 {
        return std::ptr::null_mut();
    }
    let function: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void =
        unsafe { std::mem::transmute(address) };
    unsafe { function(handle, symbol) }
}

unsafe extern "C" fn dlerror() -> *const c_char {
    std::ptr::null()
}

unsafe extern "C" fn dlclose(handle: *mut c_void) -> c_int {
    let handle_value = handle as usize;
    if handle_value != 0 && handle_value < 0x10000 {
        return 0;
    }
    static REAL: OnceLock<usize> = OnceLock::new();
    let address = *REAL.get_or_init(|| host_dlsym("dlclose").unwrap_or(0));
    if address == 0 {
        return 0;
    }
    let function: unsafe extern "C" fn(*mut c_void) -> c_int =
        unsafe { std::mem::transmute(address) };
    unsafe { function(handle) }
}

const ALOOPER_POLL_WAKE: c_int = -1;
const ALOOPER_POLL_CALLBACK: c_int = -2;
const ALOOPER_POLL_TIMEOUT: c_int = -3;
const ALOOPER_POLL_ERROR: c_int = -4;
const ALOOPER_EVENT_INPUT: c_int = 1 << 0;
const ALOOPER_EVENT_OUTPUT: c_int = 1 << 1;
const ALOOPER_EVENT_ERROR: c_int = 1 << 2;

type LooperCallback = unsafe extern "C" fn(ident: c_int, events: c_int, data: *mut c_void) -> c_int;

struct Looper {
    epoll: c_int,
    wake: c_int,
    registrations: std::collections::HashMap<c_int, (c_int, LooperCallback, *mut c_void)>,
}

thread_local! {
    static CURRENT_LOOPER: std::cell::Cell<*mut Looper> = const { std::cell::Cell::new(std::ptr::null_mut()) };
}

fn new_looper() -> *mut Looper {
    let epoll = unsafe { libc::epoll_create1(libc::EPOLL_CLOEXEC) };
    let wake = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
    if epoll < 0 || wake < 0 {
        return std::ptr::null_mut();
    }
    let mut event = libc::epoll_event {
        events: libc::EPOLLIN as u32,
        u64: wake as u64,
    };
    unsafe {
        libc::epoll_ctl(epoll, libc::EPOLL_CTL_ADD, wake, &mut event);
    }
    Box::into_raw(Box::new(Looper {
        epoll,
        wake,
        registrations: std::collections::HashMap::new(),
    }))
}

static CHOREOGRAPHER_INSTANCE: u64 = 1;

unsafe extern "C" fn AChoreographer_getInstance() -> *mut c_void {
    (&CHOREOGRAPHER_INSTANCE as *const u64).cast_mut().cast()
}

unsafe extern "C" fn AChoreographer_postFrameCallback(
    _choreographer: *mut c_void,
    callback: usize,
    data: *mut c_void,
) {
    crate::native_runtime::choreographer::post(callback, data);
}

unsafe extern "C" fn AChoreographer_postFrameCallback64(
    _choreographer: *mut c_void,
    callback: usize,
    data: *mut c_void,
) {
    crate::native_runtime::choreographer::post(callback, data);
}

unsafe extern "C" fn ALooper_prepare(_opts: c_int) -> *mut c_void {
    CURRENT_LOOPER.with(|current| {
        if current.get().is_null() {
            current.set(new_looper());
        }
        current.get().cast()
    })
}

unsafe extern "C" fn ALooper_forThread() -> *mut c_void {
    CURRENT_LOOPER.with(|current| current.get().cast())
}

unsafe extern "C" fn ALooper_acquire(_looper: *mut c_void) {}

unsafe extern "C" fn ALooper_release(_looper: *mut c_void) {}

unsafe extern "C" fn ALooper_wake(looper: *mut c_void) {
    if looper.is_null() {
        return;
    }
    let looper = unsafe { &*(looper as *const Looper) };
    let value: u64 = 1;
    unsafe {
        libc::write(looper.wake, (&value as *const u64).cast(), 8);
    }
}

unsafe extern "C" fn ALooper_addFd(
    looper: *mut c_void,
    fd: c_int,
    ident: c_int,
    events: c_int,
    callback: *mut c_void,
    data: *mut c_void,
) -> c_int {
    if looper.is_null() || fd < 0 {
        return -1;
    }
    let looper = unsafe { &mut *(looper as *mut Looper) };
    let mut epoll_events = libc::EPOLLIN;
    if events & ALOOPER_EVENT_OUTPUT != 0 {
        epoll_events |= libc::EPOLLOUT;
    }
    let mut event = libc::epoll_event {
        events: epoll_events as u32,
        u64: fd as u64,
    };
    let operation = if looper.registrations.contains_key(&fd) {
        libc::EPOLL_CTL_MOD
    } else {
        libc::EPOLL_CTL_ADD
    };
    if unsafe { libc::epoll_ctl(looper.epoll, operation, fd, &mut event) } != 0 {
        return -1;
    }
    let callback: LooperCallback = unsafe { std::mem::transmute(callback) };
    looper.registrations.insert(fd, (ident, callback, data));
    1
}

unsafe extern "C" fn ALooper_removeFd(looper: *mut c_void, fd: c_int) -> c_int {
    if looper.is_null() {
        return -1;
    }
    let looper = unsafe { &mut *(looper as *mut Looper) };
    unsafe {
        libc::epoll_ctl(looper.epoll, libc::EPOLL_CTL_DEL, fd, std::ptr::null_mut());
    }
    looper.registrations.remove(&fd);
    1
}

unsafe extern "C" fn ALooper_pollOnce(
    timeout_millis: c_int,
    out_fd: *mut c_int,
    out_events: *mut c_int,
    out_data: *mut *mut c_void,
) -> c_int {
    let looper = CURRENT_LOOPER.with(|current| current.get());
    if looper.is_null() {
        return ALOOPER_POLL_ERROR;
    }
    let looper = unsafe { &mut *looper };
    let mut events = [libc::epoll_event { events: 0, u64: 0 }; 8];
    let timeout = if timeout_millis < 0 {
        -1
    } else {
        timeout_millis
    };
    let ready = unsafe { libc::epoll_wait(looper.epoll, events.as_mut_ptr(), 8, timeout) };
    if ready < 0 {
        if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
            return ALOOPER_POLL_WAKE;
        }
        return ALOOPER_POLL_ERROR;
    }
    if ready == 0 {
        return ALOOPER_POLL_TIMEOUT;
    }
    for event in events.iter().take(ready as usize) {
        let fd = event.u64 as c_int;
        if fd == looper.wake {
            let mut value: u64 = 0;
            unsafe {
                libc::read(looper.wake, (&mut value as *mut u64).cast(), 8);
            }
            return ALOOPER_POLL_WAKE;
        }
        let Some((ident, callback, data)) = looper.registrations.get(&fd).copied() else {
            continue;
        };
        let mut android_events = 0;
        if event.events & libc::EPOLLIN as u32 != 0 {
            android_events |= ALOOPER_EVENT_INPUT;
        }
        if event.events & libc::EPOLLOUT as u32 != 0 {
            android_events |= ALOOPER_EVENT_OUTPUT;
        }
        if event.events & (libc::EPOLLERR | libc::EPOLLHUP) as u32 != 0 {
            android_events |= ALOOPER_EVENT_ERROR;
        }
        if !out_fd.is_null() {
            unsafe { *out_fd = fd };
        }
        if !out_events.is_null() {
            unsafe { *out_events = android_events };
        }
        if !out_data.is_null() {
            unsafe { *out_data = data };
        }
        let result = unsafe { callback(ident, android_events, data) };
        if result != 0 {
            return ALOOPER_POLL_CALLBACK;
        }
        return ident;
    }
    ALOOPER_POLL_TIMEOUT
}

/// Runs one pending main-thread looper callback, the way Java's `Looper.loop`
/// would on Android. The Flutter engine posts its platform-thread tasks on the
/// fml message loop that wraps this looper, so a host that owns the thread has
/// to keep polling it for native-to-Java callbacks to arrive.
pub(crate) fn pump_current_looper(timeout_millis: c_int) -> usize {
    let looper = CURRENT_LOOPER.with(|current| current.get());
    if looper.is_null() {
        return 0;
    }
    // A real `Looper.loop`: keep dispatching callbacks until the looper runs
    // dry. The first poll may block briefly so the kernel can deliver a timer
    // expiry that was armed just before this pass.
    let mut dispatched = 0;
    let mut timeout = timeout_millis;
    while dispatched < 64 {
        let result = unsafe {
            ALooper_pollOnce(
                timeout,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if result == ALOOPER_POLL_TIMEOUT || result == ALOOPER_POLL_ERROR {
            break;
        }
        dispatched += 1;
        timeout = 0;
    }
    dispatched
}

#[repr(C)]
struct NativeWindowBuffer {
    width: i32,
    height: i32,
    stride: i32,
    format: i32,
    bits: *mut c_void,
    reserved: [u32; 6],
}

unsafe extern "C" fn ANativeWindow_fromSurface(
    _environment: *mut c_void,
    surface: *mut c_void,
) -> *mut c_void {
    let Some(identity) = crate::native_runtime::jni::reference_identity(surface) else {
        return std::ptr::null_mut();
    };
    let window = crate::native_runtime::surfaces::window_for_identity(&identity);
    window.cast()
}

unsafe extern "C" fn ANativeWindow_getFormat(window: *mut c_void) -> c_int {
    if window.is_null() {
        return -1;
    }
    let window = unsafe { &*(window as *const crate::native_runtime::surfaces::NativeWindow) };
    window.format
}

unsafe extern "C" fn ANativeWindow_getWidth(window: *mut c_void) -> c_int {
    if window.is_null() {
        return 0;
    }
    let window = unsafe { &*(window as *const crate::native_runtime::surfaces::NativeWindow) };
    window.width
}

unsafe extern "C" fn ANativeWindow_getHeight(window: *mut c_void) -> c_int {
    if window.is_null() {
        return 0;
    }
    let window = unsafe { &*(window as *const crate::native_runtime::surfaces::NativeWindow) };
    window.height
}

unsafe extern "C" fn ANativeWindow_lock(
    window: *mut c_void,
    buffer: *mut NativeWindowBuffer,
    _dirty: *mut c_void,
) -> c_int {
    if window.is_null() || buffer.is_null() {
        return -1;
    }
    let window = unsafe { &mut *(window as *mut crate::native_runtime::surfaces::NativeWindow) };
    let size = (window.width.max(1) * window.height.max(1) * 4) as usize;
    let pixels = window.locked.get_or_insert_with(|| vec![0; size]);
    unsafe {
        (*buffer).width = window.width;
        (*buffer).height = window.height;
        (*buffer).stride = window.width;
        (*buffer).format = window.format;
        (*buffer).bits = pixels.as_mut_ptr().cast();
    }
    0
}

unsafe extern "C" fn ANativeWindow_unlockAndPost(window: *mut c_void) -> c_int {
    if window.is_null() {
        return -1;
    }
    let window = unsafe { &mut *(window as *mut crate::native_runtime::surfaces::NativeWindow) };
    let Some(pixels) = window.locked.take() else {
        return 0;
    };
    crate::native_runtime::surfaces::publish_frame(
        &window.identity,
        window.width,
        window.height,
        pixels,
    );
    0
}

unsafe extern "C" fn ANativeWindow_release(window: *mut c_void) {
    if !window.is_null() {
        drop(unsafe {
            Box::from_raw(window as *mut crate::native_runtime::surfaces::NativeWindow)
        });
    }
}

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
    handle_dlsym(host_libraries().egl, name)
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
            .or_else(|| handle_dlsym(host_libraries().gles, "glEGLImageTargetTexture2DOES"))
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
