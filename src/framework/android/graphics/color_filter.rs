use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_FINAL, ACC_PUBLIC,
};

// cite: frameworks-base ColorFilter.java#ColorFilter
// cite: frameworks-base BlendModeColorFilter.java#BlendModeColorFilter
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/ColorFilter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/BlendModeColorFilter;",
        superclass: Some("Landroid/graphics/ColorFilter;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base BlendModeColorFilter.java#BlendModeColorFilter
            MethodSpec {
                name: "<init>",
                proto: "(ILandroid/graphics/BlendMode;)V",
                handler: blend_mode_init,
            },
        ],
    },
];

fn blend_mode_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .blend_mode_color_filter_init(invocation)
        .map(|()| DexExecutionResult::Void))
}
