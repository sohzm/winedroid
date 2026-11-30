use crate::dex_interpreter::{DexExecutionResult, DexInvocation, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base WebResourceResponse.java#WebResourceResponse
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/webkit/WebResourceResponse;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base WebResourceResponse.java#WebResourceResponse
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/lang/String;Ljava/lang/String;Ljava/io/InputStream;)V",
            handler: init_simple,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/lang/String;Ljava/lang/String;ILjava/lang/String;Ljava/util/Map;Ljava/io/InputStream;)V",
            handler: init_detailed,
        },
        // cite: frameworks-base WebResourceResponse.java#setMimeType, getMimeType
        MethodSpec {
            name: "setMimeType",
            proto: "(Ljava/lang/String;)V",
            handler: set_mime_type,
        },
        MethodSpec {
            name: "getMimeType",
            proto: "()Ljava/lang/String;",
            handler: get_mime_type,
        },
        // cite: frameworks-base WebResourceResponse.java#setEncoding, getEncoding
        MethodSpec {
            name: "setEncoding",
            proto: "(Ljava/lang/String;)V",
            handler: set_encoding,
        },
        MethodSpec {
            name: "getEncoding",
            proto: "()Ljava/lang/String;",
            handler: get_encoding,
        },
        // cite: frameworks-base WebResourceResponse.java#setStatusCodeAndReasonPhrase
        MethodSpec {
            name: "setStatusCodeAndReasonPhrase",
            proto: "(ILjava/lang/String;)V",
            handler: set_status_code_and_reason_phrase,
        },
        // cite: frameworks-base WebResourceResponse.java#getStatusCode, getReasonPhrase
        MethodSpec {
            name: "getStatusCode",
            proto: "()I",
            handler: get_status_code,
        },
        MethodSpec {
            name: "getReasonPhrase",
            proto: "()Ljava/lang/String;",
            handler: get_reason_phrase,
        },
        // cite: frameworks-base WebResourceResponse.java#setResponseHeaders, getResponseHeaders
        MethodSpec {
            name: "setResponseHeaders",
            proto: "(Ljava/util/Map;)V",
            handler: set_response_headers,
        },
        MethodSpec {
            name: "getResponseHeaders",
            proto: "()Ljava/util/Map;",
            handler: get_response_headers,
        },
        // cite: frameworks-base WebResourceResponse.java#setData, getData
        MethodSpec {
            name: "setData",
            proto: "(Ljava/io/InputStream;)V",
            handler: set_data,
        },
        MethodSpec {
            name: "getData",
            proto: "()Ljava/io/InputStream;",
            handler: get_data,
        },
    ],
}];

fn init_simple(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_init(invocation, false)
        .map(|()| DexExecutionResult::Void))
}

fn init_detailed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let status_code = status_argument(invocation, 3);
    let reason_phrase = string_argument(invocation, 4);
    if let Some(status_code) = status_code {
        if !is_valid_status_and_reason(status_code, reason_phrase.as_deref()) {
            return Ok(Some(DexExecutionResult::Throw(
                call.alloc_object("Ljava/lang/IllegalArgumentException;"),
            )));
        }
    }
    Ok(call
        .program()
        .web_resource_response_init(invocation, true)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base WebResourceResponse.java#setStatusCodeAndReasonPhrase
fn set_status_code_and_reason_phrase(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let status_code = status_argument(invocation, 1);
    let reason_phrase = string_argument(invocation, 2);
    if let Some(status_code) = status_code {
        if !is_valid_status_and_reason(status_code, reason_phrase.as_deref()) {
            return Ok(Some(DexExecutionResult::Throw(
                call.alloc_object("Ljava/lang/IllegalArgumentException;"),
            )));
        }
    }
    Ok(call
        .program()
        .web_resource_response_set_status(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_mime_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_set_mime_type(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_mime_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_mime_type(invocation)
        .map(DexExecutionResult::Value))
}

fn set_encoding(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_set_encoding(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_encoding(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_encoding(invocation)
        .map(DexExecutionResult::Value))
}

fn get_status_code(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_status_code(invocation)
        .map(DexExecutionResult::Int))
}

fn get_reason_phrase(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_reason_phrase(invocation)
        .map(DexExecutionResult::Value))
}

fn set_response_headers(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_set_headers(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_response_headers(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_headers(invocation)
        .map(DexExecutionResult::Value))
}

fn set_data(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_set_data(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_data(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .web_resource_response_data(invocation)
        .map(DexExecutionResult::Value))
}

fn string_argument(invocation: &DexInvocation, index: usize) -> Option<String> {
    match invocation.arguments.get(index) {
        Some(DexValue::String(value)) => Some(value.to_string()),
        _ => None,
    }
}

fn status_argument(invocation: &DexInvocation, index: usize) -> Option<i32> {
    match invocation.arguments.get(index) {
        Some(DexValue::Int(value)) => Some(*value),
        _ => None,
    }
}

// cite: frameworks-base WebResourceResponse.java#setStatusCodeAndReasonPhrase
fn is_valid_status_and_reason(status_code: i32, reason_phrase: Option<&str>) -> bool {
    if !(100..=599).contains(&status_code) || (300..400).contains(&status_code) {
        return false;
    }
    let Some(reason_phrase) = reason_phrase else {
        return false;
    };
    !reason_phrase.trim().is_empty() && reason_phrase.is_ascii()
}
