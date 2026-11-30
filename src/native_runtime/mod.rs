#[cfg(not(target_family = "wasm"))]
#[allow(dead_code)]
mod apk;
pub(crate) mod buffers;
pub(crate) mod choreographer;
pub(crate) mod fonts;
#[allow(dead_code)]
mod jni;
#[allow(dead_code)]
mod loader;
mod reloc;
#[allow(non_snake_case)]
mod shims;
#[allow(dead_code)]
mod surfaces;

pub(crate) use buffers as byte_buffers;
pub(crate) use choreographer::{has_pending as choreographer_pending, pump as pump_choreographer};
pub(crate) use jni::{
    class_reference, drain_pending_java_calls, environment_pointer, find_native, invoke_native,
    invoke_native_single_float, invoke_viewport_metrics, java_vm_pointer, object_reference,
    record_engine_id, signature_parameter_types, string_reference, with_active_program,
    JNI_VERSION_1_4,
};
pub(crate) use loader::{load_shared_object, LoadedObject};
pub(crate) use shims::pump_current_looper;
pub(crate) use surfaces::{create_surface, surface_size, take_frames};

#[cfg(not(target_family = "wasm"))]
pub(crate) use apk::{
    apk_configured, load_library, load_library_for_file, open_asset, set_apk_path,
    symbol_in_any_library, symbol_in_handle,
};

#[cfg(target_family = "wasm")]
pub(crate) fn set_apk_path(_path: &std::path::Path) {}
#[cfg(target_family = "wasm")]
pub(crate) fn apk_configured() -> bool {
    false
}
#[cfg(target_family = "wasm")]
pub(crate) fn load_library(_name: &str) -> Option<&'static LoadedObject> {
    None
}
#[cfg(target_family = "wasm")]
pub(crate) fn load_library_for_file(_name: &str) -> Option<usize> {
    None
}
#[cfg(target_family = "wasm")]
pub(crate) fn symbol_in_handle(_handle: usize, _name: &str) -> Option<usize> {
    None
}
#[cfg(target_family = "wasm")]
pub(crate) fn symbol_in_any_library(_name: &str) -> Option<usize> {
    None
}
#[cfg(target_family = "wasm")]
pub(crate) fn open_asset(_name: &str) -> Option<std::sync::Arc<Vec<u8>>> {
    None
}

use std::fmt;

use crate::abi::{self, AbiInventory, GuestAbi, HostOs, HostPlatform};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeRuntimePlan {
    pub host: HostPlatform,
    pub inventory: AbiInventory,
    pub selected_guest_abi: Option<GuestAbi>,
    pub branch: NativeBackendBranch,
}

impl NativeRuntimePlan {
    pub fn detect(native_abi_names: &[String]) -> Self {
        Self::new(HostPlatform::detect(), native_abi_names)
    }

    pub fn new(host: HostPlatform, native_abi_names: &[String]) -> Self {
        let inventory = AbiInventory::from_names(native_abi_names);
        let selected_guest_abi = abi::select_guest_abi(&host, &inventory);
        let branch = choose_backend_branch(&host, &inventory, selected_guest_abi);

        Self {
            host,
            inventory,
            selected_guest_abi,
            branch,
        }
    }

    pub fn selected_guest_abi_display(&self) -> String {
        match self.selected_guest_abi {
            Some(abi) => abi.to_string(),
            None => "none".to_owned(),
        }
    }

    pub fn execution_strategy(&self) -> NativeExecutionStrategy {
        match self.branch {
            NativeBackendBranch::NotRequired => NativeExecutionStrategy::NotRequired,
            branch => NativeExecutionStrategy::UnsupportedUntilNativeCode {
                branch,
                missing_primitive: branch.missing_primitive(),
            },
        }
    }
}

