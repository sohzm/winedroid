use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base ContextThemeWrapper.java#ContextThemeWrapper
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/view/ContextThemeWrapper;",
    superclass: Some("Landroid/content/ContextWrapper;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base ContextThemeWrapper.java#ContextThemeWrapper
        MethodSpec {
            name: "<init>",
            proto: "(Landroid/content/Context;I)V",
            handler: init_with_theme,
        },
    ],
}];

fn init_with_theme(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_theme_wrapper_init(invocation)
        .map(|()| DexExecutionResult::Void))
}
