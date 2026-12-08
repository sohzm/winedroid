use crate::dex::{DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base Animator.java#Animator, AnimatorListener, AnimatorPauseListener
// cite: frameworks-base AnimatorListenerAdapter.java#AnimatorListenerAdapter
// cite: frameworks-base ValueAnimator.java#ValueAnimator, AnimatorUpdateListener
// cite: frameworks-base ObjectAnimator.java#ObjectAnimator
// cite: frameworks-base AnimatorSet.java#AnimatorSet, Builder
// cite: frameworks-base TimeInterpolator.java#TimeInterpolator
// cite: frameworks-base TypeEvaluator.java#TypeEvaluator
// cite: frameworks-base LayoutTransition.java#LayoutTransition
// cite: frameworks-base ArgbEvaluator.java#ArgbEvaluator
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/animation/Animator;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Animator.java#Animator, addListener, removeListener, start, cancel, end, isRunning, isStarted, setDuration, setStartDelay, setInterpolator
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "addListener",
                proto: "(Landroid/animation/Animator$AnimatorListener;)V",
                handler: animator_add_listener,
            },
            MethodSpec {
                name: "removeListener",
                proto: "(Landroid/animation/Animator$AnimatorListener;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "start",
                proto: "()V",
                handler: animator_start,
            },
            MethodSpec {
                name: "cancel",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "end",
                proto: "()V",
                handler: animator_start,
            },
            MethodSpec {
                name: "isRunning",
                proto: "()Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "isStarted",
                proto: "()Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "setDuration",
                proto: "(J)Landroid/animation/Animator;",
                handler: return_self,
            },
            MethodSpec {
                name: "setStartDelay",
                proto: "(J)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setInterpolator",
                proto: "(Landroid/animation/TimeInterpolator;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/animation/Animator$AnimatorListener;",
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
        descriptor: "Landroid/animation/Animator$AnimatorPauseListener;",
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
        descriptor: "Landroid/animation/TimeInterpolator;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base TimeInterpolator.java#getInterpolation
            MethodSpec {
                name: "getInterpolation",
                proto: "(F)F",
                handler: linear_interpolation,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/animation/TypeEvaluator;",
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
        descriptor: "Landroid/animation/ValueAnimator$AnimatorUpdateListener;",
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
        descriptor: "Landroid/animation/ValueAnimator;",
        superclass: Some("Landroid/animation/Animator;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ValueAnimator.java#ValueAnimator, ofFloat, ofInt, setFloatValues, setIntValues, setDuration, setInterpolator, setEvaluator, addUpdateListener, getAnimatedValue, getAnimatedFraction
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "ofFloat",
                proto: "([F)Landroid/animation/ValueAnimator;",
                handler: value_animator_of,
            },
            MethodSpec {
                name: "ofInt",
                proto: "([I)Landroid/animation/ValueAnimator;",
                handler: value_animator_of,
            },
            MethodSpec {
                name: "setFloatValues",
                proto: "([F)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setIntValues",
                proto: "([I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setDuration",
                proto: "(J)Landroid/animation/ValueAnimator;",
                handler: return_self,
            },
            MethodSpec {
                name: "setInterpolator",
                proto: "(Landroid/animation/TimeInterpolator;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setEvaluator",
                proto: "(Landroid/animation/TypeEvaluator;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "addUpdateListener",
                proto: "(Landroid/animation/ValueAnimator$AnimatorUpdateListener;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getAnimatedFraction",
                proto: "()F",
                handler: return_float_one,
            },
            MethodSpec {
                name: "getAnimatedValue",
                proto: "()Ljava/lang/Object;",
                handler: return_null,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/animation/ObjectAnimator;",
        superclass: Some("Landroid/animation/ValueAnimator;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ObjectAnimator.java#ObjectAnimator, ofFloat, ofInt, setDuration
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "ofFloat",
                proto: "(Ljava/lang/Object;Landroid/util/Property;[F)Landroid/animation/ObjectAnimator;",
                handler: object_animator_of,
            },
            MethodSpec {
                name: "ofFloat",
                proto: "(Ljava/lang/Object;Ljava/lang/String;[F)Landroid/animation/ObjectAnimator;",
                handler: object_animator_of,
            },
            MethodSpec {
                name: "ofInt",
                proto: "(Ljava/lang/Object;Landroid/util/Property;[I)Landroid/animation/ObjectAnimator;",
                handler: object_animator_of,
            },
            MethodSpec {
                name: "ofInt",
                proto: "(Ljava/lang/Object;Ljava/lang/String;[I)Landroid/animation/ObjectAnimator;",
                handler: object_animator_of,
            },
            MethodSpec {
                name: "setDuration",
                proto: "(J)Landroid/animation/ObjectAnimator;",
                handler: return_self,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/animation/AnimatorSet;",
        superclass: Some("Landroid/animation/Animator;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AnimatorSet.java#AnimatorSet, play, playTogether, setDuration
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "play",
                proto: "(Landroid/animation/Animator;)Landroid/animation/AnimatorSet$Builder;",
                handler: animator_set_play,
            },
            MethodSpec {
                name: "playTogether",
                proto: "([Landroid/animation/Animator;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "playTogether",
                proto: "(Ljava/util/Collection;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setDuration",
                proto: "(J)Landroid/animation/AnimatorSet;",
                handler: return_self,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/animation/AnimatorSet$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "with",
                proto: "(Landroid/animation/Animator;)Landroid/animation/AnimatorSet$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "before",
                proto: "(Landroid/animation/Animator;)Landroid/animation/AnimatorSet$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "after",
                proto: "(Landroid/animation/Animator;)Landroid/animation/AnimatorSet$Builder;",
                handler: return_self,
            },
            MethodSpec {
                name: "after",
                proto: "(J)Landroid/animation/AnimatorSet$Builder;",
                handler: return_self,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/animation/AnimatorListenerAdapter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Landroid/animation/Animator$AnimatorListener;",
            "Landroid/animation/Animator$AnimatorPauseListener;",
        ],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AnimatorListenerAdapter.java#AnimatorListenerAdapter
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onAnimationStart",
                proto: "(Landroid/animation/Animator;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onAnimationEnd",
                proto: "(Landroid/animation/Animator;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onAnimationCancel",
                proto: "(Landroid/animation/Animator;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onAnimationRepeat",
                proto: "(Landroid/animation/Animator;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/animation/LayoutTransition;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base LayoutTransition.java#LayoutTransition
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base LayoutTransition.java#disableTransitionType, enableTransitionType
            MethodSpec {
                name: "disableTransitionType",
                proto: "(I)V",
                handler: disable_transition_type,
            },
            MethodSpec {
                name: "enableTransitionType",
                proto: "(I)V",
                handler: disable_transition_type,
            },
        ],
    },
    // cite: frameworks-base ArgbEvaluator.java#ArgbEvaluator
    FrameworkClassSpec {
        descriptor: "Landroid/animation/ArgbEvaluator;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/animation/TypeEvaluator;"],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        }],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_float_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1.0_f32.to_bits() as i32)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn return_self(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.args().and_then(|args| args.first()) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(receiver.clone())))
}

