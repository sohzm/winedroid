use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

// cite: frameworks-base Uri.java#Uri, parse, getScheme, getQuery, getFragment, getHost, getAuthority, getPath, getLastPathSegment, getPathSegments, getQueryParameterNames, getQueryParameters, getQueryParameter, toString
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/net/Uri;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;", "Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "parse",
                proto: "(Ljava/lang/String;)Landroid/net/Uri;",
                handler: parse,
            },
            MethodSpec {
                name: "getScheme",
                proto: "()Ljava/lang/String;",
                handler: get_component,
            },
            MethodSpec {
                name: "getQuery",
                proto: "()Ljava/lang/String;",
                handler: get_component,
            },
            MethodSpec {
                name: "getFragment",
                proto: "()Ljava/lang/String;",
                handler: get_component,
            },
            MethodSpec {
                name: "getHost",
                proto: "()Ljava/lang/String;",
                handler: get_component,
            },
            MethodSpec {
                name: "getAuthority",
                proto: "()Ljava/lang/String;",
                handler: get_component,
            },
            MethodSpec {
                name: "getPath",
                proto: "()Ljava/lang/String;",
                handler: get_component,
            },
            MethodSpec {
                name: "getLastPathSegment",
                proto: "()Ljava/lang/String;",
                handler: get_component,
            },
            MethodSpec {
                name: "getPathSegments",
                proto: "()Ljava/util/List;",
                handler: get_path_segments,
            },
            MethodSpec {
                name: "getQueryParameterNames",
                proto: "()Ljava/util/Set;",
                handler: get_query_parameter_names,
            },
            MethodSpec {
                name: "getQueryParameters",
                proto: "(Ljava/lang/String;)Ljava/util/List;",
                handler: get_query_parameters,
            },
            MethodSpec {
                name: "getQueryParameter",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: get_query_parameter,
            },
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: to_string,
            },
            // cite: frameworks-base Uri.java#buildUpon
            MethodSpec {
                name: "buildUpon",
                proto: "()Landroid/net/Uri$Builder;",
                handler: build_upon,
            },
        ],
    },
    // cite: frameworks-base Uri.java#Builder
    FrameworkClassSpec {
        descriptor: "Landroid/net/Uri$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: builder_noop,
            },
            MethodSpec {
                name: "appendQueryParameter",
                proto: "(Ljava/lang/String;Ljava/lang/String;)Landroid/net/Uri$Builder;",
                handler: builder_append_query_parameter,
            },
            MethodSpec {
                name: "appendPath",
                proto: "(Ljava/lang/String;)Landroid/net/Uri$Builder;",
                handler: builder_append_path,
            },
            MethodSpec {
                name: "build",
                proto: "()Landroid/net/Uri;",
                handler: builder_build,
            },
        ],
    },
];

fn parse(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .parse_uri(invocation)
        .map(DexExecutionResult::Value))
}

fn get_component(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let component = match call.method().name.as_str() {
        "getScheme" => "scheme",
        "getQuery" => "query",
        "getFragment" => "fragment",
        "getHost" => "host",
        "getAuthority" => "authority",
        "getPath" => "path",
        "getLastPathSegment" => "lastPathSegment",
        _ => return Ok(None),
    };
    Ok(call
        .vm()
        .uri_component(invocation, component)
        .map(DexExecutionResult::Value))
}

fn get_path_segments(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .uri_path_segments(invocation)
        .map(DexExecutionResult::Value))
}

fn get_query_parameter_names(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(pairs) = call.vm().uri_query_pairs(invocation) else {
        return Ok(None);
    };
    let mut names = Vec::new();
    for (name, _) in pairs {
        let value = DexValue::String(Rc::from(name));
        if !names.contains(&value) {
            names.push(value);
        }
    }
    let set = call.alloc_object("Ljava/util/LinkedHashSet;");
    let key = call.value_identity_key(&set);
    call.collections_mut().list_entries.insert(key, names);
    Ok(Some(DexExecutionResult::Value(set)))
}

