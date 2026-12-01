use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base Drawable.java#Drawable, Callback
// cite: frameworks-base BitmapDrawable.java#BitmapDrawable
// cite: frameworks-base ColorDrawable.java#ColorDrawable
// cite: frameworks-base LayerDrawable.java#LayerDrawable
// cite: frameworks-base RippleDrawable.java#RippleDrawable
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/drawable/Drawable$Callback;",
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
        descriptor: "Landroid/graphics/drawable/Drawable;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Drawable.java#setBounds
            MethodSpec {
                name: "setBounds",
                proto: "(Landroid/graphics/Rect;)V",
                handler: drawable_set_bounds,
            },
            // cite: frameworks-base Drawable.java#setHotspot
            MethodSpec {
                name: "setHotspot",
                proto: "(FF)V",
                handler: drawable_set_hotspot,
            },
            // cite: frameworks-base Drawable.java#setState
            MethodSpec {
                name: "setState",
                proto: "([I)Z",
                handler: drawable_set_state,
            },
            // cite: frameworks-base Drawable.java#setVisible
            MethodSpec {
                name: "setVisible",
                proto: "(ZZ)Z",
                handler: drawable_set_visible,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/drawable/BitmapDrawable;",
        superclass: Some("Landroid/graphics/drawable/Drawable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base BitmapDrawable.java#getBitmap
            MethodSpec {
                name: "getBitmap",
                proto: "()Landroid/graphics/Bitmap;",
                handler: bitmap_drawable_get_bitmap,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/drawable/ColorDrawable;",
        superclass: Some("Landroid/graphics/drawable/Drawable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ColorDrawable.java#ColorDrawable
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: color_drawable_init,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/drawable/LayerDrawable;",
        superclass: Some("Landroid/graphics/drawable/Drawable;"),
        interfaces: &["Landroid/graphics/drawable/Drawable$Callback;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/drawable/RippleDrawable;",
        superclass: Some("Landroid/graphics/drawable/LayerDrawable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base RippleDrawable.java#RippleDrawable
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/res/ColorStateList;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V",
                handler: ripple_drawable_init,
            },
            // cite: frameworks-base RippleDrawable.java#getRadius
            MethodSpec {
                name: "getRadius",
                proto: "()I",
                handler: ripple_drawable_get_radius,
            },
            // cite: frameworks-base RippleDrawable.java#setRadius
            MethodSpec {
                name: "setRadius",
                proto: "(I)V",
                handler: ripple_drawable_set_radius,
            },
            // cite: frameworks-base RippleDrawable.java#setColor
            MethodSpec {
                name: "setColor",
                proto: "(Landroid/content/res/ColorStateList;)V",
                handler: ripple_drawable_set_color,
            },
        ],
    },
];

fn color_drawable_color_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/drawable/ColorDrawable;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "color".to_owned(),
    }
}

fn ripple_drawable_color_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/drawable/RippleDrawable;".to_owned(),
        type_descriptor: "Landroid/content/res/ColorStateList;".to_owned(),
        name: "color".to_owned(),
    }
}

fn ripple_drawable_content_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/drawable/RippleDrawable;".to_owned(),
        type_descriptor: "Landroid/graphics/drawable/Drawable;".to_owned(),
        name: "content".to_owned(),
    }
}

fn ripple_drawable_mask_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/drawable/RippleDrawable;".to_owned(),
        type_descriptor: "Landroid/graphics/drawable/Drawable;".to_owned(),
        name: "mask".to_owned(),
    }
}

fn ripple_drawable_radius_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/drawable/RippleDrawable;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "radius".to_owned(),
    }
}

fn is_nullable_object_like(call: &FrameworkCall<'_>, value: &DexValue) -> bool {
    matches!(value, DexValue::Null) || call.value_is_object_like(value)
}

fn drawable_set_bounds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .drawable_set_bounds_from_rect(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn drawable_set_hotspot(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .drawable_set_hotspot(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn drawable_set_state(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .drawable_set_state(invocation)
        .map(DexExecutionResult::Int))
}

fn drawable_set_visible(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .drawable_set_visible(invocation)
        .map(DexExecutionResult::Int))
}

fn bitmap_drawable_get_bitmap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .bitmap_drawable_get_bitmap(invocation)
        .map(DexExecutionResult::Value))
}

fn color_drawable_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(color) = args[1] else {
        return Ok(None);
    };
    if !call.write_field(
        &args[0],
        &color_drawable_color_field(),
        DexValue::Int(color),
    ) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn ripple_drawable_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4
        || !call.value_is_object_like(&args[0])
        || !is_nullable_object_like(call, &args[1])
        || !is_nullable_object_like(call, &args[2])
        || !is_nullable_object_like(call, &args[3])
    {
        return Ok(None);
    }
    if !call.write_field(&args[0], &ripple_drawable_color_field(), args[1].clone())
        || !call.write_field(&args[0], &ripple_drawable_content_field(), args[2].clone())
        || !call.write_field(&args[0], &ripple_drawable_mask_field(), args[3].clone())
        || !call.write_field(&args[0], &ripple_drawable_radius_field(), DexValue::Int(-1))
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn ripple_drawable_get_radius(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let value = match call.read_field(&args[0], &ripple_drawable_radius_field()) {
        Some(DexValue::Int(radius)) => radius,
        Some(_) => return Ok(None),
        None => -1,
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

fn ripple_drawable_set_radius(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(radius) = args[1] else {
        return Ok(None);
    };
    if !call.write_field(
        &args[0],
        &ripple_drawable_radius_field(),
        DexValue::Int(radius),
    ) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn ripple_drawable_set_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !is_nullable_object_like(call, &args[1])
    {
        return Ok(None);
    }
    if !call.write_field(&args[0], &ripple_drawable_color_field(), args[1].clone()) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}
