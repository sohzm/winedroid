use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_PUBLIC,
};

// cite: frameworks-base BoringLayout.java#BoringLayout, Metrics, isBoring, isFallbackLineSpacingEnabled
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/BoringLayout;",
        superclass: Some("Landroid/text/Layout;"),
        interfaces: &["Landroid/text/TextUtils$EllipsizeCallback;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "isBoring",
                proto: "(Ljava/lang/CharSequence;Landroid/text/TextPaint;Landroid/text/TextDirectionHeuristic;ZLandroid/text/BoringLayout$Metrics;)Landroid/text/BoringLayout$Metrics;",
                handler: is_boring,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/CharSequence;Landroid/text/TextPaint;ILandroid/text/Layout$Alignment;FFLandroid/text/BoringLayout$Metrics;ZLandroid/text/TextUtils$TruncateAt;IZ)V",
                handler: init_boring_layout,
            },
            MethodSpec {
                name: "isFallbackLineSpacingEnabled",
                proto: "()Z",
                handler: is_fallback_line_spacing_enabled,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/text/BoringLayout$Metrics;",
        superclass: Some("Landroid/graphics/Paint$FontMetricsInt;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn is_boring(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .boring_layout_is_boring(invocation)
        .map(DexExecutionResult::Value))
}

fn init_boring_layout(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_boring_layout(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn is_fallback_line_spacing_enabled(
    _: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}