fn get_query_parameters(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::String(wanted)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let Some(pairs) = call.vm().uri_query_pairs(invocation) else {
        return Ok(None);
    };
    let values: Vec<DexValue> = pairs
        .into_iter()
        .filter(|(name, _)| name.as_str() == wanted.as_ref())
        .map(|(_, value)| DexValue::String(Rc::from(value)))
        .collect();
    let list = call.alloc_object("Ljava/util/ArrayList;");
    let key = call.value_identity_key(&list);
    call.collections_mut().list_entries.insert(key, values);
    Ok(Some(DexExecutionResult::Value(list)))
}

fn get_query_parameter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::String(wanted)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let Some(pairs) = call.vm().uri_query_pairs(invocation) else {
        return Ok(None);
    };
    let value = pairs
        .into_iter()
        .find(|(name, _)| name.as_str() == wanted.as_ref())
        .map(|(_, value)| DexValue::String(Rc::from(value)))
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(value)))
}

fn to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .uri_to_string(invocation)
        .map(DexExecutionResult::Value))
}

fn builder_raw_field() -> crate::dex::DexFieldId {
    crate::dex::DexFieldId {
        class_descriptor: "Landroid/net/Uri$Builder;".to_owned(),
        name: "mRaw".to_owned(),
        type_descriptor: "Ljava/lang/String;".to_owned(),
    }
}

fn builder_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base Uri.java#buildUpon
fn build_upon(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let raw = call
        .vm()
        .uri_to_string(invocation)
        .and_then(|v| call.vm().string_text(&v))
        .unwrap_or_default();
    let builder = call.alloc_object("Landroid/net/Uri$Builder;");
    call.write_field(
        &builder,
        &builder_raw_field(),
        DexValue::String(Rc::from(raw)),
    );
    Ok(Some(DexExecutionResult::Value(builder)))
}

// cite: frameworks-base Uri.java#Builder.appendQueryParameter
fn builder_append_query_parameter(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([builder, key, value]) = call.args() else {
        return Ok(None);
    };
    let builder = builder.clone();
    let key_s = call.vm().string_text(key).unwrap_or_default();
    let val_s = call.vm().string_text(value).unwrap_or_default();
    let mut raw = call
        .read_field(&builder, &builder_raw_field())
        .and_then(|v| call.vm().string_text(&v))
        .unwrap_or_default();
    let sep = if raw.contains('?') { '&' } else { '?' };
    raw.push(sep);
    raw.push_str(&key_s);
    raw.push('=');
    raw.push_str(&val_s);
    call.write_field(
        &builder,
        &builder_raw_field(),
        DexValue::String(Rc::from(raw)),
    );
    Ok(Some(DexExecutionResult::Value(builder)))
}

// cite: frameworks-base Uri.java#Builder.appendPath
fn builder_append_path(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([builder, segment]) = call.args() else {
        return Ok(None);
    };
    let builder = builder.clone();
    let seg_s = call.vm().string_text(segment).unwrap_or_default();
    let mut raw = call
        .read_field(&builder, &builder_raw_field())
        .and_then(|v| call.vm().string_text(&v))
        .unwrap_or_default();
    if !raw.ends_with('/') {
        raw.push('/');
    }
    raw.push_str(&seg_s);
    call.write_field(
        &builder,
        &builder_raw_field(),
        DexValue::String(Rc::from(raw)),
    );
    Ok(Some(DexExecutionResult::Value(builder)))
}

// cite: frameworks-base Uri.java#Builder.build
fn builder_build(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(builder) = call.arg(0) else {
        return Ok(None);
    };
    let raw = call
        .read_field(builder, &builder_raw_field())
        .and_then(|v| call.vm().string_text(&v))
        .unwrap_or_default();
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let bridged = crate::dex_interpreter::DexInvocation {
        kind: invocation.kind,
        range: invocation.range,
        method_index: invocation.method_index,
        argument_registers: Default::default(),
        arguments: smallvec::smallvec![DexValue::String(Rc::from(raw))],
    };
    Ok(call.vm().parse_uri(&bridged).map(DexExecutionResult::Value))
}
