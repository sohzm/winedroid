use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

// cite: libcore BreakIterator.java#BreakIterator
// cite: libcore DecimalFormatSymbols.java#DecimalFormatSymbols
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/text/BreakIterator;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getLineInstance",
                proto: "(Ljava/util/Locale;)Ljava/text/BreakIterator;",
                handler: break_iterator_get_line_instance,
            },
            MethodSpec {
                name: "setText",
                proto: "(Ljava/text/CharacterIterator;)V",
                handler: break_iterator_set_text,
            },
            MethodSpec {
                name: "next",
                proto: "()I",
                handler: break_iterator_next,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/text/DecimalFormatSymbols;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;", "Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getInstance",
                proto: "()Ljava/text/DecimalFormatSymbols;",
                handler: decimal_format_symbols_get_instance,
            },
            MethodSpec {
                name: "getDecimalSeparator",
                proto: "()C",
                handler: decimal_format_symbols_decimal_separator,
            },
            MethodSpec {
                name: "getGroupingSeparator",
                proto: "()C",
                handler: decimal_format_symbols_grouping_separator,
            },
        ],
    },
    // cite: libcore Collator.java#Collator, getInstance, compare
    FrameworkClassSpec {
        descriptor: "Ljava/text/Collator;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/Comparator;", "Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getInstance",
                proto: "()Ljava/text/Collator;",
                handler: collator_get_instance,
            },
            MethodSpec {
                name: "getInstance",
                proto: "(Ljava/util/Locale;)Ljava/text/Collator;",
                handler: collator_get_instance,
            },
            MethodSpec {
                name: "compare",
                proto: "(Ljava/lang/String;Ljava/lang/String;)I",
                handler: collator_compare,
            },
        ],
    },
    // cite: frameworks-base AlphabeticIndex.java#AlphabeticIndex, ImmutableIndex, Bucket
    FrameworkClassSpec {
        descriptor: "Landroid/icu/text/AlphabeticIndex;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/util/Locale;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "addLabels",
                proto: "([Ljava/util/Locale;)Landroid/icu/text/AlphabeticIndex;",
                handler: return_self,
            },
            MethodSpec {
                name: "buildImmutableIndex",
                proto: "()Landroid/icu/text/AlphabeticIndex$ImmutableIndex;",
                handler: alphabetic_index_build_immutable,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/icu/text/AlphabeticIndex$ImmutableIndex;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getBucketIndex",
                proto: "(Ljava/lang/CharSequence;)I",
                handler: immutable_index_get_bucket_index,
            },
            MethodSpec {
                name: "getBucket",
                proto: "(I)Landroid/icu/text/AlphabeticIndex$Bucket;",
                handler: immutable_index_get_bucket,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/icu/text/AlphabeticIndex$Bucket;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "getLabel",
            proto: "()Ljava/lang/String;",
            handler: bucket_get_label,
        }],
    },
];

fn break_iterator_get_line_instance(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .break_iterator_get_line_instance(invocation)
        .map(DexExecutionResult::Value))
}

fn break_iterator_set_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .break_iterator_set_character_iterator_text(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn break_iterator_next(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .break_iterator_next(invocation)
        .map(DexExecutionResult::Int))
}

fn decimal_format_symbols_get_instance(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from("Ljava/text/DecimalFormatSymbols;:root"),
    ))))
}

fn decimal_format_symbols_decimal_separator(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int('.' as i32)))
}

fn decimal_format_symbols_grouping_separator(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(',' as i32)))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_self(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(receiver.clone())))
}

// cite: libcore Collator.java#getInstance
fn collator_get_instance(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let obj = call.alloc_object("Ljava/text/Collator;");
    Ok(Some(DexExecutionResult::Value(obj)))
}

// cite: libcore Collator.java#compare
fn collator_compare(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_collator, a, b]) = call.args() else {
        return Ok(None);
    };
    let a_s = call.vm().string_text(a).unwrap_or_default().to_lowercase();
    let b_s = call.vm().string_text(b).unwrap_or_default().to_lowercase();
    Ok(Some(DexExecutionResult::Int(a_s.cmp(&b_s) as i32)))
}

// cite: frameworks-base AlphabeticIndex.java#buildImmutableIndex
fn alphabetic_index_build_immutable(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let obj = call.alloc_object("Landroid/icu/text/AlphabeticIndex$ImmutableIndex;");
    Ok(Some(DexExecutionResult::Value(obj)))
}

// cite: frameworks-base AlphabeticIndex.java#ImmutableIndex.getBucketIndex
fn immutable_index_get_bucket_index(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([_idx, text]) = call.args() else {
        return Ok(None);
    };
    let s = call.vm().string_text(text).unwrap_or_default();
    let first = s.trim().chars().next().unwrap_or('#').to_ascii_uppercase();
    let bucket = if first.is_ascii_alphabetic() {
        (first as i32) - ('A' as i32) + 1
    } else {
        0
    };
    Ok(Some(DexExecutionResult::Int(bucket)))
}

// cite: frameworks-base AlphabeticIndex.java#ImmutableIndex.getBucket
fn immutable_index_get_bucket(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_idx, DexValue::Int(bucket_index)]) = call.args() else {
        return Ok(None);
    };
    let label = if (1..=26).contains(bucket_index) {
        ((b'A' + (*bucket_index as u8 - 1)) as char).to_string()
    } else {
        "#".to_owned()
    };
    let bucket = call.alloc_object("Landroid/icu/text/AlphabeticIndex$Bucket;");
    call.write_field(
        &bucket,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/icu/text/AlphabeticIndex$Bucket;".to_owned(),
            name: "mLabel".to_owned(),
            type_descriptor: "Ljava/lang/String;".to_owned(),
        },
        DexValue::String(std::rc::Rc::from(label)),
    );
    Ok(Some(DexExecutionResult::Value(bucket)))
}

// cite: frameworks-base AlphabeticIndex.java#Bucket.getLabel
fn bucket_get_label(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(bucket) = call.arg(0) else {
        return Ok(None);
    };
    let label = call
        .read_field(
            bucket,
            &crate::dex::DexFieldId {
                class_descriptor: "Landroid/icu/text/AlphabeticIndex$Bucket;".to_owned(),
                name: "mLabel".to_owned(),
                type_descriptor: "Ljava/lang/String;".to_owned(),
            },
        )
        .unwrap_or_else(|| DexValue::String(std::rc::Rc::from("#")));
    Ok(Some(DexExecutionResult::Value(label)))
}
