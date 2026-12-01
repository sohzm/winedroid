use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base ViewParent.java#ViewParent
// cite: frameworks-base ViewManager.java#ViewManager
// cite: frameworks-base WindowManager.java#WindowManager, LayoutParams
// cite: frameworks-base WindowManagerImpl.java#WindowManagerImpl
// cite: frameworks-base ViewOutlineProvider.java#ViewOutlineProvider
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/ViewParent;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ViewParent.java#getParent
            MethodSpec {
                name: "getParent",
                proto: "()Landroid/view/ViewParent;",
                handler: get_parent,
            },
            // cite: frameworks-base ViewParent.java#requestDisallowInterceptTouchEvent
            MethodSpec {
                name: "requestDisallowInterceptTouchEvent",
                proto: "(Z)V",
                handler: request_disallow_intercept_touch_event,
            },
            // cite: frameworks-base ViewParent.java#onDescendantInvalidated
            MethodSpec {
                name: "onDescendantInvalidated",
                proto: "(Landroid/view/View;Landroid/view/View;)V",
                handler: on_descendant_invalidated,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/ViewManager;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ViewManager.java#addView
            MethodSpec {
                name: "addView",
                proto: "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                handler: view_manager_add_view,
            },
            // cite: frameworks-base ViewManager.java#removeView
            MethodSpec {
                name: "removeView",
                proto: "(Landroid/view/View;)V",
                handler: view_manager_remove_view,
            },
            // cite: frameworks-base ViewManager.java#updateViewLayout
            MethodSpec {
                name: "updateViewLayout",
                proto: "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                handler: view_manager_update_view_layout,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowManager;",
        superclass: None,
        interfaces: &["Landroid/view/ViewManager;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowManager.java#getDefaultDisplay
            MethodSpec {
                name: "getDefaultDisplay",
                proto: "()Landroid/view/Display;",
                handler: get_default_display,
            },
            // cite: frameworks-base WindowManager.java#getCurrentWindowMetrics
            MethodSpec {
                name: "getCurrentWindowMetrics",
                proto: "()Landroid/view/WindowMetrics;",
                handler: get_current_window_metrics,
            },
            // cite: frameworks-base WindowManager.java#removeViewImmediate
            MethodSpec {
                name: "removeViewImmediate",
                proto: "(Landroid/view/View;)V",
                handler: view_manager_remove_view,
            },
            // cite: frameworks-base ViewManager.java#removeView
            MethodSpec {
                name: "removeView",
                proto: "(Landroid/view/View;)V",
                handler: view_manager_remove_view,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowManager$LayoutParams;",
        superclass: Some("Landroid/view/ViewGroup$LayoutParams;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowManager.java#LayoutParams
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: layout_params_init,
            },
            // cite: frameworks-base WindowManager.java#setTitle
            MethodSpec {
                name: "setTitle",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: layout_params_set_title,
            },
            // cite: frameworks-base WindowManager.java#getTitle
            MethodSpec {
                name: "getTitle",
                proto: "()Ljava/lang/CharSequence;",
                handler: layout_params_get_title,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowManagerImpl;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/view/WindowManager;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/ViewOutlineProvider;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ViewOutlineProvider.java#ViewOutlineProvider
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn get_parent(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let value = call
        .invocation()
        .and_then(|inv| call.vm().read_view_parent(inv))
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(value)))
}

fn request_disallow_intercept_touch_event(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(disallow) = args[1] else {
        return Ok(None);
    };
    call.write_field(
        &args[0],
        &DexFieldId {
            class_descriptor: "Landroid/view/ViewGroup;".to_owned(),
            type_descriptor: "Z".to_owned(),
            name: "disallowIntercept".to_owned(),
        },
        DexValue::Int(i32::from(disallow != 0)),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn on_descendant_invalidated(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_parent_on_descendant_invalidated(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn view_manager_add_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_manager_add_view(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn view_manager_remove_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_manager_remove_view(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn view_manager_update_view_layout(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_manager_update_view_layout(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_default_display(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/view/Display;.bootstrap"),
    ))))
}

fn get_current_window_metrics(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .current_window_metrics(invocation)
        .map(DexExecutionResult::Value))
}

fn layout_params_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .init_window_manager_layout_params(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn layout_params_set_title(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .window_manager_layout_params_set_title(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn layout_params_get_title(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .window_manager_layout_params_title(invocation)
        .map(DexExecutionResult::Value))
}
