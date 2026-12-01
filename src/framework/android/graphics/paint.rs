use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ENUM, ACC_FINAL,
    ACC_PUBLIC,
};

// cite: frameworks-base Paint.java#Paint, Style, Cap, Join, FontMetrics, FontMetricsInt
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Paint.java#Paint
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init_default,
            },
            // cite: frameworks-base Paint.java#Paint
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: init_with_flags,
            },
            // cite: frameworks-base Paint.java#getTextBounds
            MethodSpec {
                name: "getTextBounds",
                proto: "(Ljava/lang/String;IILandroid/graphics/Rect;)V",
                handler: get_text_bounds,
            },
            // cite: frameworks-base Paint.java#getTextBounds
            MethodSpec {
                name: "getTextBounds",
                proto: "(Ljava/lang/CharSequence;IILandroid/graphics/Rect;)V",
                handler: get_text_bounds,
            },
            // cite: frameworks-base Paint.java#getFlags
            MethodSpec {
                name: "getFlags",
                proto: "()I",
                handler: get_flags,
            },
            // cite: frameworks-base Paint.java#getColor
            MethodSpec {
                name: "getColor",
                proto: "()I",
                handler: get_color,
            },
            // cite: frameworks-base Paint.java#getColorLong
            MethodSpec {
                name: "getColorLong",
                proto: "()J",
                handler: get_color_long,
            },
            // cite: frameworks-base Paint.java#getAlpha
            MethodSpec {
                name: "getAlpha",
                proto: "()I",
                handler: get_alpha,
            },
            // cite: frameworks-base Paint.java#isFilterBitmap
            MethodSpec {
                name: "isFilterBitmap",
                proto: "()Z",
                handler: is_filter_bitmap,
            },
            // cite: frameworks-base Paint.java#getTextSize
            MethodSpec {
                name: "getTextSize",
                proto: "()F",
                handler: get_text_size,
            },
            // cite: frameworks-base Paint.java#getTextScaleX
            MethodSpec {
                name: "getTextScaleX",
                proto: "()F",
                handler: get_text_scale_x,
            },
            // cite: frameworks-base Paint.java#getLetterSpacing
            MethodSpec {
                name: "getLetterSpacing",
                proto: "()F",
                handler: get_letter_spacing,
            },
            // cite: frameworks-base Paint.java#getTextLocale
            MethodSpec {
                name: "getTextLocale",
                proto: "()Ljava/util/Locale;",
                handler: get_text_locale,
            },
            // cite: frameworks-base Paint.java#getStrokeWidth
            MethodSpec {
                name: "getStrokeWidth",
                proto: "()F",
                handler: get_stroke_width,
            },
            // cite: frameworks-base Paint.java#getStrokeMiter
            MethodSpec {
                name: "getStrokeMiter",
                proto: "()F",
                handler: get_stroke_miter,
            },
            // cite: frameworks-base Paint.java#getStrokeCap
            MethodSpec {
                name: "getStrokeCap",
                proto: "()Landroid/graphics/Paint$Cap;",
                handler: get_stroke_cap,
            },
            // cite: frameworks-base Paint.java#getStrokeJoin
            MethodSpec {
                name: "getStrokeJoin",
                proto: "()Landroid/graphics/Paint$Join;",
                handler: get_stroke_join,
            },
            // cite: frameworks-base Paint.java#setFlags
            MethodSpec {
                name: "setFlags",
                proto: "(I)V",
                handler: set_flags,
            },
            // cite: frameworks-base Paint.java#setHinting
            MethodSpec {
                name: "setHinting",
                proto: "(I)V",
                handler: set_hinting,
            },
            // cite: frameworks-base Paint.java#setColor
            MethodSpec {
                name: "setColor",
                proto: "(I)V",
                handler: set_color,
            },
            // cite: frameworks-base Paint.java#setColor
            MethodSpec {
                name: "setColor",
                proto: "(J)V",
                handler: set_color_long,
            },
            // cite: frameworks-base Paint.java#setAlpha
            MethodSpec {
                name: "setAlpha",
                proto: "(I)V",
                handler: set_alpha,
            },
            // cite: frameworks-base Paint.java#setTextSize
            MethodSpec {
                name: "setTextSize",
                proto: "(F)V",
                handler: set_text_size,
            },
            // cite: frameworks-base Paint.java#setTextScaleX
            MethodSpec {
                name: "setTextScaleX",
                proto: "(F)V",
                handler: set_text_scale_x,
            },
            // cite: frameworks-base Paint.java#setLetterSpacing
            MethodSpec {
                name: "setLetterSpacing",
                proto: "(F)V",
                handler: set_letter_spacing,
            },
            // cite: frameworks-base Paint.java#setStrokeWidth
            MethodSpec {
                name: "setStrokeWidth",
                proto: "(F)V",
                handler: set_stroke_width,
            },
            // cite: frameworks-base Paint.java#setStrokeMiter
            MethodSpec {
                name: "setStrokeMiter",
                proto: "(F)V",
                handler: set_stroke_miter,
            },
            // cite: frameworks-base Paint.java#setStrokeCap
            MethodSpec {
                name: "setStrokeCap",
                proto: "(Landroid/graphics/Paint$Cap;)V",
                handler: set_stroke_cap,
            },
            // cite: frameworks-base Paint.java#setStrokeJoin
            MethodSpec {
                name: "setStrokeJoin",
                proto: "(Landroid/graphics/Paint$Join;)V",
                handler: set_stroke_join,
            },
            // cite: frameworks-base Paint.java#setShader
            MethodSpec {
                name: "setShader",
                proto: "(Landroid/graphics/Shader;)Landroid/graphics/Shader;",
                handler: set_shader,
            },
            // cite: frameworks-base Paint.java#setStyle
            MethodSpec {
                name: "setStyle",
                proto: "(Landroid/graphics/Paint$Style;)V",
                handler: set_style,
            },
            // cite: frameworks-base Paint.java#setBlendMode
            MethodSpec {
                name: "setBlendMode",
                proto: "(Landroid/graphics/BlendMode;)V",
                handler: set_blend_mode,
            },
            // cite: frameworks-base Paint.java#setColorFilter
            MethodSpec {
                name: "setColorFilter",
                proto: "(Landroid/graphics/ColorFilter;)Landroid/graphics/ColorFilter;",
                handler: set_color_filter,
            },
            // cite: frameworks-base Paint.java#setTypeface
            MethodSpec {
                name: "setTypeface",
                proto: "(Landroid/graphics/Typeface;)Landroid/graphics/Typeface;",
                handler: set_typeface,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$Style;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &["FILL", "STROKE", "FILL_AND_STROKE"],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Paint.java#Style
            MethodSpec {
                name: "values",
                proto: "()[Landroid/graphics/Paint$Style;",
                handler: style_values,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$Cap;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &["BUTT", "ROUND", "SQUARE"],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Paint.java#Cap
            MethodSpec {
                name: "values",
                proto: "()[Landroid/graphics/Paint$Cap;",
                handler: cap_values,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$Join;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &["MITER", "ROUND", "BEVEL"],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Paint.java#Join
            MethodSpec {
                name: "values",
                proto: "()[Landroid/graphics/Paint$Join;",
                handler: join_values,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$FontMetrics;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$FontMetricsInt;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn style_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().paint_style_values(),
    )))
}

