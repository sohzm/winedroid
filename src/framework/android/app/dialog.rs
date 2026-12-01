use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexInvocation, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base Dialog.java#Dialog
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/app/Dialog;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &["Landroid/view/Window$Callback;"],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base Dialog.java#Dialog
        MethodSpec {
            name: "<init>",
            proto: "(Landroid/content/Context;I)V",
            handler: init_themed,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Landroid/content/Context;)V",
            handler: init_default_theme,
        },
        // cite: frameworks-base Dialog.java#onCreate, onStart, onStop
        MethodSpec {
            name: "onCreate",
            proto: "(Landroid/os/Bundle;)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "onStart",
            proto: "()V",
            handler: noop_void,
        },
        MethodSpec {
            name: "onStop",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base Dialog.java#getContext, getWindow
        MethodSpec {
            name: "getContext",
            proto: "()Landroid/content/Context;",
            handler: get_context,
        },
        MethodSpec {
            name: "getWindow",
            proto: "()Landroid/view/Window;",
            handler: get_window,
        },
        // cite: frameworks-base Dialog.java#setTitle, setOwnerActivity, create, setVolumeControlStream
        MethodSpec {
            name: "setTitle",
            proto: "(Ljava/lang/CharSequence;)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "setTitle",
            proto: "(I)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "setOwnerActivity",
            proto: "(Landroid/app/Activity;)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "create",
            proto: "()V",
            handler: noop_void,
        },
        MethodSpec {
            name: "setVolumeControlStream",
            proto: "(I)V",
            handler: noop_void,
        },
        // cite: frameworks-base Dialog.java#setContentView
        MethodSpec {
            name: "setContentView",
            proto: "(Landroid/view/View;)V",
            handler: set_content_view,
        },
        MethodSpec {
            name: "setContentView",
            proto: "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
            handler: set_content_view,
        },
        MethodSpec {
            name: "setContentView",
            proto: "(I)V",
            handler: set_content_view_res_id,
        },
        // cite: frameworks-base Dialog.java#findViewById
        MethodSpec {
            name: "findViewById",
            proto: "(I)Landroid/view/View;",
            handler: find_view_by_id,
        },
        // cite: frameworks-base Dialog.java#requestWindowFeature
        MethodSpec {
            name: "requestWindowFeature",
            proto: "(I)Z",
            handler: return_one,
        },
        // cite: frameworks-base Dialog.java#setCancelable, setCanceledOnTouchOutside, setOnCancelListener, setOnDismissListener
        MethodSpec {
            name: "setCancelable",
            proto: "(Z)V",
            handler: set_cancelable,
        },
        MethodSpec {
            name: "setCanceledOnTouchOutside",
            proto: "(Z)V",
            handler: set_canceled_on_touch_outside,
        },
        MethodSpec {
            name: "setOnCancelListener",
            proto: "(Landroid/content/DialogInterface$OnCancelListener;)V",
            handler: set_on_cancel_listener,
        },
        MethodSpec {
            name: "setOnDismissListener",
            proto: "(Landroid/content/DialogInterface$OnDismissListener;)V",
            handler: set_on_dismiss_listener,
        },
        // cite: frameworks-base Dialog.java#show, isShowing, getOnBackInvokedDispatcher
        MethodSpec {
            name: "show",
            proto: "()V",
            handler: show,
        },
        MethodSpec {
            name: "isShowing",
            proto: "()Z",
            handler: is_showing,
        },
        MethodSpec {
            name: "getOnBackInvokedDispatcher",
            proto: "()Landroid/window/OnBackInvokedDispatcher;",
            handler: get_on_back_invoked_dispatcher,
        },
    ],
}];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn init_themed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .dialog_init(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn init_default_theme(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 2 {
        return Ok(None);
    }
    let themed = DexInvocation {
        arguments: smallvec::smallvec![
            invocation.arguments[0].clone(),
            invocation.arguments[1].clone(),
            DexValue::Int(0),
        ],
        ..invocation.clone()
    };
    Ok(call
        .vm()
        .dialog_init(&themed)
        .map(|()| DexExecutionResult::Void))
}

fn get_context(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .dialog_context(invocation)
        .map(DexExecutionResult::Value))
}

fn get_window(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .dialog_window(invocation)
        .map(DexExecutionResult::Value))
}

fn set_content_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_dialog_content_view(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_content_view_res_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .dialog_set_content_view_by_resource(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn find_view_by_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_find_view_by_id(invocation)
        .map(DexExecutionResult::Value))
}

fn set_cancelable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_dialog_cancelable(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_canceled_on_touch_outside(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_dialog_canceled_on_touch_outside(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_on_cancel_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_dialog_on_cancel_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_on_dismiss_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_dialog_on_dismiss_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn show(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .dialog_show(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn is_showing(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .dialog_is_showing(invocation)
        .map(DexExecutionResult::Int))
}

fn get_on_back_invoked_dispatcher(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/window/OnBackInvokedDispatcher;.bootstrap"),
    ))))
}
