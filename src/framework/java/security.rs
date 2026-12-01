use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: libcore Security.java#getProviders
// cite: libcore Provider.java#Provider, getName
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/security/Security;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | crate::framework::ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getProviders",
                proto: "()[Ljava/security/Provider;",
                handler: get_providers,
            },
            MethodSpec {
                name: "getProvider",
                proto: "(Ljava/lang/String;)Ljava/security/Provider;",
                handler: return_null,
            },
            MethodSpec {
                name: "getProperty",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: return_null,
            },
            MethodSpec {
                name: "addProvider",
                proto: "(Ljava/security/Provider;)I",
                handler: return_zero,
            },
            MethodSpec {
                name: "removeProvider",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setProperty",
                proto: "(Ljava/lang/String;Ljava/lang/String;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/security/Provider;",
        superclass: Some("Ljava/util/Properties;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | crate::framework::ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Provider.java#getName
            MethodSpec {
                name: "getName",
                proto: "()Ljava/lang/String;",
                handler: provider_get_name,
            },
            MethodSpec {
                name: "getInfo",
                proto: "()Ljava/lang/String;",
                handler: return_null,
            },
            MethodSpec {
                name: "getVersion",
                proto: "()D",
                handler: return_zero,
            },
            MethodSpec {
                name: "getVersionStr",
                proto: "()Ljava/lang/String;",
                handler: return_empty_string,
            },
            MethodSpec {
                name: "getService",
                proto: "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/Provider$Service;",
                handler: return_null,
            },
            MethodSpec {
                name: "getProperty",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: return_null,
            },
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: provider_get_name,
            },
        ],
    },
];

fn get_providers(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(call.alloc_filled_array(
        "[Ljava/security/Provider;",
        vec![DexValue::Reference(Rc::from(
            "Ljava/security/Provider;:AndroidOpenSSL",
        ))],
    ))))
}

// cite: libcore Provider.java#getName
fn provider_get_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Reference(reference)) = call.arg(0) else {
        return Ok(None);
    };
    let name = reference
        .strip_prefix("Ljava/security/Provider;:")
        .unwrap_or("AndroidOpenSSL");
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        name,
    )))))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_empty_string(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        "",
    )))))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}
