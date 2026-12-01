use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base Application.java#Application
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/app/Application;",
    superclass: Some("Landroid/content/ContextWrapper;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base Application.java#Application
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base Application.java#onCreate
        MethodSpec {
            name: "onCreate",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base Application.java#getProcessName
        MethodSpec {
            name: "getProcessName",
            proto: "()Ljava/lang/String;",
            handler: get_process_name,
        },
    ],
}];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn get_process_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        call.vm().bootstrap_process_name(),
    )))))
}
