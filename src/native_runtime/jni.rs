use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::sync::{Mutex, OnceLock};

pub(crate) const JNI_VERSION_1_4: c_int = 0x0001_0004;
pub(crate) const JNI_VERSION_1_6: c_int = 0x0001_0006;
pub(crate) const JNI_OK: c_int = 0;

const ENVIRONMENT_TABLE_SIZE: usize = 235;

const INDEX_GET_VERSION: usize = 4;
const INDEX_FIND_CLASS: usize = 6;
const INDEX_EXCEPTION_OCCURRED: usize = 15;
const INDEX_EXCEPTION_DESCRIBE: usize = 16;
const INDEX_EXCEPTION_CLEAR: usize = 17;
const INDEX_NEW_GLOBAL_REF: usize = 21;
const INDEX_DELETE_GLOBAL_REF: usize = 22;
const INDEX_DELETE_LOCAL_REF: usize = 23;
const INDEX_NEW_LOCAL_REF: usize = 25;
const INDEX_GET_OBJECT_CLASS: usize = 31;
const INDEX_GET_METHOD_ID: usize = 33;
const INDEX_GET_FIELD_ID: usize = 94;
const INDEX_GET_STATIC_METHOD_ID: usize = 113;
const INDEX_GET_STATIC_FIELD_ID: usize = 144;
const INDEX_NEW_STRING_UTF: usize = 167;
const INDEX_GET_STRING_UTF_CHARS: usize = 169;
const INDEX_RELEASE_STRING_UTF_CHARS: usize = 170;
const INDEX_REGISTER_NATIVES: usize = 215;
const INDEX_EXCEPTION_CHECK: usize = 228;

const INVOKE_INDEX_DESTROY_JAVA_VM: usize = 3;
const INVOKE_INDEX_ATTACH_CURRENT_THREAD: usize = 4;
const INVOKE_INDEX_DETACH_CURRENT_THREAD: usize = 5;
const INVOKE_INDEX_GET_ENV: usize = 6;
const INVOKE_INDEX_ATTACH_AS_DAEMON: usize = 7;

#[repr(C)]
pub(crate) struct FakeJavaVm {
    functions: *const usize,
}

unsafe impl Send for FakeJavaVm {}
unsafe impl Sync for FakeJavaVm {}

#[repr(C)]
pub(crate) struct FakeJniEnvironment {
    functions: *const usize,
}

