use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_FINAL, ACC_PUBLIC,
};

// cite: frameworks-base LineBreakConfig.java#LineBreakConfig, Builder, setLineBreakStyle, setLineBreakWordStyle, build
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/text/LineBreakConfig;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/text/LineBreakConfig$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: builder_init,
            },
            MethodSpec {
                name: "setLineBreakStyle",
                proto: "(I)Landroid/graphics/text/LineBreakConfig$Builder;",
                handler: builder_set_line_break_style,
            },
            MethodSpec {
                name: "setLineBreakWordStyle",
                proto: "(I)Landroid/graphics/text/LineBreakConfig$Builder;",
                handler: builder_set_line_break_word_style,
            },
            MethodSpec {
                name: "build",
                proto: "()Landroid/graphics/text/LineBreakConfig;",
                handler: builder_build,
            },
        ],
    },
];

fn builder_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_line_break_config_builder(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn builder_set_line_break_style(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .line_break_config_builder_set_int(invocation, "lineBreakStyle")
        .map(DexExecutionResult::Value))
}

fn builder_set_line_break_word_style(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .line_break_config_builder_set_int(invocation, "lineBreakWordStyle")
        .map(DexExecutionResult::Value))
}

fn builder_build(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .line_break_config_builder_build(invocation)
        .map(DexExecutionResult::Value))
}
