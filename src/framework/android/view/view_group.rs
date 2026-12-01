use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base ViewGroup.java#ViewGroup, LayoutParams, MarginLayoutParams, OnHierarchyChangeListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/ViewGroup;",
        superclass: Some("Landroid/view/View;"),
        interfaces: &["Landroid/view/ViewParent;", "Landroid/view/ViewManager;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ViewGroup.java#ViewGroup
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            // cite: frameworks-base ViewGroup.java#onAttachedToWindow, onDetachedFromWindow
            MethodSpec {
                name: "onAttachedToWindow",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onDetachedFromWindow",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base ViewGroup.java#requestDisallowInterceptTouchEvent, FLAG_DISALLOW_INTERCEPT
            MethodSpec {
                name: "requestDisallowInterceptTouchEvent",
                proto: "(Z)V",
                handler: request_disallow_intercept_touch_event,
            },
            // cite: frameworks-base ViewGroup.java#onDescendantInvalidated
            MethodSpec {
                name: "onDescendantInvalidated",
                proto: "(Landroid/view/View;Landroid/view/View;)V",
                handler: on_descendant_invalidated,
            },
            // cite: frameworks-base ViewGroup.java#onLayout, dispatchDraw
            MethodSpec {
                name: "onLayout",
                proto: "(ZIIII)V",
                handler: on_layout,
            },
            MethodSpec {
                name: "draw",
                proto: "(Landroid/graphics/Canvas;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onDraw",
                proto: "(Landroid/graphics/Canvas;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "dispatchDraw",
                proto: "(Landroid/graphics/Canvas;)V",
                handler: noop_void,
            },
            // cite: frameworks-base ViewGroup.java#generateDefaultLayoutParams, checkLayoutParams
            MethodSpec {
                name: "generateDefaultLayoutParams",
                proto: "()Landroid/view/ViewGroup$LayoutParams;",
                handler: generate_default_layout_params,
            },
            MethodSpec {
                name: "checkLayoutParams",
                proto: "(Landroid/view/ViewGroup$LayoutParams;)Z",
                handler: check_layout_params,
            },
            // cite: frameworks-base ViewGroup.java#requestFocus, clearFocus, focusableViewAvailable, shouldDelayChildPressedState
            MethodSpec {
                name: "requestFocus",
                proto: "()Z",
                handler: request_focus,
            },
            MethodSpec {
                name: "requestFocus",
                proto: "(I)Z",
                handler: request_focus,
            },
            MethodSpec {
                name: "requestFocus",
                proto: "(ILandroid/graphics/Rect;)Z",
                handler: request_focus,
            },
            MethodSpec {
                name: "clearFocus",
                proto: "()V",
                handler: clear_focus,
            },
            MethodSpec {
                name: "focusableViewAvailable",
                proto: "(Landroid/view/View;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "shouldDelayChildPressedState",
                proto: "()Z",
                handler: should_delay_child_pressed_state,
            },
            // cite: frameworks-base ViewGroup.java#setOnHierarchyChangeListener
            MethodSpec {
                name: "setOnHierarchyChangeListener",
                proto: "(Landroid/view/ViewGroup$OnHierarchyChangeListener;)V",
                handler: set_on_hierarchy_change_listener,
            },
            // cite: frameworks-base ViewGroup.java#removeAllViews, removeView, removeViewAt
            MethodSpec {
                name: "removeAllViews",
                proto: "()V",
                handler: remove_all_views,
            },
            MethodSpec {
                name: "removeView",
                proto: "(Landroid/view/View;)V",
                handler: remove_view,
            },
            MethodSpec {
                name: "removeViewAt",
                proto: "(I)V",
                handler: remove_view_at,
            },
            // cite: frameworks-base ViewGroup.java#addView, addViewInLayout
            MethodSpec {
                name: "addView",
                proto: "(Landroid/view/View;)V",
                handler: add_view,
            },
            MethodSpec {
                name: "addView",
                proto: "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                handler: add_view_with_layout_params,
            },
            MethodSpec {
                name: "addView",
                proto: "(Landroid/view/View;I)V",
                handler: add_view_at_index,
            },
            MethodSpec {
                name: "addView",
                proto: "(Landroid/view/View;ILandroid/view/ViewGroup$LayoutParams;)V",
                handler: add_view_at_index_with_params,
            },
            MethodSpec {
                name: "addViewInLayout",
                proto: "(Landroid/view/View;ILandroid/view/ViewGroup$LayoutParams;Z)Z",
                handler: add_view_in_layout,
            },
            // cite: frameworks-base ViewGroup.java#getChildCount, getChildAt
            MethodSpec {
                name: "getChildCount",
                proto: "()I",
                handler: get_child_count,
            },
            MethodSpec {
                name: "getChildAt",
                proto: "(I)Landroid/view/View;",
                handler: get_child_at,
            },
            // cite: frameworks-base ViewGroup.java#setDescendantFocusability, getDescendantFocusability
            MethodSpec {
                name: "setDescendantFocusability",
                proto: "(I)V",
                handler: set_descendant_focusability,
            },
            MethodSpec {
                name: "getDescendantFocusability",
                proto: "()I",
                handler: get_descendant_focusability,
            },
            // cite: frameworks-base ViewGroup.java#setClipChildren, getClipChildren, setClipToPadding, getClipToPadding
            MethodSpec {
                name: "setClipChildren",
                proto: "(Z)V",
                handler: set_clip_flag,
            },
            MethodSpec {
                name: "setClipToPadding",
                proto: "(Z)V",
                handler: set_clip_flag,
            },
            MethodSpec {
                name: "getClipChildren",
                proto: "()Z",
                handler: get_clip_flag,
            },
            MethodSpec {
                name: "getClipToPadding",
                proto: "()Z",
                handler: get_clip_flag,
            },
            // cite: frameworks-base ViewGroup.java#requestLayout, setLayoutTransition
            MethodSpec {
                name: "requestLayout",
                proto: "()V",
                handler: request_layout,
            },
            MethodSpec {
                name: "setLayoutTransition",
                proto: "(Landroid/animation/LayoutTransition;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/ViewGroup$LayoutParams;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ViewGroup.java#LayoutParams
            MethodSpec {
                name: "<init>",
                proto: "(II)V",
                handler: layout_params_init_size,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/ViewGroup$MarginLayoutParams;",
        superclass: Some("Landroid/view/ViewGroup$LayoutParams;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ViewGroup.java#MarginLayoutParams
            MethodSpec {
                name: "<init>",
                proto: "(II)V",
                handler: layout_params_init_size,
            },
            // cite: frameworks-base ViewGroup.java#setMargins
            MethodSpec {
                name: "setMargins",
                proto: "(IIII)V",
                handler: set_margins,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/ViewGroup$OnHierarchyChangeListener;",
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

fn view_group_field(type_descriptor: &str, name: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/ViewGroup;".to_owned(),
        type_descriptor: type_descriptor.to_owned(),
        name: name.to_owned(),
    }
}

fn clip_field(method_name: &str) -> DexFieldId {
    let name = if method_name.ends_with("ClipChildren") {
        "clipChildren"
    } else {
        "clipToPadding"
    };
    view_group_field("Z", name)
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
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
        &view_group_field("Z", "disallowIntercept"),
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

fn on_layout(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_on_layout(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn generate_default_layout_params(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().generate_default_layout_params(),
    )))
}

fn check_layout_params(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_group_check_layout_params(invocation)
        .map(DexExecutionResult::Int))
}

fn request_focus(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .request_view_focus(invocation)
        .map(DexExecutionResult::Int))
}

fn clear_focus(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .clear_view_focus(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn should_delay_child_pressed_state(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

fn set_on_hierarchy_change_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_hierarchy_change_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn remove_all_views(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call.vm().view_group_remove_all_views(invocation).is_none() {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn remove_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_group_remove_view(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn remove_view_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_group_remove_view_at(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn add_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call.vm().view_group_add_view(invocation).is_none() {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn add_view_with_layout_params(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_group_add_view_with_layout_params(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn add_view_at_index(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_group_add_view_at_index(invocation, false)
        .map(|()| DexExecutionResult::Void))
}

fn add_view_at_index_with_params(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_group_add_view_at_index(invocation, true)
        .map(|()| DexExecutionResult::Void))
}

fn add_view_in_layout(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_group_add_view_in_layout(invocation)
        .map(DexExecutionResult::Int))
}

fn get_child_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let value = call
        .invocation()
        .and_then(|inv| call.vm().view_group_child_count(inv))
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(value)))
}

fn get_child_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_group_child_at(invocation)
        .map(DexExecutionResult::Value))
}

fn set_descendant_focusability(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field(invocation, &view_group_field("I", "descendantFocusability"))
        .map(|()| DexExecutionResult::Void))
}

fn get_descendant_focusability(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_int_field(
            invocation,
            &view_group_field("I", "descendantFocusability"),
            0,
        )
        .map(DexExecutionResult::Int))
}

fn set_clip_flag(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field(invocation, &clip_field(call.method().name.as_str()))
        .map(|()| DexExecutionResult::Void))
}

fn get_clip_flag(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_int_field(invocation, &clip_field(call.method().name.as_str()), 1)
        .map(DexExecutionResult::Int))
}

fn request_layout(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call.vm().write_view_layout_requested(invocation).is_none() {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn layout_params_init_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_group_layout_params_size(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_margins(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_group_margin_layout_params_margins(invocation)
        .map(|()| DexExecutionResult::Void))
}
