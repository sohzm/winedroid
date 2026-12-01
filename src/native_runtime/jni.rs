use std::cell::Cell;
use std::collections::VecDeque;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::dex_interpreter::DexValue;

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
const INDEX_NEW_WEAK_GLOBAL_REF: usize = 226;
const INDEX_DELETE_WEAK_GLOBAL_REF: usize = 227;
const INDEX_DELETE_LOCAL_REF: usize = 23;
const INDEX_NEW_LOCAL_REF: usize = 25;
const INDEX_GET_OBJECT_CLASS: usize = 31;
const INDEX_GET_ARRAY_LENGTH: usize = 171;
const INDEX_NEW_OBJECT_ARRAY: usize = 172;
const INDEX_GET_OBJECT_ARRAY_ELEMENT: usize = 173;
const INDEX_SET_OBJECT_ARRAY_ELEMENT: usize = 174;
const INDEX_GET_METHOD_ID: usize = 33;
const INDEX_CALL_OBJECT_METHOD: usize = 34;
const INDEX_CALL_OBJECT_METHOD_V: usize = 35;
const INDEX_CALL_OBJECT_METHOD_A: usize = 36;
const INDEX_CALL_BOOLEAN_METHOD: usize = 37;
const INDEX_CALL_BOOLEAN_METHOD_V: usize = 38;
const INDEX_CALL_BOOLEAN_METHOD_A: usize = 39;
const INDEX_CALL_INT_METHOD_V: usize = 50;
const INDEX_CALL_INT_METHOD_A: usize = 51;
const INDEX_CALL_LONG_METHOD_V: usize = 53;
const INDEX_CALL_LONG_METHOD_A: usize = 54;
const INDEX_CALL_VOID_METHOD: usize = 61;
const INDEX_CALL_VOID_METHOD_V: usize = 62;
const INDEX_CALL_VOID_METHOD_A: usize = 63;
const INDEX_GET_FIELD_ID: usize = 94;
const INDEX_GET_STATIC_METHOD_ID: usize = 113;
const INDEX_CALL_STATIC_OBJECT_METHOD: usize = 114;
const INDEX_CALL_STATIC_OBJECT_METHOD_V: usize = 115;
const INDEX_CALL_STATIC_OBJECT_METHOD_A: usize = 116;
const INDEX_CALL_STATIC_BOOLEAN_METHOD: usize = 117;
const INDEX_CALL_STATIC_BOOLEAN_METHOD_V: usize = 118;
const INDEX_CALL_STATIC_BOOLEAN_METHOD_A: usize = 119;
const INDEX_CALL_STATIC_INT_METHOD: usize = 129;
const INDEX_CALL_STATIC_INT_METHOD_V: usize = 130;
const INDEX_CALL_STATIC_INT_METHOD_A: usize = 131;
const INDEX_CALL_STATIC_LONG_METHOD: usize = 132;
const INDEX_CALL_STATIC_LONG_METHOD_V: usize = 133;
const INDEX_CALL_STATIC_LONG_METHOD_A: usize = 134;
const INDEX_CALL_STATIC_VOID_METHOD: usize = 141;
const INDEX_CALL_STATIC_VOID_METHOD_V: usize = 142;
const INDEX_CALL_STATIC_VOID_METHOD_A: usize = 143;
const INDEX_GET_STATIC_FIELD_ID: usize = 144;
const INDEX_NEW_STRING: usize = 163;
const INDEX_GET_STRING_LENGTH: usize = 164;
const INDEX_GET_STRING_CHARS: usize = 165;
const INDEX_RELEASE_STRING_CHARS: usize = 166;
const INDEX_GET_STRING_UTF_LENGTH: usize = 168;
const INDEX_NEW_STRING_UTF: usize = 167;
const INDEX_GET_STRING_UTF_CHARS: usize = 169;
const INDEX_RELEASE_STRING_UTF_CHARS: usize = 170;
const INDEX_REGISTER_NATIVES: usize = 215;
const INDEX_EXCEPTION_CHECK: usize = 228;
const INDEX_GET_DIRECT_BUFFER_ADDRESS: usize = 230;
const INDEX_GET_DIRECT_BUFFER_CAPACITY: usize = 231;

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
    value: Option<DexValue>,
}

fn reference(kind: ReferenceKind, text: impl Into<String>) -> *mut c_void {
    reference_with_value(kind, text, None)
}

fn reference_with_value(
    kind: ReferenceKind,
    text: impl Into<String>,
    value: Option<DexValue>,
) -> *mut c_void {
    let text = CString::new(text.into()).unwrap_or_default();
    Box::into_raw(Box::new(JniReference { kind, text, value })).cast()
}