unsafe impl Send for FakeJniEnvironment {}
unsafe impl Sync for FakeJniEnvironment {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RegisteredNative {
    pub(crate) class_name: String,
    pub(crate) name: String,
    pub(crate) signature: String,
    pub(crate) function: usize,
}

#[repr(C)]
struct NativeMethod {
    name: *const c_char,
    signature: *const c_char,
    function: *mut c_void,
}

enum ReferenceKind {
    Class,
    Instance,
    String,
}

struct JniReference {
    kind: ReferenceKind,
    text: CString,
}

fn reference(kind: ReferenceKind, text: impl Into<String>) -> *mut c_void {
    let text = CString::new(text.into()).unwrap_or_default();
    Box::into_raw(Box::new(JniReference { kind, text })).cast()
}

fn registered_natives() -> &'static Mutex<Vec<RegisteredNative>> {
    static NATIVES: OnceLock<Mutex<Vec<RegisteredNative>>> = OnceLock::new();
    NATIVES.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn find_native(class_descriptor: &str, name: &str, signature: &str) -> Option<usize> {
    registered_natives()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .iter()
        .find(|native| {
            native.class_name == class_descriptor
                && native.name == name
                && native.signature == signature
        })
        .map(|native| native.function)
}

pub(crate) fn class_reference(class_descriptor: &str) -> *mut c_void {
    reference(ReferenceKind::Class, class_descriptor)
}

pub(crate) fn object_reference(identity: &str) -> *mut c_void {
    reference(ReferenceKind::Instance, identity)
}

pub(crate) fn environment_pointer() -> *mut c_void {
    environment() as *const FakeJniEnvironment as *mut c_void
}

unsafe fn call_with_arguments(function: usize, arguments: &[u64]) -> Option<u64> {
    Some(match arguments.len() {
        0 => {
            let function: unsafe extern "C" fn() -> u64 = unsafe { std::mem::transmute(function) };
            unsafe { function() }
        }
        1 => {
            let a: [u64; 1] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(u64) -> u64 =
                unsafe { std::mem::transmute(function) };
            unsafe { function(a[0]) }
        }
        2 => {
            let a: [u64; 2] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(u64, u64) -> u64 =
                unsafe { std::mem::transmute(function) };
            unsafe { function(a[0], a[1]) }
        }
        3 => {
            let a: [u64; 3] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(u64, u64, u64) -> u64 =
                unsafe { std::mem::transmute(function) };
            unsafe { function(a[0], a[1], a[2]) }
        }
        4 => {
            let a: [u64; 4] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(u64, u64, u64, u64) -> u64 =
                unsafe { std::mem::transmute(function) };
            unsafe { function(a[0], a[1], a[2], a[3]) }
        }
        5 => {
            let a: [u64; 5] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(u64, u64, u64, u64, u64) -> u64 =
                unsafe { std::mem::transmute(function) };
            unsafe { function(a[0], a[1], a[2], a[3], a[4]) }
        }
        6 => {
            let a: [u64; 6] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(u64, u64, u64, u64, u64, u64) -> u64 =
                unsafe { std::mem::transmute(function) };
            unsafe { function(a[0], a[1], a[2], a[3], a[4], a[5]) }
        }
        7 => {
            let a: [u64; 7] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64) -> u64 =
                unsafe { std::mem::transmute(function) };
            unsafe { function(a[0], a[1], a[2], a[3], a[4], a[5], a[6]) }
        }
        8 => {
            let a: [u64; 8] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64) -> u64 =
                unsafe { std::mem::transmute(function) };
            unsafe { function(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]) }
        }
        9 => {
            let a: [u64; 9] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64, u64) -> u64 =
                unsafe { std::mem::transmute(function) };
            unsafe { function(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]) }
        }
        10 => {
            let a: [u64; 10] = arguments.try_into().ok()?;
            let function: unsafe extern "C" fn(
                u64,
                u64,
                u64,
                u64,
                u64,
                u64,
                u64,
                u64,
                u64,
                u64,
            ) -> u64 = unsafe { std::mem::transmute(function) };
            unsafe { function(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]) }
        }
        _ => return None,
    })
}

pub(crate) fn invoke_native(function: usize, arguments: &[u64]) -> Option<u64> {
    unsafe { call_with_arguments(function, arguments) }
}

#[allow(dead_code)]
pub(crate) fn registered() -> Vec<RegisteredNative> {
    registered_natives()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
}

unsafe extern "C" fn unimplemented() -> isize {
    0
}

unsafe extern "C" fn get_version() -> c_int {
    JNI_VERSION_1_6
}

unsafe extern "C" fn find_class(
    _environment: *mut FakeJniEnvironment,
    name: *const c_char,
) -> *mut c_void {
    if name.is_null() {
        return std::ptr::null_mut();
    }
    let name = unsafe { CStr::from_ptr(name) }
        .to_string_lossy()
        .into_owned();
    reference(ReferenceKind::Class, name)
}

unsafe extern "C" fn new_global_ref(
    _environment: *mut FakeJniEnvironment,
    object: *mut c_void,
) -> *mut c_void {
    object
}

unsafe extern "C" fn delete_global_ref(
    _environment: *mut FakeJniEnvironment,
    _object: *mut c_void,
) {
}

unsafe extern "C" fn delete_local_ref(_environment: *mut FakeJniEnvironment, _object: *mut c_void) {
}

