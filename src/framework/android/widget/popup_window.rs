use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base PopupWindow.java#PopupWindow, OnDismissListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/PopupWindow;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PopupWindow.java#PopupWindow
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            // cite: frameworks-base PopupWindow.java#setBackgroundDrawable
            MethodSpec {
                name: "setBackgroundDrawable",
                proto: "(Landroid/graphics/drawable/Drawable;)V",
                handler: set_background_drawable,
            },
            // cite: frameworks-base PopupWindow.java#getBackground
            MethodSpec {
                name: "getBackground",
                proto: "()Landroid/graphics/drawable/Drawable;",
                handler: get_background,
            },
            // cite: frameworks-base PopupWindow.java#setInputMethodMode
            MethodSpec {
                name: "setInputMethodMode",
                proto: "(I)V",
                handler: set_input_method_mode,
            },
            // cite: frameworks-base PopupWindow.java#getInputMethodMode
            MethodSpec {
                name: "getInputMethodMode",
                proto: "()I",
                handler: get_input_method_mode,
            },
            // cite: frameworks-base PopupWindow.java#setWindowLayoutType
            MethodSpec {
                name: "setWindowLayoutType",
                proto: "(I)V",
                handler: set_window_layout_type,
            },
            // cite: frameworks-base PopupWindow.java#getWindowLayoutType
            MethodSpec {
                name: "getWindowLayoutType",
                proto: "()I",
                handler: get_window_layout_type,
            },
            // cite: frameworks-base PopupWindow.java#setIsClippedToScreen
            MethodSpec {
                name: "setIsClippedToScreen",
                proto: "(Z)V",
                handler: set_is_clipped_to_screen,
            },
            // cite: frameworks-base PopupWindow.java#setEpicenterBounds
            MethodSpec {
                name: "setEpicenterBounds",
                proto: "(Landroid/graphics/Rect;)V",
                handler: set_epicenter_bounds,
            },
            // cite: frameworks-base PopupWindow.java#getEpicenterBounds
            MethodSpec {
                name: "getEpicenterBounds",
                proto: "()Landroid/graphics/Rect;",
                handler: get_epicenter_bounds,
            },
            // cite: frameworks-base PopupWindow.java#setContentView
            MethodSpec {
                name: "setContentView",
                proto: "(Landroid/view/View;)V",
                handler: set_content_view,
            },
            // cite: frameworks-base PopupWindow.java#getContentView
            MethodSpec {
                name: "getContentView",
                proto: "()Landroid/view/View;",
                handler: get_content_view,
            },
            // cite: frameworks-base PopupWindow.java#getMaxAvailableHeight
            MethodSpec {
                name: "getMaxAvailableHeight",
                proto: "(Landroid/view/View;)I",
                handler: get_max_available_height,
            },
            MethodSpec {
                name: "getMaxAvailableHeight",
                proto: "(Landroid/view/View;I)I",
                handler: get_max_available_height,
            },
            MethodSpec {
                name: "getMaxAvailableHeight",
                proto: "(Landroid/view/View;IZ)I",
                handler: get_max_available_height,
            },
            // cite: frameworks-base PopupWindow.java#showAsDropDown, showAtLocation
            MethodSpec {
                name: "showAsDropDown",
                proto: "(Landroid/view/View;II)V",
                handler: show,
            },
            MethodSpec {
                name: "showAsDropDown",
                proto: "(Landroid/view/View;III)V",
                handler: show,
            },
            MethodSpec {
                name: "showAtLocation",
                proto: "(Landroid/view/View;III)V",
                handler: show,
            },
            // cite: frameworks-base PopupWindow.java#dismiss
            MethodSpec {
                name: "dismiss",
                proto: "()V",
                handler: dismiss,
            },
            // cite: frameworks-base PopupWindow.java#setFocusable, setOutsideTouchable, setClippingEnabled, setSoftInputMode, setAnimationStyle, setWidth, setHeight, setOnDismissListener, setTouchInterceptor, update
            MethodSpec {
                name: "setFocusable",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setOutsideTouchable",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setClippingEnabled",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSoftInputMode",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setAnimationStyle",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setWidth",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setHeight",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setOnDismissListener",
                proto: "(Landroid/widget/PopupWindow$OnDismissListener;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setTouchInterceptor",
                proto: "(Landroid/view/View$OnTouchListener;)V",
                handler: noop_void,
            },
            // cite: frameworks-base PopupWindow.java#update
            MethodSpec {
                name: "update",
                proto: "()V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(II)V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(IIII)V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(IIIIZ)V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(Landroid/view/View;II)V",
                handler: update,
            },
            MethodSpec {
                name: "update",
                proto: "(Landroid/view/View;IIII)V",
                handler: update,
            },
            // cite: frameworks-base PopupWindow.java#setOverlapAnchor
            MethodSpec {
                name: "setOverlapAnchor",
                proto: "(Z)V",
                handler: set_overlap_anchor,
            },
            // cite: frameworks-base PopupWindow.java#isShowing
            MethodSpec {
                name: "isShowing",
                proto: "()Z",
                handler: is_showing,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/PopupWindow$OnDismissListener;",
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

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn set_background_drawable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_background(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_background(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_background(invocation)
        .map(DexExecutionResult::Value))
}

fn set_input_method_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_input_method_mode(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_input_method_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_input_method_mode(invocation)
        .map(DexExecutionResult::Int))
}

fn set_window_layout_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_window_layout_type(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_window_layout_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_window_layout_type(invocation)
        .map(DexExecutionResult::Int))
}

fn set_is_clipped_to_screen(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_is_clipped_to_screen(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_epicenter_bounds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_epicenter_bounds(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_epicenter_bounds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_epicenter_bounds(invocation)
        .map(DexExecutionResult::Value))
}

fn set_content_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_content_view(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_content_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_popup_window_content_view(invocation)
        .map(DexExecutionResult::Value))
}

fn get_max_available_height(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .popup_window_max_available_height(invocation)
        .map(DexExecutionResult::Int))
}

fn show(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .show_popup_window(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn update(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .update_popup_window(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn dismiss(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .dismiss_popup_window(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_overlap_anchor(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_popup_window_overlap_anchor(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn is_showing(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .popup_window_is_showing(invocation)
        .map(DexExecutionResult::Int))
}