static LAST_ENGINE_ID: AtomicI64 = AtomicI64::new(0);

pub(crate) fn record_engine_id(engine_id: i64) {
    LAST_ENGINE_ID.store(engine_id, Ordering::Relaxed);
}

thread_local! {
    static ACTIVE_PROGRAM: Cell<*const crate::dex_run::DexProgram> =
        const { Cell::new(std::ptr::null()) };
}

pub(crate) fn with_active_program<R>(
    program: &crate::dex_run::DexProgram,
    operation: impl FnOnce() -> R,
) -> R {
    ACTIVE_PROGRAM.with(|cell| cell.set(program as *const crate::dex_run::DexProgram));
    let result = operation();
    ACTIVE_PROGRAM.with(|cell| cell.set(std::ptr::null()));
    result
}

fn active_program() -> Option<&'static crate::dex_run::DexProgram> {
    ACTIVE_PROGRAM.with(|cell| {
        let pointer = cell.get();
        (!pointer.is_null()).then(|| unsafe { &*pointer })
    })
}

pub(crate) fn reference_identity(handle: *mut c_void) -> Option<String> {
    let value = handle_value(handle)?;
    match value {
        DexValue::String(_) | DexValue::Reference(_) | DexValue::Object(_) => {
            Some(crate::dex_run::fw_value_identity_key(&value))
        }
        _ => None,
    }
}

