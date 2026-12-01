use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::SpannableSpanState;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base GetChars.java#GetChars
// cite: frameworks-base Spanned.java#Spanned
// cite: frameworks-base Spannable.java#Spannable, setSpan
// cite: frameworks-base Editable.java#Editable
// cite: frameworks-base ParcelableSpan.java#ParcelableSpan
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/GetChars;",
        superclass: None,
        interfaces: &["Ljava/lang/CharSequence;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/Spanned;",
        superclass: None,
        interfaces: &["Ljava/lang/CharSequence;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/Spannable;",
        superclass: None,
        interfaces: &["Landroid/text/Spanned;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "setSpan",
            proto: "(Ljava/lang/Object;III)V",
            handler: spannable_set_span,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/Editable;",
        superclass: None,
        interfaces: &[
            "Ljava/lang/CharSequence;",
            "Landroid/text/GetChars;",
            "Landroid/text/Spannable;",
            "Ljava/lang/Appendable;",
        ],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/ParcelableSpan;",
        superclass: None,
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

// cite: frameworks-base Spannable.java#setSpan
pub(crate) fn spannable_set_span(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 5
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
    {
        return Ok(None);
    }
    let DexValue::Int(start) = args[2] else {
        return Ok(None);
    };
    let DexValue::Int(end) = args[3] else {
        return Ok(None);
    };
    let DexValue::Int(flags) = args[4] else {
        return Ok(None);
    };
    let Some(text) = call.char_sequence_text(&args[0]) else {
        return Ok(None);
    };
    let Ok(length) = i32::try_from(text.encode_utf16().count()) else {
        return Ok(None);
    };
    if start < 0 || end < start || end > length {
        return Ok(None);
    }

    let key = call.value_identity_key(&args[0]);
    call.text_mut()
        .spannable_spans
        .entry(key)
        .or_default()
        .push(SpannableSpanState {
            value: args[1].clone(),
            start,
            end,
            flags,
        });

    Ok(Some(DexExecutionResult::Void))
}
