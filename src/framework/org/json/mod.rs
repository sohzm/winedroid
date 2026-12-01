use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

const JSON_OBJECT_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/lang/String;)V",
        handler: json_object_init_string,
    },
    MethodSpec {
        name: "put",
        proto: "(Ljava/lang/String;I)Lorg/json/JSONObject;",
        handler: json_object_put_value,
    },
    MethodSpec {
        name: "put",
        proto: "(Ljava/lang/String;J)Lorg/json/JSONObject;",
        handler: json_object_put_long,
    },
    MethodSpec {
        name: "put",
        proto: "(Ljava/lang/String;Ljava/lang/Object;)Lorg/json/JSONObject;",
        handler: json_object_put_value,
    },
    MethodSpec {
        name: "length",
        proto: "()I",
        handler: json_object_length,
    },
    MethodSpec {
        name: "isNull",
        proto: "(Ljava/lang/String;)Z",
        handler: json_object_is_null,
    },
    MethodSpec {
        name: "toString",
        proto: "()Ljava/lang/String;",
        handler: json_object_to_string,
    },
    MethodSpec {
        name: "getJSONArray",
        proto: "(Ljava/lang/String;)Lorg/json/JSONArray;",
        handler: json_object_get_json_array,
    },
    MethodSpec {
        name: "optJSONArray",
        proto: "(Ljava/lang/String;)Lorg/json/JSONArray;",
        handler: json_object_opt_json_array,
    },
    MethodSpec {
        name: "getString",
        proto: "(Ljava/lang/String;)Ljava/lang/String;",
        handler: json_object_get_string,
    },
    MethodSpec {
        name: "optString",
        proto: "(Ljava/lang/String;)Ljava/lang/String;",
        handler: json_object_opt_string,
    },
];

const JSON_ARRAY_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/util/Collection;)V",
        handler: json_array_init_collection,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/lang/String;)V",
        handler: json_array_init_string,
    },
    MethodSpec {
        name: "getJSONObject",
        proto: "(I)Lorg/json/JSONObject;",
        handler: json_array_get_json_object,
    },
    MethodSpec {
        name: "optJSONObject",
        proto: "(I)Lorg/json/JSONObject;",
        handler: json_array_opt_json_object,
    },
    MethodSpec {
        name: "getString",
        proto: "(I)Ljava/lang/String;",
        handler: json_array_get_string,
    },
    MethodSpec {
        name: "optString",
        proto: "(I)Ljava/lang/String;",
        handler: json_array_get_string,
    },
    MethodSpec {
        name: "isNull",
        proto: "(I)Z",
        handler: json_array_is_null,
    },
    MethodSpec {
        name: "put",
        proto: "(Ljava/lang/Object;)Lorg/json/JSONArray;",
        handler: json_array_put,
    },
    MethodSpec {
        name: "length",
        proto: "()I",
        handler: json_array_length,
    },
    MethodSpec {
        name: "toString",
        proto: "()Ljava/lang/String;",
        handler: json_array_to_string,
    },
];

// cite: libcore JSONObject.java#JSONObject
// cite: libcore JSONArray.java#JSONArray
// cite: libcore JSONException.java#JSONException
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Lorg/json/JSONObject;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: JSON_OBJECT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Lorg/json/JSONArray;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: JSON_ARRAY_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Lorg/json/JSONException;",
        superclass: Some("Ljava/lang/Exception;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn void_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn json_object_init_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#JSONObject
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().init_json_object_from_string(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn json_object_put_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#put
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_json_object_value(invocation)
        .map(DexExecutionResult::Value))
}

fn json_object_put_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#put
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_json_object_long(invocation)
        .map(DexExecutionResult::Value))
}

fn json_object_length(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#length
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .json_object_length(invocation)
        .map(DexExecutionResult::Int))
}

fn json_object_is_null(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#isNull
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .json_object_is_null(invocation)
        .map(DexExecutionResult::Int))
}

fn json_object_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#toString
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .json_object_to_string(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn json_object_get_json_array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#getJSONArray
    Ok(json_object_json_array(call, false))
}

fn json_object_opt_json_array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#optJSONArray
    Ok(json_object_json_array(call, true))
}

