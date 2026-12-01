use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base RenderNode.java#RenderNode
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/graphics/RenderNode;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base RenderNode.java#RenderNode
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/lang/String;)V",
            handler: init,
        },
        // cite: frameworks-base RenderNode.java#setClipToBounds
        MethodSpec {
            name: "setClipToBounds",
            proto: "(Z)Z",
            handler: set_clip_to_bounds,
        },
        // cite: frameworks-base RenderNode.java#beginRecording
        MethodSpec {
            name: "beginRecording",
            proto: "()Landroid/graphics/RecordingCanvas;",
            handler: begin_recording,
        },
        // cite: frameworks-base RenderNode.java#beginRecording
        MethodSpec {
            name: "beginRecording",
            proto: "(II)Landroid/graphics/RecordingCanvas;",
            handler: begin_recording,
        },
        // cite: frameworks-base RenderNode.java#endRecording
        MethodSpec {
            name: "endRecording",
            proto: "()V",
            handler: end_recording,
        },
        // cite: frameworks-base RenderNode.java#discardDisplayList
        MethodSpec {
            name: "discardDisplayList",
            proto: "()V",
            handler: discard_display_list,
        },
        // cite: frameworks-base RenderNode.java#hasDisplayList
        MethodSpec {
            name: "hasDisplayList",
            proto: "()Z",
            handler: has_display_list,
        },
        // cite: frameworks-base RenderNode.java#getLeft, getTop, getRight, getBottom, getWidth, getHeight
        MethodSpec {
            name: "getLeft",
            proto: "()I",
            handler: get_position_dimension,
        },
        MethodSpec {
            name: "getTop",
            proto: "()I",
            handler: get_position_dimension,
        },
        MethodSpec {
            name: "getRight",
            proto: "()I",
            handler: get_position_dimension,
        },
        MethodSpec {
            name: "getBottom",
            proto: "()I",
            handler: get_position_dimension,
        },
        MethodSpec {
            name: "getWidth",
            proto: "()I",
            handler: get_position_dimension,
        },
        MethodSpec {
            name: "getHeight",
            proto: "()I",
            handler: get_position_dimension,
        },
        // cite: frameworks-base RenderNode.java#getUniqueId
        MethodSpec {
            name: "getUniqueId",
            proto: "()J",
            handler: get_unique_id,
        },
        // cite: frameworks-base RenderNode.java#offsetLeftAndRight
        MethodSpec {
            name: "offsetLeftAndRight",
            proto: "(I)Z",
            handler: offset_left_and_right,
        },
        // cite: frameworks-base RenderNode.java#offsetTopAndBottom
        MethodSpec {
            name: "offsetTopAndBottom",
            proto: "(I)Z",
            handler: offset_top_and_bottom,
        },
        // cite: frameworks-base RenderNode.java#getMatrix
        MethodSpec {
            name: "getMatrix",
            proto: "(Landroid/graphics/Matrix;)V",
            handler: get_matrix,
        },
        // cite: frameworks-base RenderNode.java#getInverseMatrix
        MethodSpec {
            name: "getInverseMatrix",
            proto: "(Landroid/graphics/Matrix;)V",
            handler: get_matrix,
        },
        // cite: frameworks-base RenderNode.java#getAlpha, getScaleX, getScaleY, getElevation, getPivotX, getPivotY, getTranslationX, getTranslationY, getRotationZ, getRotationX, getRotationY, getCameraDistance
        MethodSpec {
            name: "getAlpha",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getScaleX",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getScaleY",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getElevation",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getPivotX",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getPivotY",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getTranslationX",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getTranslationY",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getRotationZ",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getRotationX",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getRotationY",
            proto: "()F",
            handler: get_float_property,
        },
        MethodSpec {
            name: "getCameraDistance",
            proto: "()F",
            handler: get_float_property,
        },
        // cite: frameworks-base RenderNode.java#getAmbientShadowColor, getSpotShadowColor
        MethodSpec {
            name: "getAmbientShadowColor",
            proto: "()I",
            handler: get_int_property,
        },
        MethodSpec {
            name: "getSpotShadowColor",
            proto: "()I",
            handler: get_int_property,
        },
        // cite: frameworks-base RenderNode.java#getClipToBounds, getClipToOutline, getUseCompositingLayer, hasOverlappingRendering
        MethodSpec {
            name: "getClipToBounds",
            proto: "()Z",
            handler: get_bool_property,
        },
        MethodSpec {
            name: "getClipToOutline",
            proto: "()Z",
            handler: get_bool_property,
        },
        MethodSpec {
            name: "getUseCompositingLayer",
            proto: "()Z",
            handler: get_bool_property,
        },
        MethodSpec {
            name: "hasOverlappingRendering",
            proto: "()Z",
            handler: get_bool_property,
        },
        // cite: frameworks-base RenderNode.java#setUseCompositingLayer
        MethodSpec {
            name: "setUseCompositingLayer",
            proto: "(ZLandroid/graphics/Paint;)Z",
            handler: set_use_compositing_layer,
        },
        // cite: frameworks-base RenderNode.java#setTranslationX, setTranslationY, setRotationZ, setRotationX, setRotationY, setCameraDistance
        MethodSpec {
            name: "setTranslationX",
            proto: "(F)Z",
            handler: set_float_property,
        },
        MethodSpec {
            name: "setTranslationY",
            proto: "(F)Z",
            handler: set_float_property,
        },
        MethodSpec {
            name: "setRotationZ",
            proto: "(F)Z",
            handler: set_float_property,
        },
        MethodSpec {
            name: "setRotationX",
            proto: "(F)Z",
            handler: set_float_property,
        },
        MethodSpec {
            name: "setRotationY",
            proto: "(F)Z",
            handler: set_float_property,
        },
        MethodSpec {
            name: "setCameraDistance",
            proto: "(F)Z",
            handler: set_float_property,
        },
        // cite: frameworks-base RenderNode.java#setAmbientShadowColor, setSpotShadowColor
        MethodSpec {
            name: "setAmbientShadowColor",
            proto: "(I)Z",
            handler: set_int_property,
        },
        MethodSpec {
            name: "setSpotShadowColor",
            proto: "(I)Z",
            handler: set_int_property,
        },
        // cite: frameworks-base RenderNode.java#setClipToOutline
        MethodSpec {
            name: "setClipToOutline",
            proto: "(Z)Z",
            handler: set_clip_to_outline,
        },
        // cite: frameworks-base RenderNode.java#setElevation
        MethodSpec {
            name: "setElevation",
            proto: "(F)Z",
            handler: set_elevation,
        },
        // cite: frameworks-base RenderNode.java#setAlpha
        MethodSpec {
            name: "setAlpha",
            proto: "(F)Z",
            handler: set_alpha,
        },
        // cite: frameworks-base RenderNode.java#setScaleX
        MethodSpec {
            name: "setScaleX",
            proto: "(F)Z",
            handler: set_scale_x,
        },
        // cite: frameworks-base RenderNode.java#setScaleY
        MethodSpec {
            name: "setScaleY",
            proto: "(F)Z",
            handler: set_scale_y,
        },
        // cite: frameworks-base RenderNode.java#setPosition
        MethodSpec {
            name: "setPosition",
            proto: "(IIII)Z",
            handler: set_position,
        },
        // cite: frameworks-base RenderNode.java#setPivotX
        MethodSpec {
            name: "setPivotX",
            proto: "(F)Z",
            handler: set_pivot_x,
        },
        // cite: frameworks-base RenderNode.java#setPivotY
        MethodSpec {
            name: "setPivotY",
            proto: "(F)Z",
            handler: set_pivot_y,
        },
        // cite: frameworks-base RenderNode.java#setHasOverlappingRendering
        MethodSpec {
            name: "setHasOverlappingRendering",
            proto: "(Z)Z",
            handler: set_has_overlapping_rendering,
        },
        // cite: frameworks-base RenderNode.java#setOutline
        MethodSpec {
            name: "setOutline",
            proto: "(Landroid/graphics/Outline;)Z",
            handler: set_outline,
        },
    ],
}];

