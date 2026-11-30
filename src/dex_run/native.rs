use std::os::raw::c_void;
use std::rc::Rc;

use super::helpers::map_identity_key;
use super::*;

const ACC_STATIC: u32 = 0x0008;
const ACC_NATIVE: u32 = 0x0100;

impl DexProgram {
    // cite: libcore System.java#loadLibrary
    pub(crate) fn native_load_library(&self, invocation: &DexInvocation) -> Option<()> {
        let DexValue::String(name) = invocation.arguments.first()? else {
            return None;
        };
        self.load_native_library(name)
    }

    pub(crate) fn native_load_path(&self, invocation: &DexInvocation) -> Option<()> {
        let DexValue::String(path) = invocation.arguments.first()? else {
            return None;
        };
        let path = std::path::Path::new(path.as_ref());
        if path.is_file() {
            let bytes = std::fs::read(path).ok()?;
            return self.load_native_image(&bytes);
        }
        let file_name = path.file_name()?.to_str()?;
        let name = file_name.strip_prefix("lib")?.strip_suffix(".so")?;
        self.load_native_library(name)
    }

    pub(crate) fn native_map_library_name(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let DexValue::String(name) = invocation.arguments.first()? else {
            return None;
        };
        Some(DexValue::String(Rc::from(format!("lib{name}.so"))))
    }

    fn load_native_library(&self, name: &str) -> Option<()> {
        let apk_path = self.apk_path.as_ref()?;
        let mut archive = crate::apk::ApkArchive::open(apk_path).ok()?;
        let entries = archive.entries().ok()?;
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
        let selected = crate::abi::select_guest_abi(&host, &inventory)?;
        if selected != crate::abi::GuestAbi::X86_64 {
            return None;
        }
        let entry_name = format!("lib/{}/lib{}.so", selected.as_str(), name);
        let bytes = archive.read_required_file(&entry_name).ok()?;
        self.load_native_image(&bytes)
    }

    fn load_native_image(&self, bytes: &[u8]) -> Option<()> {
        let object = crate::native_runtime::load_shared_object(bytes, true).ok()?;
        let object: &'static crate::native_runtime::LoadedObject = Box::leak(Box::new(object));
        let address = object.symbol("JNI_OnLoad")?;
        let jni_on_load: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32 =
            unsafe { std::mem::transmute(address) };
        let version = unsafe {
            jni_on_load(
                crate::native_runtime::java_vm_pointer(),
                std::ptr::null_mut(),
            )
        };
        if version < crate::native_runtime::JNI_VERSION_1_4 {
            return None;
        }
        Some(())
    }

    // cite: art jni_internal.cc#CallStaticVoidMethod
    pub(super) fn invoke_native_method(
        &self,
        resolved: &ResolvedMethod,
        arguments: Option<&[DexValue]>,
    ) -> Option<DexExecutionResult> {
        let access_flags = resolved.encoded_method.access_flags;
        if access_flags & ACC_NATIVE == 0 {
            return None;
        }
        let arguments = arguments?;
        let signature = resolved.method.proto.descriptor();
        let function = crate::native_runtime::find_native(
            &resolved.method.class_descriptor,
            &resolved.method.name,
            &signature,
        )?;

        let mut raw: Vec<u64> = Vec::with_capacity(arguments.len() + 2);
        raw.push(crate::native_runtime::environment_pointer() as u64);
        let parameter_start = if access_flags & ACC_STATIC != 0 {
            raw.push(
                crate::native_runtime::class_reference(&resolved.method.class_descriptor) as u64,
            );
            0
        } else {
            let receiver = arguments.first()?;
            raw.push(native_reference(receiver)?);
            1
        };

        for (index, parameter) in resolved.method.proto.parameters.iter().enumerate() {
            let value = arguments.get(parameter_start + index)?;
            raw.push(native_argument(value, parameter)?);
        }

        let result = crate::native_runtime::invoke_native(function, &raw)?;
        Some(match resolved.method.proto.return_type.as_str() {
            "V" => DexExecutionResult::Void,
            "Z" => DexExecutionResult::Int(i32::from((result & 0xff) != 0)),
            "B" | "C" | "I" | "S" => DexExecutionResult::Int(result as i32),
            "J" => DexExecutionResult::Value(DexValue::Long(result as i64)),
            _ => DexExecutionResult::Value(DexValue::Null),
        })
    }
}

fn native_reference(value: &DexValue) -> Option<u64> {
    match value {
        DexValue::Null => Some(0),
        DexValue::Object(_) | DexValue::Reference(_) => {
            Some(crate::native_runtime::object_reference(&map_identity_key(value)) as u64)
        }
        _ => None,
    }
}

fn native_argument(value: &DexValue, parameter: &str) -> Option<u64> {
    match parameter.as_bytes().first()? {
        b'Z' | b'B' | b'C' | b'S' | b'I' => match value {
            DexValue::Int(value) => Some(*value as u32 as u64),
            _ => None,
        },
        b'J' => match value {
            DexValue::Long(value) => Some(*value as u64),
            _ => None,
        },
        b'L' | b'[' => native_reference(value),
        _ => None,
    }
}