unsafe extern "C" fn new_local_ref(
    _environment: *mut FakeJniEnvironment,
    object: *mut c_void,
) -> *mut c_void {
    object
}

unsafe extern "C" fn get_object_class(
    _environment: *mut FakeJniEnvironment,
    _object: *mut c_void,
) -> *mut c_void {
    reference(ReferenceKind::Class, "java/lang/Object")
}

fn identifier() -> *mut c_void {
    Box::into_raw(Box::new(0u64)).cast()
}

unsafe extern "C" fn get_method_id(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    _name: *const c_char,
    _signature: *const c_char,
) -> *mut c_void {
    identifier()
}

unsafe extern "C" fn get_static_method_id(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    _name: *const c_char,
    _signature: *const c_char,
) -> *mut c_void {
    identifier()
}

unsafe extern "C" fn get_field_id(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    _name: *const c_char,
    _signature: *const c_char,
) -> *mut c_void {
    identifier()
}

unsafe extern "C" fn get_static_field_id(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    _name: *const c_char,
    _signature: *const c_char,
) -> *mut c_void {
    identifier()
}

unsafe extern "C" fn new_string_utf(
    _environment: *mut FakeJniEnvironment,
    text: *const c_char,
) -> *mut c_void {
    if text.is_null() {
        return std::ptr::null_mut();
    }
    let text = unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned();
    reference(ReferenceKind::String, text)
}

unsafe extern "C" fn get_string_utf_chars(
    _environment: *mut FakeJniEnvironment,
    string: *mut c_void,
    is_copy: *mut u8,
) -> *const c_char {
    if !is_copy.is_null() {
        unsafe { *is_copy = 0 };
    }
    let reference = unsafe { &*(string as *const JniReference) };
    reference.text.as_ptr()
}

unsafe extern "C" fn release_string_utf_chars(
    _environment: *mut FakeJniEnvironment,
    _string: *mut c_void,
    _chars: *const c_char,
) {
}

unsafe extern "C" fn register_natives(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    methods: *const NativeMethod,
    count: c_int,
) -> c_int {
    if methods.is_null() || count <= 0 {
        return 0;
    }
    let class_name = if _class.is_null() {
        String::new()
    } else {
        let reference = unsafe { &*(_class as *const JniReference) };
        reference.text.to_string_lossy().into_owned()
    };
    let mut registration = registered_natives()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for index in 0..count as usize {
        let method = unsafe { &*methods.add(index) };
        let name = if method.name.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(method.name) }
                .to_string_lossy()
                .into_owned()
        };
        let signature = if method.signature.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(method.signature) }
                .to_string_lossy()
                .into_owned()
        };
        eprintln!(
            "native jni: registered {name}{signature} at {:#x}",
            method.function as usize
        );
        registration.push(RegisteredNative {
            class_name: class_name.clone(),
            name,
            signature,
            function: method.function as usize,
        });
    }
    0
}

unsafe extern "C" fn exception_check(_environment: *mut FakeJniEnvironment) -> u8 {
    0
}

unsafe extern "C" fn exception_occurred(_environment: *mut FakeJniEnvironment) -> *mut c_void {
    std::ptr::null_mut()
}

unsafe extern "C" fn exception_describe(_environment: *mut FakeJniEnvironment) {}

unsafe extern "C" fn exception_clear(_environment: *mut FakeJniEnvironment) {}

