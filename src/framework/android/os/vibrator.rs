use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

// cite: frameworks-base VibrationEffect.java#VibrationEffect
// cite: frameworks-base Vibrator.java#Vibrator
// cite: frameworks-base VibratorManager.java#VibratorManager
// cite: frameworks-base SystemVibratorManager.java#SystemVibratorManager
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/os/VibrationEffect;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base VibrationEffect.java#createOneShot
            MethodSpec {
                name: "createOneShot",
                proto: "(JI)Landroid/os/VibrationEffect;",
                handler: create_one_shot,
            },
            // cite: frameworks-base VibrationEffect.java#createPredefined
            MethodSpec {
                name: "createPredefined",
                proto: "(I)Landroid/os/VibrationEffect;",
                handler: create_predefined,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/Vibrator;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Vibrator.java#hasVibrator
            MethodSpec {
                name: "hasVibrator",
                proto: "()Z",
                handler: return_one,
            },
            // cite: frameworks-base Vibrator.java#cancel
            MethodSpec {
                name: "cancel",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base Vibrator.java#vibrate
            MethodSpec {
                name: "vibrate",
                proto: "(J)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "vibrate",
                proto: "(Landroid/os/VibrationEffect;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "vibrate",
                proto: "(Landroid/os/VibrationEffect;Landroid/media/AudioAttributes;)V",
                handler: noop_void,
            },
            // cite: frameworks-base Vibrator.java#areAllPrimitivesSupported, getInfo
            // cite: frameworks-base VibratorInfo.java#EMPTY_VIBRATOR_INFO, isPrimitiveSupported
            MethodSpec {
                name: "areAllPrimitivesSupported",
                proto: "([I)Z",
                handler: are_all_primitives_supported,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/VibratorManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base VibratorManager.java#getDefaultVibrator
            MethodSpec {
                name: "getDefaultVibrator",
                proto: "()Landroid/os/Vibrator;",
                handler: get_default_vibrator,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/SystemVibratorManager;",
        superclass: Some("Landroid/os/VibratorManager;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn create_one_shot(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/VibrationEffect;:one-shot"),
    ))))
}

fn create_predefined(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/VibrationEffect;:predefined"),
    ))))
}

fn get_default_vibrator(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/Vibrator;:default"),
    ))))
}

fn are_all_primitives_supported(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let Some(length) = call.vm().array_length(&args[1]) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(i32::from(length == 0))))
}