fn cap_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().paint_cap_values(),
    )))
}

fn join_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().paint_join_values(),
    )))
}

fn init_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_init_default(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn init_with_flags(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_init_with_flags(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_text_bounds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_text_bounds(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_flags(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_flags(invocation)
        .map(DexExecutionResult::Int))
}

fn get_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_color(invocation)
        .map(DexExecutionResult::Int))
}

fn get_color_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_color_long(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn get_alpha(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_alpha(invocation)
        .map(DexExecutionResult::Int))
}

fn is_filter_bitmap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_is_filter_bitmap(invocation)
        .map(DexExecutionResult::Int))
}

fn get_text_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_text_size(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_text_scale_x(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_text_scale_x(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_letter_spacing(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_letter_spacing(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_text_locale(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_text_locale(invocation)
        .map(DexExecutionResult::Value))
}

fn get_stroke_width(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_stroke_width(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_stroke_miter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_stroke_miter(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_stroke_cap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_stroke_cap(invocation)
        .map(DexExecutionResult::Value))
}

fn get_stroke_join(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_stroke_join(invocation)
        .map(DexExecutionResult::Value))
}

fn set_flags(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_flags(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_hinting(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_hinting(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_color(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_color_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_color_long(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_alpha(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_alpha(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_text_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_text_size(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_text_scale_x(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_text_scale_x(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_letter_spacing(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_letter_spacing(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_stroke_width(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_stroke_width(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_stroke_miter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_stroke_miter(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_stroke_cap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_stroke_cap(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_stroke_join(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_stroke_join(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_shader(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_shader(invocation)
        .map(DexExecutionResult::Value))
}

fn set_style(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_style(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_blend_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_blend_mode(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_color_filter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_color_filter(invocation)
        .map(DexExecutionResult::Value))
}

fn set_typeface(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_typeface(invocation)
        .map(DexExecutionResult::Value))
}