fn handle_value(handle: *mut c_void) -> Option<DexValue> {
    if handle.is_null() {
        return Some(DexValue::Null);
    }
    let reference = unsafe { &*(handle as *const JniReference) };
    reference.value.clone()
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

pub(crate) fn string_reference(text: &str) -> *mut c_void {
    reference_with_value(
        ReferenceKind::String,
        text,
        Some(DexValue::String(std::rc::Rc::from(text))),
    )
}

pub(crate) fn object_reference(identity: &str, value: &DexValue) -> *mut c_void {
    reference_with_value(ReferenceKind::Instance, identity, Some(value.clone()))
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn invoke_viewport_metrics(
    function: usize,
    receiver: u64,
    engine_id: i64,
    device_pixel_ratio: f32,
    width: i32,
    height: i32,
    features: [u64; 3],
) -> Option<()> {
    let function: unsafe extern "C" fn(
        u64,
        u64,
        i64,
        f32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        u64,
        u64,
        u64,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
    ) = unsafe { std::mem::transmute(function) };
    unsafe {
        function(
            environment_pointer() as u64,
            receiver,
            engine_id,
            device_pixel_ratio,
            width,
            height,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            8,
            features[0],
            features[1],
            features[2],
            width,
            width,
            height,
            height,
            0,
            0,
            0,
            0,
            0,
        )
    };
    Some(())
}

pub(crate) fn invoke_native(function: usize, arguments: &[u64]) -> Option<u64> {
    unsafe { call_with_arguments(function, arguments) }
}

pub(crate) fn invoke_native_single_float(function: usize, owner: u64, value: f32) -> Option<u64> {
    let function: unsafe extern "C" fn(u64, u64, f32) -> u64 =
        unsafe { std::mem::transmute(function) };
    Some(unsafe { function(environment_pointer() as u64, owner, value) })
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

// The host keeps every reference alive for the life of the process, so a weak
// reference can alias the object it was created from; the engine only checks
// it for null before taking a local reference.
unsafe extern "C" fn new_weak_global_ref(
    _environment: *mut FakeJniEnvironment,
    object: *mut c_void,
) -> *mut c_void {
    object
}

unsafe extern "C" fn delete_weak_global_ref(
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
    object: *mut c_void,
) -> *mut c_void {
    if object.is_null() {
        return std::ptr::null_mut();
    }
    let object = unsafe { &*(object as *const JniReference) };
    let Some(value) = object.value.as_ref() else {
        return reference(ReferenceKind::Class, "java/lang/Object");
    };
    let Some(descriptor) = crate::dex_run::fw_value_class_descriptor(value) else {
        return reference(ReferenceKind::Class, "java/lang/Object");
    };
    reference(ReferenceKind::Class, descriptor)
}

fn identifier() -> *mut c_void {
    Box::into_raw(Box::new(0u64)).cast()
}

#[derive(Clone)]
struct MethodIdentifier {
    class_descriptor: String,
    name: String,
    signature: String,
}

struct JavaCall {
    class_descriptor: String,
    name: String,
    signature: String,
    receiver: Option<DexValue>,
    arguments: Vec<DexValue>,
}

fn class_descriptor_of(class: *mut c_void) -> Option<String> {
    if class.is_null() {
        return None;
    }
    let reference = unsafe { &*(class as *const JniReference) };
    let name = reference.text.to_string_lossy().into_owned();
    Some(if name.starts_with('L') {
        name
    } else {
        format!("L{name};")
    })
}

fn c_string(pointer: *const c_char) -> String {
    if pointer.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned()
}

fn method_identifier(
    class: *mut c_void,
    name: *const c_char,
    signature: *const c_char,
) -> *mut c_void {
    let Some(class_descriptor) = class_descriptor_of(class) else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(MethodIdentifier {
        class_descriptor,
        name: c_string(name),
        signature: c_string(signature),
    }))
    .cast()
}

unsafe extern "C" fn get_method_id(
    _environment: *mut FakeJniEnvironment,
    class: *mut c_void,
    name: *const c_char,
    signature: *const c_char,
) -> *mut c_void {
    method_identifier(class, name, signature)
}

unsafe extern "C" fn get_static_method_id(
    _environment: *mut FakeJniEnvironment,
    class: *mut c_void,
    name: *const c_char,
    signature: *const c_char,
) -> *mut c_void {
    method_identifier(class, name, signature)
}

// cite: jni.h JNINativeInterface_#CallStaticVoidMethod, CallVoidMethod
struct RawJavaCall {
    class_descriptor: String,
    name: String,
    signature: String,
    receiver: Option<usize>,
    arguments: [u64; 4],
}

impl RawJavaCall {
    fn into_java_call(self) -> Option<JavaCall> {
        let parameters = signature_parameter_types(&self.signature)?;
        let mut arguments = Vec::with_capacity(parameters.len());
        for (index, parameter) in parameters.iter().enumerate() {
            let raw = *self.arguments.get(index)?;
            arguments.push(match parameter.as_bytes().first()? {
                b'Z' | b'B' | b'C' | b'S' | b'I' => DexValue::Int(raw as u32 as i32),
                b'J' => DexValue::Long(raw as i64),
                b'L' | b'[' => {
                    let pointer = raw as *mut c_void;
                    if pointer.is_null() {
                        DexValue::Null
                    } else {
                        handle_value(pointer).unwrap_or(DexValue::Null)
                    }
                }
                _ => return None,
            });
        }
        Some(JavaCall {
            class_descriptor: self.class_descriptor,
            name: self.name,
            signature: self.signature,
            receiver: self
                .receiver
                .map(|handle| handle_value(handle as *mut c_void).unwrap_or(DexValue::Null)),
            arguments,
        })
    }
}

fn raw_java_call(
    method: *mut c_void,
    receiver: Option<*mut c_void>,
    raw_arguments: &[u64],
) -> Option<RawJavaCall> {
    if method.is_null() {
        return None;
    }
    let method = unsafe { &*(method as *const MethodIdentifier) };
    let mut arguments = [0u64; 4];
    for (slot, raw) in arguments.iter_mut().zip(raw_arguments) {
        *slot = *raw;
    }
    Some(RawJavaCall {
        class_descriptor: method.class_descriptor.clone(),
        name: method.name.clone(),
        signature: method.signature.clone(),
        receiver: receiver.map(|pointer| pointer as usize),
        arguments,
    })
}

fn dispatch_java_call(call: RawJavaCall) -> Option<DexValue> {
    if let Some(program) = active_program() {
        let call = call.into_java_call()?;
        return program.execute_jni_callback(
            &call.class_descriptor,
            &call.name,
            &call.signature,
            call.receiver.as_ref(),
            &call.arguments,
        );
    }
    pending_java_calls()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push_back(call);
    None
}

fn pending_java_calls() -> &'static Mutex<VecDeque<RawJavaCall>> {
    static CALLS: OnceLock<Mutex<VecDeque<RawJavaCall>>> = OnceLock::new();
    CALLS.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub(crate) fn drain_pending_java_calls(program: &crate::dex_run::DexProgram) -> usize {
    let calls: Vec<RawJavaCall> = {
        let mut pending = pending_java_calls()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        pending.drain(..).collect()
    };
    let mut dispatched = 0;
    for call in calls {
        let Some(call) = call.into_java_call() else {
            continue;
        };
        let _ = program.execute_jni_callback(
            &call.class_descriptor,
            &call.name,
            &call.signature,
            call.receiver.as_ref(),
            &call.arguments,
        );
        dispatched += 1;
    }
    dispatched
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn call_static_void_method(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    method: *mut c_void,
    argument0: u64,
    argument1: u64,
    argument2: u64,
    argument3: u64,
) {
    if let Some(call) = raw_java_call(method, None, &[argument0, argument1, argument2, argument3]) {
        dispatch_java_call(call);
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(clippy::too_many_arguments)]
#[repr(C)]
struct VaListTag {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *mut c_void,
    reg_save_area: *mut c_void,
}

/// AAPCS64 `va_list`: offsets run from the end of the register save areas
/// towards zero; once exhausted, arguments come from the stack.
#[cfg(target_arch = "aarch64")]
#[repr(C)]
struct VaListTag {
    stack: *mut u8,
    gr_top: *mut u8,
    vr_top: *mut u8,
    gr_offs: i32,
    vr_offs: i32,
}

/// Reads the integer-class arguments of the target ABI's `va_list`. Every JNI
/// value except float and double occupies one general-purpose slot.
struct VaListReader {
    tag: *mut VaListTag,
}

impl VaListReader {
    unsafe fn new(list: *mut c_void) -> Option<Self> {
        (!list.is_null()).then_some(Self {
            tag: list as *mut VaListTag,
        })
    }

    #[cfg(target_arch = "x86_64")]
    unsafe fn next(&mut self) -> u64 {
        let tag = unsafe { &mut *self.tag };
        if (tag.gp_offset as usize) < 48 {
            let offset = tag.gp_offset as usize;
            tag.gp_offset += 8;
            unsafe { *(tag.reg_save_area.add(offset) as *const u64) }
        } else {
            let value = unsafe { *(tag.overflow_arg_area as *const u64) };
            unsafe { tag.overflow_arg_area = tag.overflow_arg_area.add(8) };
            value
        }
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn next(&mut self) -> u64 {
        let tag = unsafe { &mut *self.tag };
        if tag.gr_offs < 0 {
            let address = unsafe { tag.gr_top.offset(tag.gr_offs as isize) };
            tag.gr_offs += 8;
            unsafe { *(address as *const u64) }
        } else {
            let value = unsafe { *(tag.stack as *const u64) };
            unsafe { tag.stack = tag.stack.add(8) };
            value
        }
    }
}

unsafe fn va_list_arguments(method: *mut c_void, list: *mut c_void) -> Option<[u64; 4]> {
    let method = unsafe { &*(method as *const MethodIdentifier) };
    let parameters = signature_parameter_types(&method.signature)?;
    let mut reader = unsafe { VaListReader::new(list) }?;
    let mut arguments = [0u64; 4];
    for (index, parameter) in parameters.iter().enumerate().take(4) {
        if matches!(parameter.as_bytes().first(), Some(b'F' | b'D')) {
            return None;
        }
        arguments[index] = unsafe { reader.next() };
    }
    Some(arguments)
}

unsafe fn value_arguments(method: *mut c_void, values: *const u64) -> Option<[u64; 4]> {
    let method = unsafe { &*(method as *const MethodIdentifier) };
    let parameters = signature_parameter_types(&method.signature)?;
    let mut arguments = [0u64; 4];
    for (index, parameter) in parameters.iter().enumerate().take(4) {
        if matches!(parameter.as_bytes().first(), Some(b'F' | b'D')) {
            return None;
        }
        arguments[index] = unsafe { *values.add(index) };
    }
    Some(arguments)
}

unsafe fn invoke_java_raw(
    receiver: Option<*mut c_void>,
    method: *mut c_void,
    arguments: Option<[u64; 4]>,
) -> Option<DexValue> {
    let arguments = arguments?;
    let call = raw_java_call(method, receiver, &arguments)?;
    dispatch_java_call(call)
}

unsafe fn invoke_java_va(
    receiver: Option<*mut c_void>,
    method: *mut c_void,
    list: *mut c_void,
) -> Option<DexValue> {
    let arguments = unsafe { va_list_arguments(method, list) };
    unsafe { invoke_java_raw(receiver, method, arguments) }
}

unsafe fn invoke_java_values(
    receiver: Option<*mut c_void>,
    method: *mut c_void,
    values: *const u64,
) -> Option<DexValue> {
    let arguments = unsafe { value_arguments(method, values) };
    unsafe { invoke_java_raw(receiver, method, arguments) }
}

macro_rules! define_call_variants {
    ($name_v:ident, $name_a:ident, $is_static:expr, $return_type:ty, $convert:path) => {
        #[allow(clippy::too_many_arguments)]
        unsafe extern "C" fn $name_v(
            _environment: *mut FakeJniEnvironment,
            object: *mut c_void,
            method: *mut c_void,
            arguments: *mut c_void,
        ) -> $return_type {
            let receiver = if $is_static { None } else { Some(object) };
            ($convert)(unsafe { invoke_java_va(receiver, method, arguments) })
        }

        #[allow(clippy::too_many_arguments)]
        unsafe extern "C" fn $name_a(
            _environment: *mut FakeJniEnvironment,
            object: *mut c_void,
            method: *mut c_void,
            arguments: *const u64,
        ) -> $return_type {
            let receiver = if $is_static { None } else { Some(object) };
            ($convert)(unsafe { invoke_java_values(receiver, method, arguments) })
        }
    };
}

fn ignore_result(_result: Option<DexValue>) {}

define_call_variants!(
    call_object_method_v,
    call_object_method_a,
    false,
    *mut c_void,
    native_result_to_handle
);
define_call_variants!(
    call_boolean_method_v,
    call_boolean_method_a,
    false,
    u8,
    native_result_to_boolean
);
define_call_variants!(
    call_int_method_v,
    call_int_method_a,
    false,
    c_int,
    native_result_to_int
);
define_call_variants!(
    call_long_method_v,
    call_long_method_a,
    false,
    i64,
    native_result_to_i64
);
define_call_variants!(
    call_void_method_v,
    call_void_method_a,
    false,
    (),
    ignore_result
);
define_call_variants!(
    call_static_object_method_v,
    call_static_object_method_a,
    true,
    *mut c_void,
    native_result_to_handle
);
define_call_variants!(
    call_static_boolean_method_v,
    call_static_boolean_method_a,
    true,
    u8,
    native_result_to_boolean
);
define_call_variants!(
    call_static_int_method_v,
    call_static_int_method_a,
    true,
    c_int,
    native_result_to_int
);
define_call_variants!(
    call_static_long_method_v,
    call_static_long_method_a,
    true,
    i64,
    native_result_to_i64
);
define_call_variants!(
    call_static_void_method_v,
    call_static_void_method_a,
    true,
    (),
    ignore_result
);

unsafe extern "C" fn call_void_method(
    _environment: *mut FakeJniEnvironment,
    object: *mut c_void,
    method: *mut c_void,
    argument0: u64,
    argument1: u64,
    argument2: u64,
    argument3: u64,
) {
    if let Some(call) = raw_java_call(
        method,
        Some(object),
        &[argument0, argument1, argument2, argument3],
    ) {
        dispatch_java_call(call);
    }
}

fn native_result_to_handle(value: Option<DexValue>) -> *mut c_void {
    match value {
        Some(DexValue::String(text)) => string_reference(&text),
        Some(value @ (DexValue::Reference(_) | DexValue::Object(_))) => {
            let identity = crate::dex_run::fw_value_identity_key(&value);
            object_reference(&identity, &value)
        }
        _ => std::ptr::null_mut(),
    }
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn call_static_object_method(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    method: *mut c_void,
    argument0: u64,
    argument1: u64,
    argument2: u64,
    argument3: u64,
) -> *mut c_void {
    native_result_to_handle(
        raw_java_call(method, None, &[argument0, argument1, argument2, argument3])
            .and_then(dispatch_java_call),
    )
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn call_object_method(
    _environment: *mut FakeJniEnvironment,
    object: *mut c_void,
    method: *mut c_void,
    argument0: u64,
    argument1: u64,
    argument2: u64,
    argument3: u64,
) -> *mut c_void {
    native_result_to_handle(
        raw_java_call(
            method,
            Some(object),
            &[argument0, argument1, argument2, argument3],
        )
        .and_then(dispatch_java_call),
    )
}

fn native_result_to_int(value: Option<DexValue>) -> c_int {
    match value {
        Some(DexValue::Int(value)) => value,
        Some(DexValue::Long(value)) => value as c_int,
        _ => 0,
    }
}

fn native_result_to_i64(value: Option<DexValue>) -> i64 {
    match value {
        Some(DexValue::Int(value)) => i64::from(value),
        Some(DexValue::Long(value)) => value,
        _ => 0,
    }
}

fn native_result_to_boolean(value: Option<DexValue>) -> u8 {
    match value {
        Some(DexValue::Int(value)) => u8::from(value != 0),
        Some(DexValue::Long(value)) => u8::from(value != 0),
        _ => 0,
    }
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn call_static_boolean_method(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    method: *mut c_void,
    argument0: u64,
    argument1: u64,
    argument2: u64,
    argument3: u64,
) -> u8 {
    native_result_to_boolean(
        raw_java_call(method, None, &[argument0, argument1, argument2, argument3])
            .and_then(dispatch_java_call),
    )
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn call_boolean_method(
    _environment: *mut FakeJniEnvironment,
    object: *mut c_void,
    method: *mut c_void,
    argument0: u64,
    argument1: u64,
    argument2: u64,
    argument3: u64,
) -> u8 {
    native_result_to_boolean(
        raw_java_call(
            method,
            Some(object),
            &[argument0, argument1, argument2, argument3],
        )
        .and_then(dispatch_java_call),
    )
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn call_static_int_method(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    method: *mut c_void,
    argument0: u64,
    argument1: u64,
    argument2: u64,
    argument3: u64,
) -> c_int {
    native_result_to_int(
        raw_java_call(method, None, &[argument0, argument1, argument2, argument3])
            .and_then(dispatch_java_call),
    )
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn call_static_long_method(
    _environment: *mut FakeJniEnvironment,
    _class: *mut c_void,
    method: *mut c_void,
    argument0: u64,
    argument1: u64,
    argument2: u64,
    argument3: u64,
) -> i64 {
    native_result_to_i64(
        raw_java_call(method, None, &[argument0, argument1, argument2, argument3])
            .and_then(dispatch_java_call),
    )
}

pub(crate) fn signature_parameter_types(signature: &str) -> Option<Vec<String>> {
    let mut rest = signature.strip_prefix('(')?;
    let mut types = Vec::new();
    loop {
        let first = rest.chars().next()?;
        match first {
            ')' => return Some(types),
            '[' => {
                let component = rest.get(1..)?;
                let end = descriptor_end(component)?;
                types.push(rest.get(..end + 1)?.to_owned());
                rest = rest.get(end + 1..)?;
            }
            'L' => {
                let end = rest.find(';')?;
                types.push(rest.get(..=end)?.to_owned());
                rest = rest.get(end + 1..)?;
            }
            'Z' | 'B' | 'C' | 'S' | 'I' | 'J' | 'F' | 'D' => {
                types.push(first.to_string());
                rest = rest.get(1..)?;
            }
            _ => return None,
        }
    }
}

fn descriptor_end(descriptor: &str) -> Option<usize> {
    let mut dimensions = 0usize;
    let mut rest = descriptor;
    while rest.starts_with('[') {
        dimensions += 1;
        rest = rest.get(1..)?;
    }
    let end = match rest.chars().next()? {
        'L' => rest.find(';')? + 1,
        _ => 1,
    };
    Some(dimensions + end)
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

unsafe extern "C" fn get_string_length(
    _environment: *mut FakeJniEnvironment,
    string: *mut c_void,
) -> c_int {
    if string.is_null() {
        return 0;
    }
    let reference = unsafe { &*(string as *const JniReference) };
    reference.text.to_string_lossy().encode_utf16().count() as c_int
}

unsafe extern "C" fn get_string_chars(
    _environment: *mut FakeJniEnvironment,
    string: *mut c_void,
    is_copy: *mut u8,
) -> *const u16 {
    if string.is_null() {
        return std::ptr::null();
    }
    if !is_copy.is_null() {
        unsafe { *is_copy = 1 };
    }
    let reference = unsafe { &*(string as *const JniReference) };
    let units: Vec<u16> = reference.text.to_string_lossy().encode_utf16().collect();
    let units = units.into_boxed_slice();
    Box::leak(units).as_ptr()
}

unsafe extern "C" fn release_string_chars(
    _environment: *mut FakeJniEnvironment,
    _string: *mut c_void,
    _chars: *const u16,
) {
}

unsafe extern "C" fn get_string_utf_length(
    _environment: *mut FakeJniEnvironment,
    string: *mut c_void,
) -> c_int {
    if string.is_null() {
        return 0;
    }
    let reference = unsafe { &*(string as *const JniReference) };
    reference.text.as_bytes().len() as c_int
}

unsafe extern "C" fn new_string(
    _environment: *mut FakeJniEnvironment,
    units: *const u16,
    length: c_int,
) -> *mut c_void {
    if units.is_null() || length < 0 {
        return std::ptr::null_mut();
    }
    let slice = unsafe { std::slice::from_raw_parts(units, length as usize) };
    let text = String::from_utf16_lossy(slice);
    string_reference(&text)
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
        let name = reference.text.to_string_lossy();
        if name.starts_with('L') {
            name.into_owned()
        } else {
            format!("L{name};")
        }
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

unsafe extern "C" fn get_direct_buffer_address(
    _environment: *mut FakeJniEnvironment,
    buffer: *mut c_void,
) -> *mut c_void {
    let Some(identity) = reference_identity(buffer) else {
        return std::ptr::null_mut();
    };
    super::byte_buffers::pointer(&identity)
}

unsafe extern "C" fn get_direct_buffer_capacity(
    _environment: *mut FakeJniEnvironment,
    buffer: *mut c_void,
) -> i64 {
    let Some(identity) = reference_identity(buffer) else {
        return -1;
    };
    super::byte_buffers::capacity(&identity)
        .and_then(|capacity| i64::try_from(capacity).ok())
        .unwrap_or(-1)
}

unsafe extern "C" fn get_array_length(
    _environment: *mut FakeJniEnvironment,
    array: *mut c_void,
) -> c_int {
    let Some(value) = handle_value(array) else {
        return 0;
    };
    let Some(program) = active_program() else {
        return 0;
    };
    let vm: &dyn crate::framework::vm::FrameworkVm = program;
    vm.array_length(&value).unwrap_or(0)
}

unsafe extern "C" fn new_object_array(
    _environment: *mut FakeJniEnvironment,
    length: c_int,
    element_class: *mut c_void,
    initial: *mut c_void,
) -> *mut c_void {
    let Some(program) = active_program() else {
        return std::ptr::null_mut();
    };
    if element_class.is_null() || length <= 0 {
        return std::ptr::null_mut();
    }
    let element_class = unsafe { &*(element_class as *const JniReference) };
    let element_descriptor = element_class.text.to_string_lossy().into_owned();
    let array_descriptor = format!("[{element_descriptor}");
    let initial_value = handle_value(initial).unwrap_or(DexValue::Null);
    let values = vec![initial_value; length as usize];
    let vm: &dyn crate::framework::vm::FrameworkVm = program;
    let array = vm.allocate_filled_array(array_descriptor, values);
    let identity = crate::dex_run::fw_value_identity_key(&array);
    object_reference(&identity, &array)
}

unsafe extern "C" fn get_object_array_element(
    _environment: *mut FakeJniEnvironment,
    array: *mut c_void,
    index: c_int,
) -> *mut c_void {
    let Some(value) = handle_value(array) else {
        return std::ptr::null_mut();
    };
    let Some(program) = active_program() else {
        return std::ptr::null_mut();
    };
    let Some(element) = program.jni_array_get(&value, index) else {
        return std::ptr::null_mut();
    };
    match &element {
        DexValue::Null => std::ptr::null_mut(),
        DexValue::String(text) => string_reference(text),
        _ => {
            let identity = crate::dex_run::fw_value_identity_key(&element);
            object_reference(&identity, &element)
        }
    }
}

unsafe extern "C" fn set_object_array_element(
    _environment: *mut FakeJniEnvironment,
    array: *mut c_void,
    index: c_int,
    value: *mut c_void,
) {
    let Some(array) = handle_value(array) else {
        return;
    };
    let Some(program) = active_program() else {
        return;
    };
    let element = handle_value(value).unwrap_or(DexValue::Null);
    program.jni_array_set(&array, index, &element);
}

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
            table[INDEX_NEW_WEAK_GLOBAL_REF] = new_weak_global_ref as *const () as usize;
            table[INDEX_DELETE_WEAK_GLOBAL_REF] = delete_weak_global_ref as *const () as usize;
            table[INDEX_DELETE_LOCAL_REF] = delete_local_ref as *const () as usize;
            table[INDEX_NEW_LOCAL_REF] = new_local_ref as *const () as usize;
            table[INDEX_GET_OBJECT_CLASS] = get_object_class as *const () as usize;
            table[INDEX_GET_ARRAY_LENGTH] = get_array_length as *const () as usize;
            table[INDEX_NEW_OBJECT_ARRAY] = new_object_array as *const () as usize;
            table[INDEX_GET_OBJECT_ARRAY_ELEMENT] = get_object_array_element as *const () as usize;
            table[INDEX_SET_OBJECT_ARRAY_ELEMENT] = set_object_array_element as *const () as usize;
            table[INDEX_GET_METHOD_ID] = get_method_id as *const () as usize;
            table[INDEX_CALL_OBJECT_METHOD] = call_object_method as *const () as usize;
            table[INDEX_CALL_OBJECT_METHOD_V] = call_object_method_v as *const () as usize;
            table[INDEX_CALL_OBJECT_METHOD_A] = call_object_method_a as *const () as usize;
            table[INDEX_CALL_BOOLEAN_METHOD] = call_boolean_method as *const () as usize;
            table[INDEX_CALL_BOOLEAN_METHOD_V] = call_boolean_method_v as *const () as usize;
            table[INDEX_CALL_BOOLEAN_METHOD_A] = call_boolean_method_a as *const () as usize;
            table[INDEX_CALL_INT_METHOD_V] = call_int_method_v as *const () as usize;
            table[INDEX_CALL_INT_METHOD_A] = call_int_method_a as *const () as usize;
            table[INDEX_CALL_LONG_METHOD_V] = call_long_method_v as *const () as usize;
            table[INDEX_CALL_LONG_METHOD_A] = call_long_method_a as *const () as usize;
            table[INDEX_CALL_VOID_METHOD] = call_void_method as *const () as usize;
            table[INDEX_CALL_VOID_METHOD_V] = call_void_method_v as *const () as usize;
            table[INDEX_CALL_VOID_METHOD_A] = call_void_method_a as *const () as usize;
            table[INDEX_GET_FIELD_ID] = get_field_id as *const () as usize;
            table[INDEX_GET_STATIC_METHOD_ID] = get_static_method_id as *const () as usize;
            table[INDEX_CALL_STATIC_OBJECT_METHOD] =
                call_static_object_method as *const () as usize;
            table[INDEX_CALL_STATIC_OBJECT_METHOD_V] =
                call_static_object_method_v as *const () as usize;
            table[INDEX_CALL_STATIC_OBJECT_METHOD_A] =
                call_static_object_method_a as *const () as usize;
            table[INDEX_CALL_STATIC_BOOLEAN_METHOD_V] =
                call_static_boolean_method_v as *const () as usize;
            table[INDEX_CALL_STATIC_BOOLEAN_METHOD_A] =
                call_static_boolean_method_a as *const () as usize;
            table[INDEX_CALL_STATIC_INT_METHOD_V] = call_static_int_method_v as *const () as usize;
            table[INDEX_CALL_STATIC_INT_METHOD_A] = call_static_int_method_a as *const () as usize;
            table[INDEX_CALL_STATIC_LONG_METHOD_V] =
                call_static_long_method_v as *const () as usize;
            table[INDEX_CALL_STATIC_LONG_METHOD_A] =
                call_static_long_method_a as *const () as usize;
            table[INDEX_CALL_STATIC_BOOLEAN_METHOD] =
                call_static_boolean_method as *const () as usize;
            table[INDEX_CALL_STATIC_INT_METHOD] = call_static_int_method as *const () as usize;
            table[INDEX_CALL_STATIC_LONG_METHOD] = call_static_long_method as *const () as usize;
            table[INDEX_CALL_STATIC_VOID_METHOD] = call_static_void_method as *const () as usize;
            table[INDEX_CALL_STATIC_VOID_METHOD_V] =
                call_static_void_method_v as *const () as usize;
            table[INDEX_CALL_STATIC_VOID_METHOD_A] =
                call_static_void_method_a as *const () as usize;
            table[INDEX_GET_STATIC_FIELD_ID] = get_static_field_id as *const () as usize;
            table[INDEX_NEW_STRING] = new_string as *const () as usize;
            table[INDEX_GET_STRING_LENGTH] = get_string_length as *const () as usize;
            table[INDEX_GET_STRING_CHARS] = get_string_chars as *const () as usize;
            table[INDEX_RELEASE_STRING_CHARS] = release_string_chars as *const () as usize;
            table[INDEX_GET_STRING_UTF_LENGTH] = get_string_utf_length as *const () as usize;
            table[INDEX_NEW_STRING_UTF] = new_string_utf as *const () as usize;
            table[INDEX_GET_STRING_UTF_CHARS] = get_string_utf_chars as *const () as usize;
            table[INDEX_RELEASE_STRING_UTF_CHARS] = release_string_utf_chars as *const () as usize;
            table[INDEX_REGISTER_NATIVES] = register_natives as *const () as usize;
            table[INDEX_EXCEPTION_CHECK] = exception_check as *const () as usize;
            table[INDEX_GET_DIRECT_BUFFER_ADDRESS] =
                get_direct_buffer_address as *const () as usize;
            table[INDEX_GET_DIRECT_BUFFER_CAPACITY] =
                get_direct_buffer_capacity as *const () as usize;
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

#[cfg(test)]
mod tests {
    use super::signature_parameter_types;

    #[test]
    fn signature_parameter_types_parses_primitives_and_arrays() {
        assert_eq!(
            signature_parameter_types("(J)V"),
            Some(vec!["J".to_owned()])
        );
        assert_eq!(
            signature_parameter_types("()Ljava/lang/String;"),
            Some(Vec::new())
        );
        assert_eq!(
            signature_parameter_types("([I[Ljava/lang/String;JB)V"),
            Some(vec![
                "[I".to_owned(),
                "[Ljava/lang/String;".to_owned(),
                "J".to_owned(),
                "B".to_owned()
            ])
        );
        assert_eq!(signature_parameter_types("J)V"), None);
    }
}