fn environment_table() -> &'static [usize] {
    static TABLE: OnceLock<Vec<usize>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            let mut table = vec![unimplemented as *const () as usize; ENVIRONMENT_TABLE_SIZE];
            table[INDEX_GET_VERSION] = get_version as *const () as usize;
            table[INDEX_FIND_CLASS] = find_class as *const () as usize;
            table[INDEX_EXCEPTION_OCCURRED] = exception_occurred as *const () as usize;
            table[INDEX_EXCEPTION_DESCRIBE] = exception_describe as *const () as usize;
            table[INDEX_EXCEPTION_CLEAR] = exception_clear as *const () as usize;
            table[INDEX_NEW_GLOBAL_REF] = new_global_ref as *const () as usize;
            table[INDEX_DELETE_GLOBAL_REF] = delete_global_ref as *const () as usize;
            table[INDEX_DELETE_LOCAL_REF] = delete_local_ref as *const () as usize;
            table[INDEX_NEW_LOCAL_REF] = new_local_ref as *const () as usize;
            table[INDEX_GET_OBJECT_CLASS] = get_object_class as *const () as usize;
            table[INDEX_GET_METHOD_ID] = get_method_id as *const () as usize;
            table[INDEX_GET_FIELD_ID] = get_field_id as *const () as usize;
            table[INDEX_GET_STATIC_METHOD_ID] = get_static_method_id as *const () as usize;
            table[INDEX_GET_STATIC_FIELD_ID] = get_static_field_id as *const () as usize;
            table[INDEX_NEW_STRING_UTF] = new_string_utf as *const () as usize;
            table[INDEX_GET_STRING_UTF_CHARS] = get_string_utf_chars as *const () as usize;
            table[INDEX_RELEASE_STRING_UTF_CHARS] = release_string_utf_chars as *const () as usize;
            table[INDEX_REGISTER_NATIVES] = register_natives as *const () as usize;
            table[INDEX_EXCEPTION_CHECK] = exception_check as *const () as usize;
            table
        })
        .as_slice()
}

unsafe extern "C" fn destroy_java_vm(_vm: *mut FakeJavaVm) -> c_int {
    0
}

unsafe extern "C" fn attach_current_thread(
    _vm: *mut FakeJavaVm,
    environment_out: *mut *mut c_void,
    _arguments: *mut c_void,
) -> c_int {
    if !environment_out.is_null() {
        unsafe {
            *environment_out = environment() as *const FakeJniEnvironment as *mut c_void;
        }
    }
    JNI_OK
}

unsafe extern "C" fn detach_current_thread(_vm: *mut FakeJavaVm) -> c_int {
    JNI_OK
}

unsafe extern "C" fn get_environment(
    _vm: *mut FakeJavaVm,
    environment_out: *mut *mut c_void,
    _version: c_int,
) -> c_int {
    if !environment_out.is_null() {
        unsafe {
            *environment_out = environment() as *const FakeJniEnvironment as *mut c_void;
        }
    }
    JNI_OK
}

fn invoke_table() -> &'static [usize] {
    static TABLE: OnceLock<Vec<usize>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            let mut table = vec![unimplemented as *const () as usize; 8];
            table[INVOKE_INDEX_DESTROY_JAVA_VM] = destroy_java_vm as *const () as usize;
            table[INVOKE_INDEX_ATTACH_CURRENT_THREAD] = attach_current_thread as *const () as usize;
            table[INVOKE_INDEX_DETACH_CURRENT_THREAD] = detach_current_thread as *const () as usize;
            table[INVOKE_INDEX_GET_ENV] = get_environment as *const () as usize;
            table[INVOKE_INDEX_ATTACH_AS_DAEMON] = attach_current_thread as *const () as usize;
            table
        })
        .as_slice()
}

fn java_vm() -> &'static FakeJavaVm {
    static VM: OnceLock<FakeJavaVm> = OnceLock::new();
    VM.get_or_init(|| FakeJavaVm {
        functions: invoke_table().as_ptr(),
    })
}

fn environment() -> &'static FakeJniEnvironment {
    static ENVIRONMENT: OnceLock<FakeJniEnvironment> = OnceLock::new();
    ENVIRONMENT.get_or_init(|| FakeJniEnvironment {
        functions: environment_table().as_ptr(),
    })
}

pub(crate) fn java_vm_pointer() -> *mut c_void {
    java_vm() as *const FakeJavaVm as *mut c_void
}