fn property_name_from_getter(name: &str) -> Option<&'static str> {
    let property = match name {
        "getAlpha" => "alpha",
        "getScaleX" => "scaleX",
        "getScaleY" => "scaleY",
        "getElevation" => "elevation",
        "getPivotX" => "pivotX",
        "getPivotY" => "pivotY",
        "getTranslationX" => "translationX",
        "getTranslationY" => "translationY",
        "getRotationZ" => "rotationZ",
        "getRotationX" => "rotationX",
        "getRotationY" => "rotationY",
        "getCameraDistance" => "cameraDistance",
        "getAmbientShadowColor" => "ambientShadowColor",
        "getSpotShadowColor" => "spotShadowColor",
        "getClipToBounds" => "clipToBounds",
        "getClipToOutline" => "clipToOutline",
        "getUseCompositingLayer" => "useCompositingLayer",
        "hasOverlappingRendering" => "hasOverlappingRendering",
        _ => return None,
    };
    Some(property)
}

fn property_name_from_setter(name: &str) -> Option<&'static str> {
    let property = match name {
        "setTranslationX" => "translationX",
        "setTranslationY" => "translationY",
        "setRotationZ" => "rotationZ",
        "setRotationX" => "rotationX",
        "setRotationY" => "rotationY",
        "setCameraDistance" => "cameraDistance",
        "setAmbientShadowColor" => "ambientShadowColor",
        "setSpotShadowColor" => "spotShadowColor",
        _ => return None,
    };
    Some(property)
}

