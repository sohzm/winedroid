use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_FINAL, ACC_PUBLIC,
};

// cite: libcore Charset.java#Charset
// cite: libcore StandardCharsets.java#UTF_8
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/nio/charset/Charset;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Charset.java#forName
            MethodSpec {
                name: "forName",
                proto: "(Ljava/lang/String;)Ljava/nio/charset/Charset;",
                handler: for_name,
            },
            // cite: libcore Charset.java#defaultCharset
            MethodSpec {
                name: "defaultCharset",
                proto: "()Ljava/nio/charset/Charset;",
                handler: default_charset,
            },
            // cite: libcore Charset.java#name
            MethodSpec {
                name: "name",
                proto: "()Ljava/lang/String;",
                handler: name,
            },
            // cite: libcore Charset.java#toString
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: name,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/nio/charset/StandardCharsets;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            // cite: libcore StandardCharsets.java#UTF_8
            StaticFieldSpec {
                name: "UTF_8",
                type_descriptor: "Ljava/nio/charset/Charset;",
                value: StaticFieldValue::Dynamic(utf_8),
            },
            // cite: libcore StandardCharsets.java#ISO_8859_1
            StaticFieldSpec {
                name: "ISO_8859_1",
                type_descriptor: "Ljava/nio/charset/Charset;",
                value: StaticFieldValue::Dynamic(iso_8859_1),
            },
            // cite: libcore StandardCharsets.java#US_ASCII
            StaticFieldSpec {
                name: "US_ASCII",
                type_descriptor: "Ljava/nio/charset/Charset;",
                value: StaticFieldValue::Dynamic(us_ascii),
            },
        ],
        instance_fields: &[],
        methods: &[],
    },
];

pub(crate) fn charset_value(name: &str) -> DexValue {
    DexValue::Reference(Rc::from(format!("Ljava/nio/charset/Charset;:{name}")))
}

fn utf_8(_context: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(charset_value("UTF-8"))
}

fn iso_8859_1(_context: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(charset_value("ISO-8859-1"))
}

fn us_ascii(_context: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(charset_value("US-ASCII"))
}

fn for_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(name) = invocation.arguments.first().and_then(|value| match value {
        DexValue::String(text) => Some(text.to_string()),
        _ => None,
    }) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(charset_value(
        &canonical_charset_name(&name),
    ))))
}

fn default_charset(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(charset_value("UTF-8"))))
}

fn name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::Reference(reference)) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some(name) = reference.strip_prefix("Ljava/nio/charset/Charset;:") else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        name,
    )))))
}

pub(crate) fn canonical_charset_name(name: &str) -> String {
    match name.to_ascii_uppercase().replace('_', "-").as_str() {
        "UTF-8" | "UTF8" => "UTF-8".to_owned(),
        "ISO-8859-1" | "ISO8859-1" | "LATIN1" | "ISO-LATIN-1" => "ISO-8859-1".to_owned(),
        "US-ASCII" | "ASCII" => "US-ASCII".to_owned(),
        "UTF-16" | "UTF-16LE" | "UTF-16BE" => "UTF-16".to_owned(),
        other => other.to_owned(),
    }
}
