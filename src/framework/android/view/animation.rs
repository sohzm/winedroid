use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base AnimationUtils.java#AnimationUtils, currentAnimationTimeMillis, loadInterpolator
// cite: frameworks-base Interpolator.java#Interpolator
// cite: frameworks-base AccelerateInterpolator.java#AccelerateInterpolator
// cite: frameworks-base DecelerateInterpolator.java#DecelerateInterpolator
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/animation/AnimationUtils;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AnimationUtils.java#currentAnimationTimeMillis
            MethodSpec {
                name: "currentAnimationTimeMillis",
                proto: "()J",
                handler: current_animation_time_millis,
            },
            // cite: frameworks-base AnimationUtils.java#loadInterpolator
            MethodSpec {
                name: "loadInterpolator",
                proto: "(Landroid/content/Context;I)Landroid/view/animation/Interpolator;",
                handler: load_interpolator,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/animation/Interpolator;",
        superclass: None,
        interfaces: &["Landroid/animation/TimeInterpolator;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "getInterpolation",
            proto: "(F)F",
            handler: linear_interpolation,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/animation/AccelerateInterpolator;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/view/animation/Interpolator;"],
        modifiers: ACC_PUBLIC,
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
                proto: "(F)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getInterpolation",
                proto: "(F)F",
                handler: linear_interpolation,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/animation/DecelerateInterpolator;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/view/animation/Interpolator;"],
        modifiers: ACC_PUBLIC,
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
                proto: "(F)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getInterpolation",
                proto: "(F)F",
                handler: linear_interpolation,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn current_animation_time_millis(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Long(0))))
}

// cite: frameworks-base AnimationUtils.java#loadInterpolator
fn load_interpolator(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let interp = call.alloc_object("Landroid/view/animation/DecelerateInterpolator;");
    Ok(Some(DexExecutionResult::Value(interp)))
}

fn linear_interpolation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    match args.get(1) {
        Some(DexValue::Float(v)) => Ok(Some(DexExecutionResult::Int(v.to_bits() as i32))),
        Some(DexValue::Int(bits)) => Ok(Some(DexExecutionResult::Int(*bits))),
        _ => Ok(Some(DexExecutionResult::Int(1.0_f32.to_bits() as i32))),
    }
}
