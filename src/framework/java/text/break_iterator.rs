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
