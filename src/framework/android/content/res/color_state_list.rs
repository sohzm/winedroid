use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

// cite: frameworks-base ComplexColor.java#ComplexColor
// cite: frameworks-base ColorStateList.java#ColorStateList
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/content/res/ComplexColor;",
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
        descriptor: "Landroid/content/res/ColorStateList;",
        superclass: Some("Landroid/content/res/ComplexColor;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ColorStateList.java#valueOf
            MethodSpec {
                name: "valueOf",
                proto: "(I)Landroid/content/res/ColorStateList;",
                handler: value_of,
            },
            // cite: frameworks-base ColorStateList.java#getDefaultColor
            MethodSpec {
                name: "getDefaultColor",
                proto: "()I",
                handler: get_default_color,
            },
        ],
    },
];

fn value_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .color_state_list_value_of(invocation)
        .map(DexExecutionResult::Value))
}

fn get_default_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .color_state_list_get_default_color(invocation)
        .map(DexExecutionResult::Int))
}
