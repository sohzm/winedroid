use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: androidx PreferenceManager.java#PreferenceManager
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroidx/preference/PreferenceManager;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: androidx PreferenceManager.java#getDefaultSharedPreferences
        MethodSpec {
            name: "getDefaultSharedPreferences",
            proto: "(Landroid/content/Context;)Landroid/content/SharedPreferences;",
            handler: get_default_shared_preferences,
        },
    ],
}];

pub(crate) fn get_default_shared_preferences(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(context) = call.arg(0) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .default_shared_preferences_reference_for_context(context)
        .map(DexExecutionResult::Value))
}
