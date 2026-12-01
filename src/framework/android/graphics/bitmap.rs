use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base Bitmap.java#Bitmap, Config, createBitmap, prepareToDraw, getWidth, getHeight, getConfig
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Bitmap;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "createBitmap",
                proto: "(Landroid/util/DisplayMetrics;IILandroid/graphics/Bitmap$Config;ZLandroid/graphics/ColorSpace;)Landroid/graphics/Bitmap;",
                handler: create_bitmap,
            },
            MethodSpec {
                name: "prepareToDraw",
                proto: "()V",
                handler: prepare_to_draw,
            },
            MethodSpec {
                name: "getWidth",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getHeight",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getConfig",
                proto: "()Landroid/graphics/Bitmap$Config;",
                handler: get_config,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Bitmap$Config;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[
            "ALPHA_8",
            "RGB_565",
            "ARGB_4444",
            "ARGB_8888",
            "RGBA_F16",
            "HARDWARE",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn create_bitmap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let [display_metrics, DexValue::Int(width), DexValue::Int(height), config, DexValue::Int(mutable), color_space] =
        args
    else {
        return Ok(None);
    };
    if *width <= 0 || *height <= 0 {
        return Ok(None);
    }
    let display_metrics_ok = matches!(display_metrics, DexValue::Null | DexValue::Int(0))
        || call.value_is_object_like(display_metrics);
    if !display_metrics_ok
        || !call.value_is_object_like(config)
        || !call.value_is_object_like(color_space)
    {
        return Ok(None);
    }

    let width = *width;
    let height = *height;
    let display_metrics = display_metrics.clone();
    let config = config.clone();
    let mutable = i32::from(*mutable != 0);
    let color_space = color_space.clone();
    let bitmap = call.alloc_object("Landroid/graphics/Bitmap;");
    for (field, value) in [
        (bitmap_int_field("width"), DexValue::Int(width)),
        (bitmap_int_field("height"), DexValue::Int(height)),
        (
            bitmap_object_field("displayMetrics", "Landroid/util/DisplayMetrics;"),
            display_metrics,
        ),
        (
            bitmap_object_field("config", "Landroid/graphics/Bitmap$Config;"),
            config,
        ),
        (bitmap_bool_field("mutable"), DexValue::Int(mutable)),
        (
            bitmap_object_field("colorSpace", "Landroid/graphics/ColorSpace;"),
            color_space,
        ),
    ] {
        if !call.write_field(&bitmap, &field, value) {
            return Ok(None);
        }
    }

    Ok(Some(DexExecutionResult::Value(bitmap)))
}

fn prepare_to_draw(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn get_dimension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let field_name = match call.method().name.as_str() {
        "getWidth" => "width",
        "getHeight" => "height",
        _ => return Ok(None),
    };
    let value = call
        .read_field(&args[0], &bitmap_int_field(field_name))
        .unwrap_or(DexValue::Int(0));
    let DexValue::Int(value) = value else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(value.max(0))))
}

fn get_config(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let config = call
        .read_field(
            &args[0],
            &bitmap_object_field("config", "Landroid/graphics/Bitmap$Config;"),
        )
        .unwrap_or_else(|| {
            DexValue::Reference(Rc::from("Landroid/graphics/Bitmap$Config;.ARGB_8888"))
        });
    Ok(Some(DexExecutionResult::Value(config)))
}

fn bitmap_int_field(name: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/Bitmap;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: name.to_owned(),
    }
}

fn bitmap_bool_field(name: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/Bitmap;".to_owned(),
        type_descriptor: "Z".to_owned(),
        name: name.to_owned(),
    }
}

fn bitmap_object_field(name: &str, type_descriptor: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/Bitmap;".to_owned(),
        type_descriptor: type_descriptor.to_owned(),
        name: name.to_owned(),
    }
}
