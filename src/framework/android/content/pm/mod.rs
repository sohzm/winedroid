use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, InstanceFieldSpec, MethodSpec,
    ACC_ABSTRACT, ACC_PUBLIC,
};

// cite: frameworks-base PackageManager.java#PackageManager
// cite: frameworks-base PackageItemInfo.java#PackageItemInfo
// cite: frameworks-base ComponentInfo.java#ComponentInfo
// cite: frameworks-base ApplicationInfo.java#ApplicationInfo
// cite: frameworks-base PackageInfo.java#PackageInfo
// cite: frameworks-base ActivityInfo.java#ActivityInfo
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PackageManager.java#hasSystemFeature
            MethodSpec {
                name: "hasSystemFeature",
                proto: "(Ljava/lang/String;)Z",
                handler: return_zero,
            },
            // cite: frameworks-base ApplicationPackageManager.java#checkPermission
            MethodSpec {
                name: "checkPermission",
                proto: "(Ljava/lang/String;Ljava/lang/String;)I",
                handler: check_permission,
            },
            // cite: frameworks-base PackageManager.java#getApplicationInfo
            MethodSpec {
                name: "getApplicationInfo",
                proto: "(Ljava/lang/String;I)Landroid/content/pm/ApplicationInfo;",
                handler: get_application_info,
            },
            // cite: frameworks-base PackageManager.java#getPackageInfo
            MethodSpec {
                name: "getPackageInfo",
                proto: "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
                handler: get_package_info,
            },
            MethodSpec {
                name: "getPackageInfo",
                proto: "(Ljava/lang/String;Landroid/content/pm/PackageManager$PackageInfoFlags;)Landroid/content/pm/PackageInfo;",
                handler: get_package_info,
            },
            // cite: frameworks-base PackageManager.java#getActivityInfo
            MethodSpec {
                name: "getActivityInfo",
                proto: "(Landroid/content/ComponentName;I)Landroid/content/pm/ActivityInfo;",
                handler: get_activity_info,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageItemInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ComponentInfo;",
        superclass: Some("Landroid/content/pm/PackageItemInfo;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ApplicationInfo;",
        superclass: Some("Landroid/content/pm/PackageItemInfo;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[InstanceFieldSpec {
            name: "applicationInfo",
            type_descriptor: "Landroid/content/pm/ApplicationInfo;",
            default: package_info_application_info,
            writable: true,
        }],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/Signature;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[InstanceFieldSpec {
            name: "bytes",
            type_descriptor: "[B",
            default: default_null,
            writable: true,
        }],
        methods: &[
            // cite: frameworks-base Signature.java#toByteArray
            MethodSpec {
                name: "toByteArray",
                proto: "()[B",
                handler: signature_to_byte_array,
            },
            // cite: frameworks-base Signature.java#toCharsString
            MethodSpec {
                name: "toCharsString",
                proto: "()Ljava/lang/String;",
                handler: signature_to_chars,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ActivityInfo;",
        superclass: Some("Landroid/content/pm/ComponentInfo;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[
            InstanceFieldSpec {
                name: "parentActivityName",
                type_descriptor: "Ljava/lang/String;",
                default: default_null,
                writable: true,
            },
            InstanceFieldSpec {
                name: "metaData",
                type_descriptor: "Landroid/os/Bundle;",
                default: default_null,
                writable: true,
            },
        ],
        methods: &[],
    },
];

fn package_info_application_info(
    _ctx: &FrameworkFieldContext<'_>,
    _object: &DexValue,
) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/content/pm/PackageInfo;.applicationInfo:Landroid/content/pm/ApplicationInfo;",
    )))
}

fn default_null(_ctx: &FrameworkFieldContext<'_>, _object: &DexValue) -> Option<DexValue> {
    Some(DexValue::Null)
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn get_application_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .package_manager_application_info(invocation)
        .map(DexExecutionResult::Value))
}

fn get_package_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .package_manager_package_info(invocation)
        .map(DexExecutionResult::Value))
}

fn signature_to_byte_array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .signature_bytes(invocation)
        .map(DexExecutionResult::Value))
}

fn signature_to_chars(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .signature_chars(invocation)
        .map(DexExecutionResult::Value))
}

fn check_permission(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .package_manager_check_permission(invocation)
        .map(DexExecutionResult::Int))
}

fn get_activity_info(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/pm/ActivityInfo;.bootstrap"),
    ))))
}