fn init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_init(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_clip_to_bounds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_clip_to_bounds(invocation)
        .map(DexExecutionResult::Int))
}

fn begin_recording(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_begin_recording(invocation)
        .map(DexExecutionResult::Value))
}

fn end_recording(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_end_recording(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn discard_display_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_discard_display_list(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn has_display_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_has_display_list(invocation)
        .map(DexExecutionResult::Int))
}

fn get_position_dimension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_get_position_dimension(invocation, call.method().name.as_str())
        .map(DexExecutionResult::Int))
}

fn get_unique_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_get_unique_id(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn offset_left_and_right(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_offset_position(invocation, true)
        .map(DexExecutionResult::Int))
}

fn offset_top_and_bottom(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_offset_position(invocation, false)
        .map(DexExecutionResult::Int))
}

fn get_matrix(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_get_matrix(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_float_property(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(property) = property_name_from_getter(call.method().name.as_str()) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_get_float_property(invocation, property)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_int_property(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(property) = property_name_from_getter(call.method().name.as_str()) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_get_int_property(invocation, property)
        .map(DexExecutionResult::Int))
}

fn get_bool_property(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(property) = property_name_from_getter(call.method().name.as_str()) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_get_bool_property(invocation, property)
        .map(DexExecutionResult::Int))
}

fn set_use_compositing_layer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_compositing_layer(invocation)
        .map(DexExecutionResult::Int))
}

fn set_float_property(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(property) = property_name_from_setter(call.method().name.as_str()) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_float_property(invocation, property)
        .map(DexExecutionResult::Int))
}

fn set_int_property(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(property) = property_name_from_setter(call.method().name.as_str()) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_int_property(invocation, property)
        .map(DexExecutionResult::Int))
}

fn set_clip_to_outline(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_clip_to_outline(invocation)
        .map(DexExecutionResult::Int))
}

fn set_elevation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_elevation(invocation)
        .map(DexExecutionResult::Int))
}

fn set_alpha(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_alpha(invocation)
        .map(DexExecutionResult::Int))
}

fn set_scale_x(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_scale_x(invocation)
        .map(DexExecutionResult::Int))
}

fn set_scale_y(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_scale_y(invocation)
        .map(DexExecutionResult::Int))
}

fn set_position(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_position(invocation)
        .map(DexExecutionResult::Int))
}

fn set_pivot_x(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_pivot_x(invocation)
        .map(DexExecutionResult::Int))
}

fn set_pivot_y(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_pivot_y(invocation)
        .map(DexExecutionResult::Int))
}

fn set_has_overlapping_rendering(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_has_overlapping_rendering(invocation)
        .map(DexExecutionResult::Int))
}

fn set_outline(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .render_node_set_outline(invocation)
        .map(DexExecutionResult::Int))
}
