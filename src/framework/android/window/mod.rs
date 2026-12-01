use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base OnBackInvokedDispatcher.java#OnBackInvokedDispatcher
// cite: frameworks-base OnBackInvokedCallback.java#OnBackInvokedCallback
// cite: frameworks-base OnBackAnimationCallback.java#OnBackAnimationCallback
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/window/OnBackInvokedCallback;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/window/OnBackAnimationCallback;",
        superclass: None,
        interfaces: &["Landroid/window/OnBackInvokedCallback;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/window/OnBackInvokedDispatcher;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowOnBackInvokedDispatcher.java#registerOnBackInvokedCallback, registerOnBackInvokedCallbackUnchecked
            MethodSpec {
                name: "registerOnBackInvokedCallback",
                proto: "(ILandroid/window/OnBackInvokedCallback;)V",
                handler: register_callback,
            },
            // cite: frameworks-base WindowOnBackInvokedDispatcher.java#unregisterOnBackInvokedCallback
            MethodSpec {
                name: "unregisterOnBackInvokedCallback",
                proto: "(Landroid/window/OnBackInvokedCallback;)V",
                handler: unregister_callback,
            },
        ],
    },
];

fn register_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .register_on_back_invoked_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn unregister_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .unregister_on_back_invoked_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}
