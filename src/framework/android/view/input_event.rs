use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_FINAL, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base InputEvent.java#InputEvent
// cite: frameworks-base KeyEvent.java#KeyEvent, Callback
// cite: frameworks-base MotionEvent.java#MotionEvent
// cite: frameworks-base KeyCharacterMap.java#KeyCharacterMap
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/InputEvent;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base InputEvent.java#isFromSource
            MethodSpec {
                name: "isFromSource",
                proto: "(I)Z",
                handler: input_event_is_from_source,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/KeyEvent;",
        superclass: Some("Landroid/view/InputEvent;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/KeyEvent$Callback;",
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
        descriptor: "Landroid/view/MotionEvent;",
        superclass: Some("Landroid/view/InputEvent;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base MotionEvent.java#getAction
            MethodSpec {
                name: "getAction",
                proto: "()I",
                handler: motion_event_action,
            },
            // cite: frameworks-base MotionEvent.java#getActionMasked
            MethodSpec {
                name: "getActionMasked",
                proto: "()I",
                handler: motion_event_action_masked,
            },
            // cite: frameworks-base MotionEvent.java#getMetaState
            MethodSpec {
                name: "getMetaState",
                proto: "()I",
                handler: motion_event_meta_state,
            },
            // cite: frameworks-base MotionEvent.java#getDownTime
            MethodSpec {
                name: "getDownTime",
                proto: "()J",
                handler: motion_event_down_time,
            },
            // cite: frameworks-base MotionEvent.java#getEventTime
            MethodSpec {
                name: "getEventTime",
                proto: "()J",
                handler: motion_event_event_time,
            },
            // cite: frameworks-base MotionEvent.java#obtainNoHistory
            MethodSpec {
                name: "obtainNoHistory",
                proto: "(Landroid/view/MotionEvent;)Landroid/view/MotionEvent;",
                handler: motion_event_obtain_no_history,
            },
            // cite: frameworks-base MotionEvent.java#recycle
            MethodSpec {
                name: "recycle",
                proto: "()V",
                handler: motion_event_recycle,
            },
            // cite: frameworks-base MotionEvent.java#getX, getRawX
            MethodSpec {
                name: "getX",
                proto: "()F",
                handler: motion_event_x,
            },
            MethodSpec {
                name: "getX",
                proto: "(I)F",
                handler: motion_event_x,
            },
            MethodSpec {
                name: "getRawX",
                proto: "()F",
                handler: motion_event_x,
            },
            MethodSpec {
                name: "getRawX",
                proto: "(I)F",
                handler: motion_event_x,
            },
            // cite: frameworks-base MotionEvent.java#getY, getRawY
            MethodSpec {
                name: "getY",
                proto: "()F",
                handler: motion_event_y,
            },
            MethodSpec {
                name: "getY",
                proto: "(I)F",
                handler: motion_event_y,
            },
            MethodSpec {
                name: "getRawY",
                proto: "()F",
                handler: motion_event_y,
            },
            MethodSpec {
                name: "getRawY",
                proto: "(I)F",
                handler: motion_event_y,
            },
            // cite: frameworks-base MotionEvent.java#getPressure
            MethodSpec {
                name: "getPressure",
                proto: "()F",
                handler: motion_event_pressure,
            },
            MethodSpec {
                name: "getPressure",
                proto: "(I)F",
                handler: motion_event_pressure,
            },
            // cite: frameworks-base MotionEvent.java#getPointerCount
            MethodSpec {
                name: "getPointerCount",
                proto: "()I",
                handler: return_one,
            },
            // cite: frameworks-base MotionEvent.java#getActionIndex
            MethodSpec {
                name: "getActionIndex",
                proto: "()I",
                handler: return_zero,
            },
            // cite: frameworks-base MotionEvent.java#getHistorySize
            MethodSpec {
                name: "getHistorySize",
                proto: "()I",
                handler: return_zero,
            },
            // cite: frameworks-base MotionEvent.java#getButtonState
            MethodSpec {
                name: "getButtonState",
                proto: "()I",
                handler: return_zero,
            },
            // cite: frameworks-base MotionEvent.java#getSource
            MethodSpec {
                name: "getSource",
                proto: "()I",
                handler: motion_event_source,
            },
            // cite: frameworks-base MotionEvent.java#getClassification
            MethodSpec {
                name: "getClassification",
                proto: "()I",
                handler: return_zero,
            },
            // cite: frameworks-base MotionEvent.java#getPointerId
            MethodSpec {
                name: "getPointerId",
                proto: "(I)I",
                handler: return_zero,
            },
            // cite: frameworks-base MotionEvent.java#getToolType
            MethodSpec {
                name: "getToolType",
                proto: "(I)I",
                handler: return_one,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/KeyCharacterMap;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base KeyCharacterMap.java#load
            MethodSpec {
                name: "load",
                proto: "(I)Landroid/view/KeyCharacterMap;",
                handler: key_character_map_load,
            },
            // cite: frameworks-base KeyCharacterMap.java#getKeyboardType
            MethodSpec {
                name: "getKeyboardType",
                proto: "()I",
                handler: key_character_map_keyboard_type,
            },
        ],
    },
];

fn down_time_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/MotionEvent;".to_owned(),
        type_descriptor: "J".to_owned(),
        name: "downTime".to_owned(),
    }
}

fn event_time_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/MotionEvent;".to_owned(),
        type_descriptor: "J".to_owned(),
        name: "eventTime".to_owned(),
    }
}

fn x_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/MotionEvent;".to_owned(),
        type_descriptor: "F".to_owned(),
        name: "x".to_owned(),
    }
}

fn y_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/MotionEvent;".to_owned(),
        type_descriptor: "F".to_owned(),
        name: "y".to_owned(),
    }
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn input_event_is_from_source(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .input_event_is_from_source(invocation)
        .map(DexExecutionResult::Int))
}

fn motion_event_action(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_action(invocation)
        .map(DexExecutionResult::Int))
}

fn motion_event_action_masked(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_action_masked(invocation)
        .map(DexExecutionResult::Int))
}

fn motion_event_meta_state(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_meta_state(invocation)
        .map(DexExecutionResult::Int))
}

fn motion_event_down_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_time(invocation, &down_time_field())
        .map(|v| DexExecutionResult::Value(DexValue::Long(v))))
}

fn motion_event_event_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_time(invocation, &event_time_field())
        .map(|v| DexExecutionResult::Value(DexValue::Long(v))))
}

fn motion_event_obtain_no_history(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_obtain_no_history(invocation)
        .map(DexExecutionResult::Value))
}

fn motion_event_recycle(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn motion_event_x(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_axis_value(invocation, &x_field())
        .map(|v| DexExecutionResult::Value(DexValue::Float(v))))
}

fn motion_event_y(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_axis_value(invocation, &y_field())
        .map(|v| DexExecutionResult::Value(DexValue::Float(v))))
}

fn motion_event_pressure(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_pressure(invocation)
        .map(|v| DexExecutionResult::Value(DexValue::Float(v))))
}

fn motion_event_source(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .motion_event_source(invocation)
        .map(DexExecutionResult::Int))
}

fn key_character_map_load(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    let DexValue::Int(device_id) = args[0] else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/view/KeyCharacterMap;:device:{device_id}")),
    ))))
}

fn key_character_map_keyboard_type(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(3)))
}
