use crate::dex_interpreter::{DexExecutionResult, DexInvocation, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base TextView.java#TextView, OnEditorActionListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/TextView;",
        superclass: Some("Landroid/view/View;"),
        interfaces: &["Landroid/view/ViewTreeObserver$OnPreDrawListener;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base TextView.java#TextView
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
            // cite: frameworks-base TextView.java#setText
            MethodSpec {
                name: "setText",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: set_text_char_sequence,
            },
            // cite: frameworks-base TextView.java#setText
            MethodSpec {
                name: "setText",
                proto: "(I)V",
                handler: set_text_res_id,
            },
            // cite: frameworks-base TextView.java#setMovementMethod
            MethodSpec {
                name: "setMovementMethod",
                proto: "(Landroid/text/method/MovementMethod;)V",
                handler: noop_void,
            },
            // cite: frameworks-base TextView.java#getText
            MethodSpec {
                name: "getText",
                proto: "()Ljava/lang/CharSequence;",
                handler: get_text,
            },
            // cite: frameworks-base TextView.java#getPaint
            MethodSpec {
                name: "getPaint",
                proto: "()Landroid/text/TextPaint;",
                handler: get_paint,
            },
            // cite: frameworks-base TextView.java#length
            MethodSpec {
                name: "length",
                proto: "()I",
                handler: length,
            },
            // cite: frameworks-base TextView.java#getSelectionStart
            MethodSpec {
                name: "getSelectionStart",
                proto: "()I",
                handler: get_selection_start,
            },
            // cite: frameworks-base TextView.java#getSelectionEnd
            MethodSpec {
                name: "getSelectionEnd",
                proto: "()I",
                handler: get_selection_end,
            },
            // cite: frameworks-base TextView.java#setCursorVisible
            MethodSpec {
                name: "setCursorVisible",
                proto: "(Z)V",
                handler: set_cursor_visible,
            },
            // cite: frameworks-base TextView.java#isCursorVisible
            MethodSpec {
                name: "isCursorVisible",
                proto: "()Z",
                handler: is_cursor_visible,
            },
            // cite: frameworks-base TextView.java#setTypeface
            MethodSpec {
                name: "setTypeface",
                proto: "(Landroid/graphics/Typeface;)V",
                handler: noop_void,
            },
            // cite: frameworks-base TextView.java#setEnabled
            MethodSpec {
                name: "setEnabled",
                proto: "(Z)V",
                handler: noop_void,
            },
            // cite: frameworks-base TextView.java#setMinWidth
            MethodSpec {
                name: "setMinWidth",
                proto: "(I)V",
                handler: noop_void,
            },
            // cite: frameworks-base TextView.java#setWidth
            MethodSpec {
                name: "setWidth",
                proto: "(I)V",
                handler: set_width,
            },
            // cite: frameworks-base TextView.java#setTextSize
            MethodSpec {
                name: "setTextSize",
                proto: "(IF)V",
                handler: set_text_size_unit,
            },
            // cite: frameworks-base TextView.java#setTextSize
            MethodSpec {
                name: "setTextSize",
                proto: "(F)V",
                handler: set_text_size_sp,
            },
            // cite: frameworks-base TextView.java#setTextColor
            MethodSpec {
                name: "setTextColor",
                proto: "(I)V",
                handler: set_text_color,
            },
            // cite: frameworks-base TextView.java#setTextAppearance
            MethodSpec {
                name: "setTextAppearance",
                proto: "(I)V",
                handler: set_text_appearance,
            },
            // cite: frameworks-base TextView.java#setTextAppearance
            MethodSpec {
                name: "setTextAppearance",
                proto: "(Landroid/content/Context;I)V",
                handler: set_text_appearance,
            },
            // cite: frameworks-base TextView.java#setShowSoftInputOnFocus
            MethodSpec {
                name: "setShowSoftInputOnFocus",
                proto: "(Z)V",
                handler: noop_void,
            },
            // cite: frameworks-base TextView.java#addTextChangedListener
            MethodSpec {
                name: "addTextChangedListener",
                proto: "(Landroid/text/TextWatcher;)V",
                handler: add_text_changed_listener,
            },
            // cite: frameworks-base TextView.java#setOnEditorActionListener
            MethodSpec {
                name: "setOnEditorActionListener",
                proto: "(Landroid/widget/TextView$OnEditorActionListener;)V",
                handler: set_on_editor_action_listener,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/TextView$OnEditorActionListener;",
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

fn set_text_char_sequence(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm()
        .set_text_view_text_and_dispatch(invocation, call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}

fn set_text_res_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm()
        .set_text_view_text_resource_and_dispatch(invocation, call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}

fn get_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_text_view_text(invocation)
        .map(DexExecutionResult::Value))
}

fn get_paint(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(
        crate::framework::android::view::impls::helpers::text_view_get_paint(invocation)
            .map(DexExecutionResult::Value),
    )
}

fn length(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::String(text)) = call.vm().read_text_view_text(invocation) else {
        return Ok(None);
    };
    let Some(value) = i32::try_from(text.encode_utf16().count()).ok() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

fn get_selection_start(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_text_view_selection_start(invocation)
        .map(DexExecutionResult::Int))
}

fn get_selection_end(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_text_view_selection_end(invocation)
        .map(DexExecutionResult::Int))
}

fn set_cursor_visible(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_text_view_cursor_visible(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn is_cursor_visible(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_text_view_cursor_visible(invocation)
        .map(DexExecutionResult::Int))
}

fn set_width(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field_and_request_layout(
            invocation,
            &crate::framework::android::view::impls::helpers::text_view_width_field(),
        )
        .map(|()| DexExecutionResult::Void))
}

fn set_text_size_unit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_text_view_text_size(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_text_size_sp(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 2 {
        return Ok(None);
    }
    const COMPLEX_UNIT_SP: i32 = 2;
    let sp_invocation = DexInvocation {
        arguments: smallvec::smallvec![
            invocation.arguments[0].clone(),
            DexValue::Int(COMPLEX_UNIT_SP),
            invocation.arguments[1].clone(),
        ],
        ..invocation.clone()
    };
    Ok(call
        .vm()
        .write_text_view_text_size(&sp_invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_text_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_text_view_text_color(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_text_appearance(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_text_view_text_appearance(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn add_text_changed_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_text_view_text_watcher(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_on_editor_action_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_listener_field(
            invocation,
            "Landroid/widget/TextView;",
            "Landroid/widget/TextView$OnEditorActionListener;",
            "onEditorActionListener",
        )
        .map(|()| DexExecutionResult::Void))
}
