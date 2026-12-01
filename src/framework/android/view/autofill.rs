use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC, ACC_STATIC,
};

// cite: frameworks-base AutofillManager.java#AutofillManager, AutofillCallback
// cite: frameworks-base AutofillValue.java#AutofillValue
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/autofill/AutofillManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AutofillManager.java#registerCallback, unregisterCallback
            MethodSpec {
                name: "registerCallback",
                proto: "(Landroid/view/autofill/AutofillManager$AutofillCallback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unregisterCallback",
                proto: "(Landroid/view/autofill/AutofillManager$AutofillCallback;)V",
                handler: noop_void,
            },
            // cite: frameworks-base AutofillManager.java#notifyViewVisibilityChanged
            MethodSpec {
                name: "notifyViewVisibilityChanged",
                proto: "(Landroid/view/View;IZ)V",
                handler: notify_view_visibility_changed,
            },
            // cite: frameworks-base AutofillManager.java#notifyValueChanged
            MethodSpec {
                name: "notifyValueChanged",
                proto: "(Landroid/view/View;ILandroid/view/autofill/AutofillValue;)V",
                handler: notify_value_changed,
            },
            // cite: frameworks-base AutofillManager.java#notifyViewEntered
            MethodSpec {
                name: "notifyViewEntered",
                proto: "(Landroid/view/View;ILandroid/graphics/Rect;)V",
                handler: notify_view_entered,
            },
            // cite: frameworks-base AutofillManager.java#notifyViewExited, cancel
            MethodSpec {
                name: "notifyViewExited",
                proto: "(Landroid/view/View;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "notifyViewExited",
                proto: "(Landroid/view/View;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "cancel",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/autofill/AutofillManager$AutofillCallback;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AutofillManager.java#AutofillCallback
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/autofill/AutofillValue;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AutofillValue.java#forText
            MethodSpec {
                name: "forText",
                proto: "(Ljava/lang/CharSequence;)Landroid/view/autofill/AutofillValue;",
                handler: for_text,
            },
            // cite: frameworks-base AutofillValue.java#forToggle
            MethodSpec {
                name: "forToggle",
                proto: "(Z)Landroid/view/autofill/AutofillValue;",
                handler: for_toggle,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn is_nullable_object_like(call: &FrameworkCall<'_>, value: &DexValue) -> bool {
    matches!(value, DexValue::Null | DexValue::Int(0)) || call.value_is_object_like(value)
}

fn notify_view_visibility_changed(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
        || !matches!(args[3], DexValue::Int(_))
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn notify_value_changed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
        || !is_nullable_object_like(call, &args[3])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn notify_view_entered(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
        || !is_nullable_object_like(call, &args[3])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn for_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }

    let text = match &args[0] {
        DexValue::Null => DexValue::Null,
        DexValue::String(value) => {
            DexValue::String(Rc::from(android_trim_no_copy_spans_text(value).to_owned()))
        }
        DexValue::Object(_) | DexValue::Reference(_) => args[0].clone(),
        DexValue::Uninitialized | DexValue::Int(_) | DexValue::Long(_) | DexValue::Float(_) => {
            return Ok(None);
        }
    };

    Ok(Some(DexExecutionResult::Value(
        autofill_value_with_payload(call, 1, text),
    )))
}

fn for_toggle(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    let DexValue::Int(raw) = args[0] else {
        return Ok(None);
    };
    let boxed = if raw == 0 {
        DexValue::Reference(Rc::from("Ljava/lang/Boolean;:false"))
    } else {
        DexValue::Reference(Rc::from("Ljava/lang/Boolean;:true"))
    };

    Ok(Some(DexExecutionResult::Value(
        autofill_value_with_payload(call, 2, boxed),
    )))
}

fn autofill_value_with_payload(
    call: &FrameworkCall<'_>,
    value_type: i32,
    payload: DexValue,
) -> DexValue {
    let value = call.alloc_object("Landroid/view/autofill/AutofillValue;");
    call.write_field(
        &value,
        &autofill_value_type_field(),
        DexValue::Int(value_type),
    );
    call.write_field(&value, &autofill_value_value_field(), payload);
    value
}

fn autofill_value_type_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/autofill/AutofillValue;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "mType".to_owned(),
    }
}

fn autofill_value_value_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/autofill/AutofillValue;".to_owned(),
        type_descriptor: "Ljava/lang/Object;".to_owned(),
        name: "mValue".to_owned(),
    }
}

fn android_trim_no_copy_spans_text(value: &str) -> &str {
    let Some((start, _)) = value.char_indices().find(|(_, ch)| u32::from(*ch) > 0x20) else {
        return "";
    };
    let Some((end_start, end_char)) = value
        .char_indices()
        .rev()
        .find(|(_, ch)| u32::from(*ch) > 0x20)
    else {
        return "";
    };
    let end = end_start + end_char.len_utf8();

    &value[start..end]
}
