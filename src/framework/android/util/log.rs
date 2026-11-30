use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base Log.java#Log
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/util/Log;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base Log.java#d
        MethodSpec {
            name: "d",
            proto: "(Ljava/lang/String;Ljava/lang/String;)I",
            handler: return_zero,
        },
        // cite: frameworks-base Log.java#w
        MethodSpec {
            name: "w",
            proto: "(Ljava/lang/String;Ljava/lang/String;)I",
            handler: return_zero,
        },
        MethodSpec {
            name: "w",
            proto: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)I",
            handler: return_zero,
        },
        // cite: frameworks-base Log.java#isLoggable
        MethodSpec {
            name: "isLoggable",
            proto: "(Ljava/lang/String;I)Z",
            handler: return_zero,
        },
        // cite: frameworks-base Log.java#i
        MethodSpec {
            name: "i",
            proto: "(Ljava/lang/String;Ljava/lang/String;)I",
            handler: return_zero,
        },
        // cite: frameworks-base Log.java#e
        MethodSpec {
            name: "e",
            proto: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)I",
            handler: return_zero,
        },
    ],
}];

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}
