use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base InputFilter.java#InputFilter, LengthFilter
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/InputFilter;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/InputFilter$LengthFilter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/text/InputFilter;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base InputFilter.java#LengthFilter
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: length_filter_init,
            },
            // cite: frameworks-base InputFilter.java#getMax
            MethodSpec {
                name: "getMax",
                proto: "()I",
                handler: length_filter_get_max,
            },
        ],
    },
];

fn length_filter_max_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/text/InputFilter$LengthFilter;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "mMax".to_owned(),
    }
}

fn length_filter_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(max)]) = call.args() else {
        return Ok(None);
    };
    let (receiver, max) = (receiver.clone(), *max);
    call.write_field(&receiver, &length_filter_max_field(), DexValue::Int(max));
    Ok(Some(DexExecutionResult::Void))
}

fn length_filter_get_max(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let max = match call.read_field(receiver, &length_filter_max_field()) {
        Some(DexValue::Int(v)) => v,
        _ => 0,
    };
    Ok(Some(DexExecutionResult::Int(max)))
}
