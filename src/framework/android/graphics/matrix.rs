use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_PUBLIC,
};

// cite: frameworks-base Matrix.java#Matrix
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/graphics/Matrix;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base Matrix.java#Matrix
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: init_empty,
        },
        // cite: frameworks-base Matrix.java#reset
        MethodSpec {
            name: "reset",
            proto: "()V",
            handler: reset,
        },
        // cite: frameworks-base Matrix.java#preTranslate
        MethodSpec {
            name: "preTranslate",
            proto: "(FF)Z",
            handler: translate,
        },
        // cite: frameworks-base Matrix.java#postTranslate
        MethodSpec {
            name: "postTranslate",
            proto: "(FF)Z",
            handler: translate,
        },
        // cite: frameworks-base Matrix.java#setTranslate
        MethodSpec {
            name: "setTranslate",
            proto: "(FF)V",
            handler: set_translate,
        },
        // cite: frameworks-base Matrix.java#setValues
        MethodSpec {
            name: "setValues",
            proto: "([F)V",
            handler: set_values,
        },
        // cite: frameworks-base Matrix.java#getValues
        MethodSpec {
            name: "getValues",
            proto: "([F)V",
            handler: get_values,
        },
    ],
}];

fn init_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_matrix(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn reset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .matrix_reset(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn translate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .matrix_translate(invocation)
        .map(DexExecutionResult::Int))
}

fn set_translate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .matrix_set_translate(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .matrix_set_values(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .matrix_get_values(invocation)
        .map(|()| DexExecutionResult::Void))
}
