use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC,
};

// cite: frameworks-base Intent.java#Intent
// cite: frameworks-base IntentFilter.java#IntentFilter
// cite: frameworks-base BroadcastReceiver.java#BroadcastReceiver
// cite: frameworks-base ComponentName.java#ComponentName
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/content/Intent;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;", "Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Intent.java#Intent
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Ljava/lang/Class;)V",
                handler: init_for_class,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;)V",
                handler: init_for_action,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;Landroid/net/Uri;)V",
                handler: init_for_action_and_uri,
            },
            // cite: frameworks-base Intent.java#getFlags
            MethodSpec {
                name: "getFlags",
                proto: "()I",
                handler: return_zero,
            },
            // cite: frameworks-base Intent.java#putIntegerArrayListExtra, getIntegerArrayListExtra
            MethodSpec {
                name: "putIntegerArrayListExtra",
                proto: "(Ljava/lang/String;Ljava/util/ArrayList;)Landroid/content/Intent;",
                handler: put_extra,
            },
            MethodSpec {
                name: "getIntegerArrayListExtra",
                proto: "(Ljava/lang/String;)Ljava/util/ArrayList;",
                handler: get_extra,
            },
            // cite: frameworks-base Intent.java#getData, setData
            MethodSpec {
                name: "getData",
                proto: "()Landroid/net/Uri;",
                handler: get_data,
            },
            MethodSpec {
                name: "setData",
                proto: "(Landroid/net/Uri;)Landroid/content/Intent;",
                handler: set_data,
            },
            // cite: frameworks-base Intent.java#setAction, getAction
            MethodSpec {
                name: "setAction",
                proto: "(Ljava/lang/String;)Landroid/content/Intent;",
                handler: set_action,
            },
            MethodSpec {
                name: "getAction",
                proto: "()Ljava/lang/String;",
                handler: get_action,
            },
            // cite: frameworks-base Intent.java#setDataAndType
            MethodSpec {
                name: "setDataAndType",
                proto: "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;",
                handler: set_data_and_type,
            },
            // cite: frameworks-base Intent.java#getType, mType
            MethodSpec {
                name: "getType",
                proto: "()Ljava/lang/String;",
                handler: get_type,
            },
            // cite: frameworks-base Intent.java#hasExtra
            MethodSpec {
                name: "hasExtra",
                proto: "(Ljava/lang/String;)Z",
                handler: has_extra,
            },
            // cite: frameworks-base Intent.java#getBooleanExtra
            MethodSpec {
                name: "getBooleanExtra",
                proto: "(Ljava/lang/String;Z)Z",
                handler: get_boolean_extra,
            },
            // cite: frameworks-base Intent.java#getIntExtra
            MethodSpec {
                name: "getIntExtra",
                proto: "(Ljava/lang/String;I)I",
                handler: get_int_extra,
            },
            // cite: frameworks-base Intent.java#getStringExtra
            MethodSpec {
                name: "getStringExtra",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: get_string_extra,
            },
            // cite: frameworks-base Intent.java#getSerializableExtra
            MethodSpec {
                name: "getSerializableExtra",
                proto: "(Ljava/lang/String;)Ljava/io/Serializable;",
                handler: get_serializable_extra,
            },
            // cite: frameworks-base Intent.java#getStringArrayListExtra
            MethodSpec {
                name: "getStringArrayListExtra",
                proto: "(Ljava/lang/String;)Ljava/util/ArrayList;",
                handler: get_serializable_extra,
            },
            // cite: frameworks-base Intent.java#putExtra
            MethodSpec {
                name: "putExtra",
                proto: "(Ljava/lang/String;Z)Landroid/content/Intent;",
                handler: put_extra,
            },
            MethodSpec {
                name: "putExtra",
                proto: "(Ljava/lang/String;I)Landroid/content/Intent;",
                handler: put_extra,
            },
            MethodSpec {
                name: "putExtra",
                proto: "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
                handler: put_extra,
            },
            // cite: frameworks-base Intent.java#getExtras
            MethodSpec {
                name: "getExtras",
                proto: "()Landroid/os/Bundle;",
                handler: return_null,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/IntentFilter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base IntentFilter.java#IntentFilter
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base IntentFilter.java#addAction
            MethodSpec {
                name: "addAction",
                proto: "(Ljava/lang/String;)V",
                handler: filter_add_action,
            },
            // cite: frameworks-base IntentFilter.java#countActions
            MethodSpec {
                name: "countActions",
                proto: "()I",
                handler: filter_count_actions,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/BroadcastReceiver;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base BroadcastReceiver.java#BroadcastReceiver
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/ComponentName;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Landroid/os/Parcelable;",
            "Ljava/lang/Cloneable;",
            "Ljava/lang/Comparable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ComponentName.java#ComponentName
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Ljava/lang/Class;)V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn init_for_class(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_intent_for_class(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn init_for_action(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_intent_for_action(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn init_for_action_and_uri(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_intent_for_action_and_uri(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn has_extra(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::String(name)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(i32::from(
        call.program()
            .intent_extra_value(&invocation.arguments[0], name)
            != DexValue::Null,
    ))))
}

fn get_boolean_extra(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::String(name)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let default = match invocation.arguments.get(2) {
        Some(DexValue::Int(value)) => *value,
        _ => 0,
    };
    let value = match call
        .program()
        .intent_extra_value(&invocation.arguments[0], name)
    {
        DexValue::Int(value) => value,
        _ => default,
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

fn get_int_extra(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    get_boolean_extra(call)
}

fn get_string_extra(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::String(name)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(
        call.program()
            .intent_extra_value(&invocation.arguments[0], name),
    )))
}

fn get_serializable_extra(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    get_string_extra(call)
}

fn put_extra(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 {
        return Ok(None);
    }
    let intent = args[0].clone();
    let DexValue::String(name) = &args[1] else {
        return Ok(None);
    };
    let key = (call.value_identity_key(&intent), name.to_string());
    call.app_mut().intent_extras.insert(key, args[2].clone());
    Ok(Some(DexExecutionResult::Value(intent)))
}

fn get_extra(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::String(name) = &args[1] else {
        return Ok(None);
    };
    let key = (call.value_identity_key(&args[0]), name.to_string());
    let value = call
        .app()
        .intent_extras
        .get(&key)
        .cloned()
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(value)))
}

fn get_data(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .intent_data(invocation)
        .map(DexExecutionResult::Value))
}

fn set_data(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .set_intent_data(invocation)
        .map(DexExecutionResult::Value))
}

fn set_action(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .set_intent_action(invocation)
        .map(DexExecutionResult::Value))
}

fn get_action(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .intent_action(invocation)
        .map(DexExecutionResult::Value))
}

fn set_data_and_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .set_intent_data_and_type(invocation)
        .map(DexExecutionResult::Value))
}

fn get_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(
        call.read_field(
            receiver,
            &DexFieldId {
                class_descriptor: "Landroid/content/Intent;".to_owned(),
                type_descriptor: "Ljava/lang/String;".to_owned(),
                name: "mType".to_owned(),
            },
        )
        .unwrap_or(DexValue::Null),
    )))
}

fn filter_add_action(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .add_intent_filter_action(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn filter_count_actions(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .intent_filter_action_count(invocation)
        .map(DexExecutionResult::Int))
}
