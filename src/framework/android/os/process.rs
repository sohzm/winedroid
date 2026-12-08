use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC, ACC_STATIC,
};

// cite: frameworks-base Process.java#Process
// cite: frameworks-base StrictMode.java#StrictMode
// cite: frameworks-base Trace.java#Trace
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/os/Process;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Process.java#myPid
            MethodSpec {
                name: "myPid",
                proto: "()I",
                handler: my_pid,
            },
            // cite: frameworks-base Process.java#myUid
            MethodSpec {
                name: "myUid",
                proto: "()I",
                handler: my_uid,
            },
            // cite: frameworks-base Process.java#myTid, getThreadPriority
            MethodSpec {
                name: "myTid",
                proto: "()I",
                handler: my_pid,
            },
            MethodSpec {
                name: "getThreadPriority",
                proto: "(I)I",
                handler: return_zero,
            },
            // cite: frameworks-base Process.java#myUserHandle
            MethodSpec {
                name: "myUserHandle",
                proto: "()Landroid/os/UserHandle;",
                handler: my_user_handle,
            },
            // cite: frameworks-base Process.java#setThreadPriority
            MethodSpec {
                name: "setThreadPriority",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setThreadPriority",
                proto: "(II)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/StrictMode;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base StrictMode.java#getVmPolicy
            MethodSpec {
                name: "getVmPolicy",
                proto: "()Landroid/os/StrictMode$VmPolicy;",
                handler: get_vm_policy,
            },
            // cite: frameworks-base StrictMode.java#setVmPolicy
            MethodSpec {
                name: "setVmPolicy",
                proto: "(Landroid/os/StrictMode$VmPolicy;)V",
                handler: noop_void,
            },
            // cite: frameworks-base StrictMode.java#getThreadPolicy
            MethodSpec {
                name: "getThreadPolicy",
                proto: "()Landroid/os/StrictMode$ThreadPolicy;",
                handler: get_thread_policy,
            },
            // cite: frameworks-base StrictMode.java#setThreadPolicy
            MethodSpec {
                name: "setThreadPolicy",
                proto: "(Landroid/os/StrictMode$ThreadPolicy;)V",
                handler: noop_void,
            },
            // cite: frameworks-base StrictMode.java#allowThreadDiskReads
            MethodSpec {
                name: "allowThreadDiskReads",
                proto: "()Landroid/os/StrictMode$ThreadPolicy;",
                handler: get_thread_policy,
            },
            // cite: frameworks-base StrictMode.java#allowThreadDiskWrites
            MethodSpec {
                name: "allowThreadDiskWrites",
                proto: "()Landroid/os/StrictMode$ThreadPolicy;",
                handler: get_thread_policy,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/StrictMode$ThreadPolicy;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/StrictMode$ThreadPolicy$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/os/StrictMode$ThreadPolicy;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "permitDiskReads",
                proto: "()Landroid/os/StrictMode$ThreadPolicy$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "permitDiskWrites",
                proto: "()Landroid/os/StrictMode$ThreadPolicy$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "permitAll",
                proto: "()Landroid/os/StrictMode$ThreadPolicy$Builder;",
                handler: return_self,
            },
            // cite: frameworks-base StrictMode.java#ThreadPolicy
            MethodSpec {
                name: "detectNetwork",
                proto: "()Landroid/os/StrictMode$ThreadPolicy$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "detectResourceMismatches",
                proto: "()Landroid/os/StrictMode$ThreadPolicy$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "detectUnbufferedIo",
                proto: "()Landroid/os/StrictMode$ThreadPolicy$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "penaltyLog",
                proto: "()Landroid/os/StrictMode$ThreadPolicy$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "build",
                proto: "()Landroid/os/StrictMode$ThreadPolicy;",
                handler: get_thread_policy,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/StrictMode$VmPolicy;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/Trace;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Trace.java#beginSection
            MethodSpec {
                name: "beginSection",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            // cite: frameworks-base Trace.java#endSection
            MethodSpec {
                name: "endSection",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base Trace.java#setCounter
            MethodSpec {
                name: "setCounter",
                proto: "(Ljava/lang/String;J)V",
                handler: noop_void,
            },
            // cite: frameworks-base Trace.java#isEnabled
            MethodSpec {
                name: "isEnabled",
                proto: "()Z",
                handler: return_zero,
            },
        ],
    },
    // cite: frameworks-base UserManager.java#UserManager, isUserUnlocked
    FrameworkClassSpec {
        descriptor: "Landroid/os/UserManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "isUserUnlocked",
                proto: "()Z",
                handler: return_one,
            },
            // cite: frameworks-base UserManager.java#getUserProfiles
            MethodSpec {
                name: "getUserProfiles",
                proto: "()Ljava/util/List;",
                handler: user_manager_get_user_profiles,
            },
            // cite: frameworks-base UserManager.java#getSerialNumberForUser
            MethodSpec {
                name: "getSerialNumberForUser",
                proto: "(Landroid/os/UserHandle;)J",
                handler: return_zero_long,
            },
            // cite: frameworks-base UserManager.java#isQuietModeEnabled, isUserUnlocked
            MethodSpec {
                name: "isQuietModeEnabled",
                proto: "(Landroid/os/UserHandle;)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "isUserUnlocked",
                proto: "(Landroid/os/UserHandle;)Z",
                handler: return_one,
            },
            // cite: frameworks-base UserManager.java#getApplicationRestrictions
            MethodSpec {
                name: "getApplicationRestrictions",
                proto: "(Ljava/lang/String;)Landroid/os/Bundle;",
                handler: user_manager_empty_bundle,
            },
        ],
    },
    // cite: frameworks-base UserHandle.java#UserHandle, equals
    FrameworkClassSpec {
        descriptor: "Landroid/os/UserHandle;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "equals",
            proto: "(Ljava/lang/Object;)Z",
            handler: user_handle_equals,
        }],
    },
];

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn my_pid(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1000)))
}

fn my_uid(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(10000)))
}

fn get_vm_policy(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/StrictMode$VmPolicy;:default"),
    ))))
}

fn get_thread_policy(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/StrictMode$ThreadPolicy;:default"),
    ))))
}

fn return_self(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call.arg(0).cloned().map(DexExecutionResult::Value))
}

// cite: frameworks-base UserManager.java#getUserProfiles
fn user_manager_get_user_profiles(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let list = call.alloc_object("Ljava/util/ArrayList;");
    let list_key = call.value_identity_key(&list);
    let user = DexValue::Reference(Rc::from("Landroid/os/UserHandle;:0"));
    call.collections_mut()
        .list_entries
        .insert(list_key, vec![user]);
    Ok(Some(DexExecutionResult::Value(list)))
}

fn return_zero_long(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Long(0))))
}

// cite: frameworks-base Process.java#myUserHandle
fn my_user_handle(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/UserHandle;:0"),
    ))))
}

// cite: frameworks-base UserHandle.java#equals
fn user_handle_equals(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([lhs, rhs]) = call.args() else {
        return Ok(None);
    };
    let eq = call.value_identity_key(lhs) == call.value_identity_key(rhs);
    Ok(Some(DexExecutionResult::Int(i32::from(eq))))
}

// cite: frameworks-base UserManager.java#getApplicationRestrictions
fn user_manager_empty_bundle(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let bundle = call.alloc_object("Landroid/os/Bundle;");
    Ok(Some(DexExecutionResult::Value(bundle)))
}
