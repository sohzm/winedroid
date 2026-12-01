use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE,
    ACC_PUBLIC,
};

// cite: frameworks-base Choreographer.java#Choreographer, FrameCallback
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/Choreographer;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Choreographer.java#getInstance
            MethodSpec {
                name: "getInstance",
                proto: "()Landroid/view/Choreographer;",
                handler: get_instance,
            },
            // cite: frameworks-base Choreographer.java#postFrameCallback
            MethodSpec {
                name: "postFrameCallback",
                proto: "(Landroid/view/Choreographer$FrameCallback;)V",
                handler: post_frame_callback,
            },
            // cite: frameworks-base Choreographer.java#removeFrameCallback
            MethodSpec {
                name: "removeFrameCallback",
                proto: "(Landroid/view/Choreographer$FrameCallback;)V",
                handler: remove_frame_callback,
            },
            // cite: frameworks-base Choreographer.java#postFrameCallbackDelayed
            MethodSpec {
                name: "postFrameCallbackDelayed",
                proto: "(Landroid/view/Choreographer$FrameCallback;J)V",
                handler: post_frame_callback_delayed,
            },
            // cite: frameworks-base Choreographer.java#postCallback
            MethodSpec {
                name: "postCallback",
                proto: "(ILjava/lang/Runnable;Ljava/lang/Object;)V",
                handler: post_callback,
            },
            // cite: frameworks-base Choreographer.java#postCallbackDelayed
            MethodSpec {
                name: "postCallbackDelayed",
                proto: "(ILjava/lang/Runnable;Ljava/lang/Object;J)V",
                handler: post_callback_delayed,
            },
            // cite: frameworks-base Choreographer.java#removeCallbacks
            MethodSpec {
                name: "removeCallbacks",
                proto: "(ILjava/lang/Runnable;Ljava/lang/Object;)V",
                handler: remove_callbacks,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/Choreographer$FrameCallback;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn get_instance(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/view/Choreographer;:main"),
    ))))
}

fn post_frame_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_choreographer_frame_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn remove_frame_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .remove_choreographer_frame_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn post_frame_callback_delayed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_delayed_choreographer_frame_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn post_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_choreographer_callback(invocation, false)
        .map(|()| DexExecutionResult::Void))
}

fn post_callback_delayed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_choreographer_callback(invocation, true)
        .map(|()| DexExecutionResult::Void))
}

fn remove_callbacks(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .remove_choreographer_callbacks(invocation)
        .map(|()| DexExecutionResult::Void))
}
