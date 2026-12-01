use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, FrameworkNewInstanceKind, MethodSpec,
    StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC,
};

// cite: frameworks-base WindowInsets.java#WindowInsets, CONSUMED, Builder, Type
// cite: frameworks-base WindowInsetsAnimation.java#WindowInsetsAnimation, Callback
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsets;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            // cite: frameworks-base WindowInsets.java#CONSUMED
            StaticFieldSpec {
                name: "CONSUMED",
                type_descriptor: "Landroid/view/WindowInsets;",
                value: StaticFieldValue::Dynamic(window_insets_consumed),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowInsets.java#isVisible
            MethodSpec {
                name: "isVisible",
                proto: "(I)Z",
                handler: is_visible,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsets$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowInsets.java#Builder
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/WindowInsets;)V",
                handler: noop_void,
            },
            // cite: frameworks-base WindowInsets.java#build
            MethodSpec {
                name: "build",
                proto: "()Landroid/view/WindowInsets;",
                handler: builder_build,
            },
            // cite: frameworks-base WindowInsets.java#setSystemWindowInsets
            MethodSpec {
                name: "setSystemWindowInsets",
                proto: "(Landroid/graphics/Insets;)Landroid/view/WindowInsets$Builder;",
                handler: builder_set_system_window_insets,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsets$Type;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowInsets.java#statusBars, navigationBars, captionBar, ime, systemGestures, mandatorySystemGestures, tappableElement, displayCutout, systemOverlays, systemBars
            MethodSpec {
                name: "statusBars",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "navigationBars",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "captionBar",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "ime",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "systemGestures",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "mandatorySystemGestures",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "tappableElement",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "displayCutout",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "systemOverlays",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "systemBars",
                proto: "()I",
                handler: type_mask,
            },
            MethodSpec {
                name: "all",
                proto: "()I",
                handler: type_mask,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsetsAnimation;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/WindowInsetsAnimation$Callback;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base WindowInsetsAnimation.java#Callback
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: callback_init,
            },
            // cite: frameworks-base WindowInsetsAnimation.java#getDispatchMode
            MethodSpec {
                name: "getDispatchMode",
                proto: "()I",
                handler: callback_get_dispatch_mode,
            },
        ],
    },
];

fn window_insets_consumed(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/view/WindowInsets;.CONSUMED",
    )))
}

fn dispatch_mode_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/WindowInsetsAnimation$Callback;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "mDispatchMode".to_owned(),
    }
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn is_visible(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(type_mask) = args[1] else {
        return Ok(None);
    };
    const IME: i32 = 8;
    Ok(Some(DexExecutionResult::Int(i32::from(type_mask != IME))))
}

fn builder_build(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let key = call.value_identity_key(&args[0]);
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/view/WindowInsets;:builder:{key}")),
    ))))
}

fn builder_set_system_window_insets(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !matches!(args[0], DexValue::Object(_) | DexValue::Reference(_))
        || !matches!(args[1], DexValue::Object(_) | DexValue::Reference(_))
    {
        return Ok(None);
    }
    let field = DexFieldId {
        class_descriptor: "Landroid/view/WindowInsets$Builder;".to_owned(),
        type_descriptor: "Landroid/graphics/Insets;".to_owned(),
        name: "systemWindowInsets".to_owned(),
    };
    call.write_field(&args[0], &field, args[1].clone());
    Ok(Some(DexExecutionResult::Value(args[0].clone())))
}

fn type_mask(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let mask = match call.method().name.as_str() {
        "statusBars" => 1,
        "navigationBars" => 2,
        "captionBar" => 4,
        "ime" => 8,
        "systemGestures" => 16,
        "mandatorySystemGestures" => 32,
        "tappableElement" => 64,
        "displayCutout" => 128,
        "systemOverlays" => 512,
        "systemBars" => 1 | 2 | 4,
        "all" => -1,
        _ => return Ok(None),
    };
    Ok(Some(DexExecutionResult::Int(mask)))
}

fn callback_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field(invocation, &dispatch_mode_field())
        .map(|()| DexExecutionResult::Void))
}

fn callback_get_dispatch_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_int_field(invocation, &dispatch_mode_field(), 0)
        .map(DexExecutionResult::Int))
}
