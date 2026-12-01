use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::java::lang::primitives_impl as java_primitives;
use crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC,
};

// cite: libcore Objects.java#Objects
// cite: libcore Locale.java#Locale, ROOT, US, UK, ENGLISH, CANADA, CANADA_FRENCH, FRANCE, GERMAN
// cite: libcore BitSet.java#BitSet
// cite: libcore Currency.java#Currency
// cite: libcore NoSuchElementException.java#NoSuchElementException
// cite: libcore ConcurrentModificationException.java#ConcurrentModificationException
// cite: libcore Dictionary.java#Dictionary
// cite: libcore Hashtable.java#Hashtable
// cite: libcore Properties.java#Properties
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/Objects;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "toString",
                proto: "(Ljava/lang/Object;)Ljava/lang/String;",
                handler: objects_to_string,
            },
            MethodSpec {
                name: "requireNonNull",
                proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
                handler: objects_require_non_null,
            },
            MethodSpec {
                name: "requireNonNull",
                proto: "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;",
                handler: objects_require_non_null,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Locale;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;", "Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "ROOT",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_root),
            },
            StaticFieldSpec {
                name: "US",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_us),
            },
            StaticFieldSpec {
                name: "UK",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_uk),
            },
            StaticFieldSpec {
                name: "ENGLISH",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_english),
            },
            StaticFieldSpec {
                name: "CANADA",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_canada),
            },
            StaticFieldSpec {
                name: "CANADA_FRENCH",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_canada_french),
            },
            StaticFieldSpec {
                name: "FRANCE",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_france),
            },
            StaticFieldSpec {
                name: "GERMAN",
                type_descriptor: "Ljava/util/Locale;",
                value: StaticFieldValue::Dynamic(locale_german),
            },
        ],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getDefault",
                proto: "()Ljava/util/Locale;",
                handler: locale_get_default,
            },
            MethodSpec {
                name: "forLanguageTag",
                proto: "(Ljava/lang/String;)Ljava/util/Locale;",
                handler: locale_for_language_tag,
            },
            MethodSpec {
                name: "getCountry",
                proto: "()Ljava/lang/String;",
                handler: locale_get_country,
            },
            MethodSpec {
                name: "getDisplayLanguage",
                proto: "()Ljava/lang/String;",
                handler: locale_get_display_language,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/BitSet;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;", "Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Currency;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/NoSuchElementException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/ConcurrentModificationException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Dictionary;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Hashtable;",
        superclass: Some("Ljava/util/Dictionary;"),
        interfaces: &[
            "Ljava/util/Map;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Properties;",
        superclass: Some("Ljava/util/Hashtable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn locale_root(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:ROOT",
    )))
}
fn locale_us(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:US",
    )))
}
fn locale_uk(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:UK",
    )))
}
fn locale_english(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:ENGLISH",
    )))
}
fn locale_canada(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:CANADA",
    )))
}
fn locale_canada_french(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:CANADA_FRENCH",
    )))
}
fn locale_france(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:FRANCE",
    )))
}
fn locale_german(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/util/Locale;:GERMAN",
    )))
}

fn objects_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .objects_to_string(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn objects_require_non_null(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::objects_require_non_null(invocation).map(DexExecutionResult::Value))
}

fn locale_get_default(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from("Ljava/util/Locale;:default"),
    ))))
}

fn locale_for_language_tag(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::locale_for_language_tag(invocation).map(DexExecutionResult::Value))
}

fn locale_get_country(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from("US"),
    ))))
}

fn locale_get_display_language(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from("English"),
    ))))
}
