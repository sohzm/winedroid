use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_FINAL, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base Window.java#Window, Callback
// cite: frameworks-base WindowInsetsController.java#WindowInsetsController
// cite: frameworks-base WindowMetrics.java#WindowMetrics
// cite: frameworks-base Display.java#Display
// cite: frameworks-base DecorView.java#DecorView
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Lcom/android/internal/policy/DecorView;",
        superclass: Some("Landroid/widget/FrameLayout;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/Window;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PhoneWindow.java#requestFeature
            MethodSpec {
                name: "requestFeature",
                proto: "(I)Z",
                handler: window_request_feature,
            },
            // cite: frameworks-base PhoneWindow.java#getDecorView, peekDecorView
            MethodSpec {
                name: "getDecorView",
                proto: "()Landroid/view/View;",
                handler: window_decor_view,
            },
            MethodSpec {
                name: "peekDecorView",
                proto: "()Landroid/view/View;",
                handler: window_decor_view,
            },
            // cite: frameworks-base Window.java#getCallback, setCallback, getAttributes, setAttributes
            MethodSpec {
                name: "getCallback",
                proto: "()Landroid/view/Window$Callback;",
                handler: window_get_callback,
            },
            MethodSpec {
                name: "setCallback",
                proto: "(Landroid/view/Window$Callback;)V",
                handler: window_set_callback,
            },
            MethodSpec {
                name: "getAttributes",
                proto: "()Landroid/view/WindowManager$LayoutParams;",
                handler: window_get_attributes,
            },
            MethodSpec {
                name: "setAttributes",
                proto: "(Landroid/view/WindowManager$LayoutParams;)V",
                handler: window_set_attributes,
            },
            // cite: frameworks-base Window.java#setDecorFitsSystemWindows, setStatusBarContrastEnforced, setNavigationBarContrastEnforced, isStatusBarContrastEnforced, isNavigationBarContrastEnforced
            MethodSpec {
                name: "setDecorFitsSystemWindows",
                proto: "(Z)V",
                handler: window_set_decor_fits_system_windows,
            },
            MethodSpec {
                name: "setStatusBarContrastEnforced",
                proto: "(Z)V",
                handler: window_set_contrast_enforced,
            },
            MethodSpec {
                name: "setNavigationBarContrastEnforced",
                proto: "(Z)V",
                handler: window_set_contrast_enforced,
            },
            MethodSpec {
                name: "isStatusBarContrastEnforced",
                proto: "()Z",
                handler: window_is_contrast_enforced,
            },
            MethodSpec {
                name: "isNavigationBarContrastEnforced",
                proto: "()Z",
                handler: window_is_contrast_enforced,
            },
            // cite: frameworks-base Window.java#addFlags, setBackgroundDrawableResource, setBackgroundDrawable, setBackgroundBlurRadius, setLayout, setGravity, setDimAmount, setWindowAnimations, setSoftInputMode, clearFlags, setFlags, setType
            // cite: frameworks-base PhoneWindow.java#setElevation
            MethodSpec {
                name: "addFlags",
                proto: "(I)V",
                handler: window_add_flags,
            },
            MethodSpec {
                name: "setBackgroundDrawableResource",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setBackgroundDrawable",
                proto: "(Landroid/graphics/drawable/Drawable;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setBackgroundBlurRadius",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setLayout",
                proto: "(II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setGravity",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setDimAmount",
                proto: "(F)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setWindowAnimations",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSoftInputMode",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "clearFlags",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setElevation",
                proto: "(F)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setFlags",
                proto: "(II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setType",
                proto: "(I)V",
                handler: noop_void,
            },
            // cite: frameworks-base Window.java#setStatusBarColor, setNavigationBarColor, getStatusBarColor, getNavigationBarColor
            MethodSpec {
                name: "setStatusBarColor",
                proto: "(I)V",
                handler: window_set_bar_color,
            },
            MethodSpec {
                name: "setNavigationBarColor",
                proto: "(I)V",
                handler: window_set_bar_color,
            },
            MethodSpec {
                name: "getStatusBarColor",
                proto: "()I",
                handler: window_get_bar_color,
            },
            MethodSpec {
                name: "getNavigationBarColor",
                proto: "()I",
                handler: window_get_bar_color,
            },
            // cite: frameworks-base Window.java#findViewById, getInsetsController, setContentView
            MethodSpec {
                name: "findViewById",
                proto: "(I)Landroid/view/View;",
                handler: window_find_view_by_id,
            },
            MethodSpec {
                name: "getInsetsController",
                proto: "()Landroid/view/WindowInsetsController;",
                handler: window_get_insets_controller,
            },
            MethodSpec {
                name: "setContentView",
                proto: "(Landroid/view/View;)V",
                handler: window_set_content_view,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/Window$Callback;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Window.java#onContentChanged, onCreatePanelView, onCreatePanelMenu, onPreparePanel
            MethodSpec {
                name: "onContentChanged",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onCreatePanelView",
                proto: "(I)Landroid/view/View;",
                handler: return_null,
            },
            MethodSpec {
                name: "onCreatePanelMenu",
                proto: "(ILandroid/view/Menu;)Z",
                handler: callback_on_create_panel_menu,
            },
            MethodSpec {
                name: "onPreparePanel",
                proto: "(ILandroid/view/View;Landroid/view/Menu;)Z",
                handler: callback_on_prepare_panel,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsetsController;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowInsetsController.java#setSystemBarsAppearance, getSystemBarsAppearance, show, hide, setSystemBarsBehavior, addOnControllableInsetsChangedListener, removeOnControllableInsetsChangedListener
            MethodSpec {
                name: "setSystemBarsAppearance",
                proto: "(II)V",
                handler: controller_set_system_bars_appearance,
            },
            MethodSpec {
                name: "getSystemBarsAppearance",
                proto: "()I",
                handler: controller_get_system_bars_appearance,
            },
            MethodSpec {
                name: "show",
                proto: "(I)V",
                handler: controller_show,
            },
            MethodSpec {
                name: "hide",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSystemBarsBehavior",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "addOnControllableInsetsChangedListener",
                proto:
                    "(Landroid/view/WindowInsetsController$OnControllableInsetsChangedListener;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "removeOnControllableInsetsChangedListener",
                proto:
                    "(Landroid/view/WindowInsetsController$OnControllableInsetsChangedListener;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowMetrics;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowMetrics.java#getBounds
            MethodSpec {
                name: "getBounds",
                proto: "()Landroid/graphics/Rect;",
                handler: window_metrics_get_bounds,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/Display;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Display.java#getSize, getRealSize, getWidth, getHeight, getRotation, getRefreshRate
            MethodSpec {
                name: "getSize",
                proto: "(Landroid/graphics/Point;)V",
                handler: display_get_size,
            },
            MethodSpec {
                name: "getRealSize",
                proto: "(Landroid/graphics/Point;)V",
                handler: display_get_size,
            },
            MethodSpec {
                name: "getWidth",
                proto: "()I",
                handler: display_get_width,
            },
            MethodSpec {
                name: "getHeight",
                proto: "()I",
                handler: display_get_height,
            },
            MethodSpec {
                name: "getRotation",
                proto: "()I",
                handler: return_zero,
            },
            MethodSpec {
                name: "getRefreshRate",
                proto: "()F",
                handler: display_get_refresh_rate,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn window_request_feature(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first() else {
        return Ok(None);
    };
    let Some(DexValue::Int(feature_id)) = args.get(1) else {
        return Ok(None);
    };
    let field = DexFieldId {
        class_descriptor: "Landroid/view/WindowManager$LayoutParams;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "features".to_owned(),
    };
    call.write_field(receiver, &field, DexValue::Int(1 << feature_id));
    Ok(Some(DexExecutionResult::Int(1)))
}

fn window_decor_view(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Lcom/android/internal/policy/DecorView;.decor"),
    ))))
}

fn window_get_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_window_callback(invocation)
        .map(DexExecutionResult::Value))
}