fn json_object_json_array(call: &FrameworkCall<'_>, optional: bool) -> Option<DexExecutionResult> {
    let invocation = call.invocation()?;
    let DexValue::String(entry_key) = invocation.arguments.get(1)? else {
        return None;
    };
    let entry_key = entry_key.clone();
    match call.vm().json_object_get_value(invocation) {
        Some(DexValue::Object(object))
            if object.class_descriptor == std::rc::Rc::from("Lorg/json/JSONArray;") =>
        {
            Some(DexExecutionResult::Value(DexValue::Object(object)))
        }
        _ if optional => Some(DexExecutionResult::Value(DexValue::Null)),
        _ => Some(DexExecutionResult::Throw(json_exception(
            call,
            &format!("No value for {entry_key}"),
        ))),
    }
}

fn json_object_get_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#getString
    Ok(json_object_string(call, false))
}

fn json_object_opt_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONObject.java#optString
    Ok(json_object_string(call, true))
}

fn json_object_string(call: &FrameworkCall<'_>, optional: bool) -> Option<DexExecutionResult> {
    let invocation = call.invocation()?;
    let DexValue::String(entry_key) = invocation.arguments.get(1)? else {
        return None;
    };
    let entry_key = entry_key.clone();
    let value = call
        .vm()
        .json_object_get_value(invocation)
        .as_ref()
        .and_then(json_coerce_to_string);
    match value {
        Some(value) => Some(DexExecutionResult::Value(DexValue::String(
            std::rc::Rc::from(value),
        ))),
        None if optional => Some(DexExecutionResult::Value(DexValue::String(
            std::rc::Rc::from(String::new()),
        ))),
        None => Some(DexExecutionResult::Throw(json_exception(
            call,
            &format!("No value for {entry_key}"),
        ))),
    }
}

fn json_array_init_collection(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONArray.java#JSONArray
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .init_json_array_from_collection(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn json_array_init_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONArray.java#JSONArray
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().init_json_array_from_string(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn json_array_get_json_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONArray.java#getJSONObject
    Ok(json_array_json_object(call, false))
}

fn json_array_opt_json_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONArray.java#optJSONObject
    Ok(json_array_json_object(call, true))
}

fn json_array_json_object(call: &FrameworkCall<'_>, optional: bool) -> Option<DexExecutionResult> {
    let invocation = call.invocation()?;
    let DexValue::Int(index) = invocation.arguments.get(1)? else {
        return None;
    };
    let index = *index;
    match call.vm().json_array_get_value(invocation) {
        Some(DexValue::Object(object))
            if object.class_descriptor == std::rc::Rc::from("Lorg/json/JSONObject;") =>
        {
            Some(DexExecutionResult::Value(DexValue::Object(object)))
        }
        _ if optional => Some(DexExecutionResult::Value(DexValue::Null)),
        _ => Some(DexExecutionResult::Throw(json_exception(
            call,
            &format!("No value at index {index}"),
        ))),
    }
}

fn json_array_get_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONArray.java#getString, optString
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .json_array_get_string(invocation)
        .map(DexExecutionResult::Value))
}

fn json_array_is_null(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONArray.java#isNull
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .json_array_is_null(invocation)
        .map(DexExecutionResult::Int))
}

fn json_array_put(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONArray.java#put
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .json_array_put_value(invocation)
        .map(DexExecutionResult::Value))
}

fn json_array_length(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONArray.java#length
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .json_array_length(invocation)
        .map(DexExecutionResult::Int))
}

fn json_array_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore JSONArray.java#toString
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .json_array_to_string(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn json_coerce_to_string(value: &DexValue) -> Option<String> {
    match value {
        DexValue::String(text) => Some(text.clone().to_string()),
        DexValue::Int(value) => Some(value.to_string()),
        DexValue::Long(value) => Some(value.to_string()),
        DexValue::Float(value) => Some(value.to_string()),
        DexValue::Null | DexValue::Object(_) | DexValue::Reference(_) | DexValue::Uninitialized => {
            None
        }
    }
}

fn json_exception(call: &FrameworkCall<'_>, message: &str) -> DexValue {
    let exception = call
        .vm()
        .allocate_object("Lorg/json/JSONException;".to_owned());
    call.vm().write_stored_instance_field(
        &exception,
        &DexFieldId {
            class_descriptor: "Ljava/lang/Throwable;".to_owned(),
            type_descriptor: "Ljava/lang/String;".to_owned(),
            name: "detailMessage".to_owned(),
        },
        DexValue::String(std::rc::Rc::from(message.to_owned())),
    );
    exception
}