fn choose_backend_branch(
    host: &HostPlatform,
    inventory: &AbiInventory,
    selected_guest_abi: Option<GuestAbi>,
) -> NativeBackendBranch {
    if !inventory.has_native_code() {
        return NativeBackendBranch::NotRequired;
    }

    let Some(selected_guest_abi) = selected_guest_abi else {
        return NativeBackendBranch::UnknownGuestAbi;
    };

    if host.os == HostOs::Browser {
        return NativeBackendBranch::BrowserWasm;
    }

    if !host.matches_guest_cpu(selected_guest_abi) {
        return NativeBackendBranch::CpuTranslationBionic;
    }

    match host.os {
        HostOs::Linux => NativeBackendBranch::DirectLinuxBionic,
        HostOs::Macos => NativeBackendBranch::MacosAndroidElfBionic,
        HostOs::Windows | HostOs::Unsupported(_) => NativeBackendBranch::UnsupportedHostNative,
        HostOs::Browser => NativeBackendBranch::BrowserWasm,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeBackendBranch {
    NotRequired,
    DirectLinuxBionic,
    MacosAndroidElfBionic,
    CpuTranslationBionic,
    BrowserWasm,
    UnknownGuestAbi,
    UnsupportedHostNative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeExecutionStrategy {
    NotRequired,
    UnsupportedUntilNativeCode {
        branch: NativeBackendBranch,
        missing_primitive: &'static str,
    },
}

impl NativeExecutionStrategy {
    pub fn status(self) -> String {
        match self {
            Self::NotRequired => "not required".to_owned(),
            Self::UnsupportedUntilNativeCode {
                missing_primitive, ..
            } => format!(
                "unsupported until native code is reached; missing primitive: {missing_primitive}"
            ),
        }
    }
}

impl NativeBackendBranch {
    pub fn missing_primitive(self) -> &'static str {
        match self {
            Self::NotRequired => "none",
            Self::DirectLinuxBionic => "Android ELF loader with Bionic runtime on Linux",
            Self::MacosAndroidElfBionic => "Android ELF loader with Bionic runtime on macOS",
            Self::CpuTranslationBionic => "CPU translation plus Android ELF/Bionic runtime",
            Self::BrowserWasm => "Android ELF/Bionic execution inside browser WebAssembly",
            Self::UnknownGuestAbi => "guest ABI classification",
            Self::UnsupportedHostNative => "native backend for this host platform",
        }
    }
}

impl fmt::Display for NativeBackendBranch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRequired => write!(formatter, "not-required"),
            Self::DirectLinuxBionic => write!(formatter, "direct-linux-bionic"),
            Self::MacosAndroidElfBionic => write!(formatter, "macos-android-elf-bionic"),
            Self::CpuTranslationBionic => write!(formatter, "cpu-translation-bionic"),
            Self::BrowserWasm => write!(formatter, "browser-wasm"),
            Self::UnknownGuestAbi => write!(formatter, "unknown-guest-abi"),
            Self::UnsupportedHostNative => write!(formatter, "unsupported-host-native"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abi::{HostArch, HostOs};

    #[test]
    fn dex_only_apps_do_not_need_native_backend() {
        let host = HostPlatform {
            os: HostOs::Linux,
            arch: HostArch::X86_64,
        };
        let plan = NativeRuntimePlan::new(host, &[]);

        assert_eq!(plan.branch, NativeBackendBranch::NotRequired);
    }

    #[test]
    fn linux_x86_64_same_arch_uses_direct_bionic_branch() {
        let host = HostPlatform {
            os: HostOs::Linux,
            arch: HostArch::X86_64,
        };
        let names = vec!["x86_64".to_owned()];
        let plan = NativeRuntimePlan::new(host, &names);

        assert_eq!(plan.selected_guest_abi, Some(GuestAbi::X86_64));
        assert_eq!(plan.branch, NativeBackendBranch::DirectLinuxBionic);
    }

    #[test]
    fn linux_x86_64_arm_apk_uses_translation_branch() {
        let host = HostPlatform {
            os: HostOs::Linux,
            arch: HostArch::X86_64,
        };
        let names = vec!["arm64-v8a".to_owned()];
        let plan = NativeRuntimePlan::new(host, &names);

        assert_eq!(plan.selected_guest_abi, Some(GuestAbi::Arm64V8a));
        assert_eq!(plan.branch, NativeBackendBranch::CpuTranslationBionic);
    }

    #[test]
    fn macos_arm64_same_arch_uses_macos_loader_branch() {
        let host = HostPlatform {
            os: HostOs::Macos,
            arch: HostArch::Arm64,
        };
        let names = vec!["arm64-v8a".to_owned()];
        let plan = NativeRuntimePlan::new(host, &names);

        assert_eq!(plan.selected_guest_abi, Some(GuestAbi::Arm64V8a));
        assert_eq!(plan.branch, NativeBackendBranch::MacosAndroidElfBionic);
    }

    #[test]
    fn browser_native_inventory_stays_explicitly_unsupported() {
        let host = HostPlatform {
            os: HostOs::Browser,
            arch: HostArch::Unsupported("wasm32".to_owned()),
        };
        let names = vec!["arm64-v8a".to_owned()];
        let plan = NativeRuntimePlan::new(host, &names);

        assert_eq!(plan.selected_guest_abi, Some(GuestAbi::Arm64V8a));
        assert_eq!(plan.branch, NativeBackendBranch::BrowserWasm);
        assert!(matches!(
            plan.execution_strategy(),
            NativeExecutionStrategy::UnsupportedUntilNativeCode {
                branch: NativeBackendBranch::BrowserWasm,
                ..
            }
        ));
    }
}
