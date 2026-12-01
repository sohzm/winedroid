use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_FINAL, ACC_PUBLIC,
};

// cite: frameworks-base ContentValues.java#ContentValues, put
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/content/ContentValues;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &["Landroid/os/Parcelable;"],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_init,
        },
        MethodSpec {
            name: "put",
            proto: "(Ljava/lang/String;Ljava/lang/String;)V",
            handler: put_string,
        },
        MethodSpec {
            name: "put",
            proto: "(Ljava/lang/String;Ljava/lang/Long;)V",
            handler: put_long,
        },
    ],
}];

fn noop_init(_: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn put_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_content_values_string(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn put_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_content_values_long(invocation)
        .map(|()| DexExecutionResult::Void))
}