fn window_set_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_window_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn window_get_attributes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .window_layout_params(invocation)
        .map(DexExecutionResult::Value))
}

fn window_set_attributes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_window_layout_params(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn window_set_decor_fits_system_windows(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let field = DexFieldId {
        class_descriptor: "Landroid/view/Window;".to_owned(),
        type_descriptor: "Z".to_owned(),
        name: "decorFitsSystemWindows".to_owned(),
    };
    Ok(call
        .vm()
        .write_window_boolean(invocation, &field)
        .map(|()| DexExecutionResult::Void))
}

fn contrast_enforced_field(method_name: &str) -> DexFieldId {
    let name = if method_name.contains("NavigationBar") {
        "navigationBarContrastEnforced"
    } else {
        "statusBarContrastEnforced"
    };
    DexFieldId {
        class_descriptor: "Landroid/view/Window;".to_owned(),
        type_descriptor: "Z".to_owned(),
        name: name.to_owned(),
    }
}

fn window_set_contrast_enforced(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_window_boolean(
            invocation,
            &contrast_enforced_field(call.method().name.as_str()),
        )
        .map(|()| DexExecutionResult::Void))
}

fn window_is_contrast_enforced(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_window_boolean(
            invocation,
            &contrast_enforced_field(call.method().name.as_str()),
        )
        .map(DexExecutionResult::Int))
}

fn window_add_flags(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !matches!(args[1], DexValue::Int(_))
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn bar_color_field(method_name: &str) -> DexFieldId {
    let name = if method_name.contains("NavigationBar") {
        "navigationBarColor"
    } else {
        "statusBarColor"
    };
    DexFieldId {
        class_descriptor: "Landroid/view/Window;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: name.to_owned(),
    }
}

fn window_set_bar_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_window_color(invocation, &bar_color_field(call.method().name.as_str()))
        .map(|()| DexExecutionResult::Void))
}

fn window_get_bar_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_window_color(invocation, &bar_color_field(call.method().name.as_str()))
        .map(DexExecutionResult::Int))
}

fn window_find_view_by_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_find_view_by_id(invocation)
        .map(DexExecutionResult::Value))
}

fn window_get_insets_controller(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .window_insets_controller(invocation)
        .map(DexExecutionResult::Value))
}

fn window_set_content_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_set_content_view(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn callback_on_create_panel_menu(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[2])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

fn callback_on_prepare_panel(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4
        || !call.value_is_object_like(&args[0])
        || !(matches!(args[2], DexValue::Null) || call.value_is_object_like(&args[2]))
        || !call.value_is_object_like(&args[3])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

fn controller_set_system_bars_appearance(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_window_insets_controller_system_bars_appearance(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn controller_get_system_bars_appearance(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_window_insets_controller_system_bars_appearance(invocation)
        .map(DexExecutionResult::Int))
}

fn controller_show(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !matches!(args[1], DexValue::Int(_))
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn window_metrics_get_bounds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let field = DexFieldId {
        class_descriptor: "Landroid/view/WindowMetrics;".to_owned(),
        type_descriptor: "Landroid/graphics/Rect;".to_owned(),
        name: "bounds".to_owned(),
    };
    Ok(call
        .read_field(&args[0], &field)
        .map(DexExecutionResult::Value))
}

fn display_get_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .display_write_size(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn display_get_width(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(
        call.display_size().width_i32(),
    )))
}

fn display_get_height(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(
        call.display_size().height_i32(),
    )))
}

fn display_get_refresh_rate(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Float(60.0))))
}
