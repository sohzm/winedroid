use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

use super::spanned::{spannable_set_span, SPANNABLE_METHODS};

// cite: frameworks-base SpannableStringInternal.java#SpannableStringInternal
// cite: frameworks-base SpannableString.java#SpannableString, setSpan
// cite: frameworks-base SpannableStringBuilder.java#SpannableStringBuilder
// cite: frameworks-base Selection.java#Selection, setSelection
// cite: frameworks-base DynamicDrawableSpan.java#DynamicDrawableSpan
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/SpannableStringInternal;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: SPANNABLE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/SpannableString;",
        superclass: Some("Landroid/text/SpannableStringInternal;"),
        interfaces: &[
            "Ljava/lang/CharSequence;",
            "Landroid/text/GetChars;",
            "Landroid/text/Spannable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: init_from_char_sequence,
            },
            MethodSpec {
                name: "setSpan",
                proto: "(Ljava/lang/Object;III)V",
                handler: spannable_set_span,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/SpannableStringBuilder;",
        superclass: Some("Landroid/text/SpannableStringInternal;"),
        interfaces: &[
            "Ljava/lang/CharSequence;",
            "Landroid/text/GetChars;",
            "Landroid/text/Spannable;",
            "Landroid/text/Editable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init_empty_builder,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: init_builder_from_char_sequence,
            },
            MethodSpec {
                name: "setSpan",
                proto: "(Ljava/lang/Object;III)V",
                handler: spannable_set_span,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/Selection;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "setSelection",
                proto: "(Landroid/text/Spannable;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSelection",
                proto: "(Landroid/text/Spannable;II)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/style/DynamicDrawableSpan;",
        superclass: Some("Landroid/text/style/ReplacementSpan;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn init_empty_builder(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.text_mut().string_values.insert(key, String::new());
    Ok(Some(DexExecutionResult::Void))
}

fn init_builder_from_char_sequence(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, source]) = call.args() else {
        return Ok(None);
    };
    let text = call.char_sequence_text(source).unwrap_or_default();
    let key = call.value_identity_key(receiver);
    call.text_mut().string_values.insert(key, text);
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SpannableString.java#SpannableString
fn init_from_char_sequence(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    if call.value_class_descriptor(&args[0]) != Some("Landroid/text/SpannableString;") {
        return Ok(None);
    }
    let Some(text) = call.char_sequence_text(&args[1]) else {
        return Ok(None);
    };
    let key = call.value_identity_key(&args[0]);
    call.text_mut().string_values.insert(key, text);
    Ok(Some(DexExecutionResult::Void))
}