// cite: frameworks-base Animator.java#addListener
fn animator_add_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([animator, listener]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(animator) || !call.value_is_object_like(listener) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let key = call.value_identity_key(animator);
    let listener = listener.clone();
    call.collections_mut()
        .list_entries
        .entry(key)
        .or_default()
        .push(listener);
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base Animator.java#start
fn animator_start(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(animator) = call.arg(0) else {
        return Ok(None);
    };
    if !call.value_is_object_like(animator) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let animator = animator.clone();
    let key = call.value_identity_key(&animator);
    let listeners = call
        .collections()
        .list_entries
        .get(&key)
        .cloned()
        .unwrap_or_default();
    for event_name in ["onAnimationStart", "onAnimationEnd"] {
        for listener in &listeners {
            if let Some(cls) = call.value_class_descriptor(listener).map(str::to_owned) {
                let method = DexMethodId {
                    class_descriptor: cls.clone(),
                    name: event_name.to_owned(),
                    proto: DexProto {
                        shorty: "VL".to_owned(),
                        return_type: "V".to_owned(),
                        parameters: vec!["Landroid/animation/Animator;".to_owned()],
                    },
                };
                if let Ok(Some(resolved)) = call
                    .vm()
                    .resolve_exact_method_in_class_hierarchy(&cls, &method)
                {
                    let _ = call.vm().execute_method(
                        None,
                        &resolved,
                        Some(&[listener.clone(), animator.clone()]),
                        call.depth() + 1,
                    );
                }
            }
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn animator_set_play(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let builder = call.alloc_object("Landroid/animation/AnimatorSet$Builder;");
    Ok(Some(DexExecutionResult::Value(builder)))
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

fn value_animator_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let animator = call.alloc_object("Landroid/animation/ValueAnimator;");
    Ok(Some(DexExecutionResult::Value(animator)))
}

fn object_animator_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let animator = call.alloc_object("Landroid/animation/ObjectAnimator;");
    Ok(Some(DexExecutionResult::Value(animator)))
}

fn disable_transition_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let DexValue::Int(transition_type) = args[1] else {
        return Ok(None);
    };
    if !(0..=4).contains(&transition_type) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}
