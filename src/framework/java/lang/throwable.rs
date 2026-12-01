use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

pub(crate) const THROWABLE_INIT_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/lang/String;)V",
        handler: throwable_init_message,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/lang/String;Ljava/lang/Throwable;)V",
        handler: throwable_init_message_and_cause,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/lang/Throwable;)V",
        handler: throwable_init_cause,
    },
];

const THROWABLE_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/lang/String;)V",
        handler: throwable_init_message,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/lang/String;Ljava/lang/Throwable;)V",
        handler: throwable_init_message_and_cause,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/lang/Throwable;)V",
        handler: throwable_init_cause,
    },
    MethodSpec {
        name: "printStackTrace",
        proto: "()V",
        handler: throwable_print_stack_trace,
    },
    MethodSpec {
        name: "initCause",
        proto: "(Ljava/lang/Throwable;)Ljava/lang/Throwable;",
        handler: throwable_set_cause,
    },
    MethodSpec {
        name: "addSuppressed",
        proto: "(Ljava/lang/Throwable;)V",
        handler: throwable_add_suppressed,
    },
    MethodSpec {
        name: "getSuppressed",
        proto: "()[Ljava/lang/Throwable;",
        handler: throwable_get_suppressed,
    },
    MethodSpec {
        name: "getStackTrace",
        proto: "()[Ljava/lang/StackTraceElement;",
        handler: throwable_get_stack_trace,
    },
    MethodSpec {
        name: "setStackTrace",
        proto: "([Ljava/lang/StackTraceElement;)V",
        handler: void_noop,
    },
];

// cite: libcore Throwable.java#Throwable
// cite: libcore Exception.java#Exception
// cite: libcore RuntimeException.java#RuntimeException
// cite: libcore Error.java#Error
// cite: libcore IllegalArgumentException.java#IllegalArgumentException
// cite: libcore IllegalStateException.java#IllegalStateException
// cite: libcore NullPointerException.java#NullPointerException
// cite: libcore UnsupportedOperationException.java#UnsupportedOperationException
// cite: libcore IndexOutOfBoundsException.java#IndexOutOfBoundsException
// cite: libcore ClassCastException.java#ClassCastException
// cite: libcore ReflectiveOperationException.java#ReflectiveOperationException
// cite: libcore InstantiationException.java#InstantiationException
// cite: libcore IllegalAccessException.java#IllegalAccessException
// cite: libcore ClassNotFoundException.java#ClassNotFoundException
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Throwable;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Exception;",
        superclass: Some("Ljava/lang/Throwable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/RuntimeException;",
        superclass: Some("Ljava/lang/Exception;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Error;",
        superclass: Some("Ljava/lang/Throwable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/IllegalArgumentException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/IllegalStateException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/NullPointerException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/UnsupportedOperationException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/IndexOutOfBoundsException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/ClassCastException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/ReflectiveOperationException;",
        superclass: Some("Ljava/lang/Exception;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/InstantiationException;",
        superclass: Some("Ljava/lang/ReflectiveOperationException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/IllegalAccessException;",
        superclass: Some("Ljava/lang/ReflectiveOperationException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/ClassNotFoundException;",
        superclass: Some("Ljava/lang/ReflectiveOperationException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    // cite: libcore StackTraceElement.java#StackTraceElement
    FrameworkClassSpec {
        descriptor: "Ljava/lang/StackTraceElement;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getClassName",
                proto: "()Ljava/lang/String;",
                handler: stack_trace_get_class_name,
            },
            MethodSpec {
                name: "getMethodName",
                proto: "()Ljava/lang/String;",
                handler: stack_trace_get_method_name,
            },
            MethodSpec {
                name: "getFileName",
                proto: "()Ljava/lang/String;",
                handler: stack_trace_get_file_name,
            },
            MethodSpec {
                name: "getLineNumber",
                proto: "()I",
                handler: stack_trace_get_line_number,
            },
            MethodSpec {
                name: "getModuleName",
                proto: "()Ljava/lang/String;",
                handler: stack_trace_get_null,
            },
            MethodSpec {
                name: "getClassLoaderName",
                proto: "()Ljava/lang/String;",
                handler: stack_trace_get_null,
            },
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: stack_trace_to_string,
            },
        ],
    },
];

fn void_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn throwable_init_message(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call
            .program()
            .initialize_throwable_message(invocation)
            .is_none()
        {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn throwable_init_message_and_cause(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call
            .program()
            .initialize_throwable_message_and_cause(invocation)
            .is_none()
        {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn throwable_init_cause(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call
            .program()
            .initialize_throwable_cause(invocation)
            .is_none()
        {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn throwable_print_stack_trace(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .program()
        .throwable_print_stack_trace(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn throwable_set_cause(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .throwable_init_cause(invocation)
        .map(DexExecutionResult::Value))
}

fn throwable_add_suppressed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .program()
        .throwable_add_suppressed(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn throwable_get_suppressed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .throwable_get_suppressed(invocation)
        .map(DexExecutionResult::Value))
}

fn throwable_get_stack_trace(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Throwable.java#getStackTrace
    Ok(Some(DexExecutionResult::Value(
        call.program()
            .allocate_filled_array("[Ljava/lang/StackTraceElement;".to_owned(), Vec::new()),
    )))
}

fn stack_trace_element_field(name: &str, type_descriptor: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Ljava/lang/StackTraceElement;".to_owned(),
        type_descriptor: type_descriptor.to_owned(),
        name: name.to_owned(),
    }
}

fn stack_trace_string_field(call: &mut FrameworkCall<'_>, name: &str) -> Option<String> {
    let receiver = call.arg(0)?.clone();
    match call.read_field(
        &receiver,
        &stack_trace_element_field(name, "Ljava/lang/String;"),
    )? {
        DexValue::String(value) => Some(value.to_string()),
        _ => None,
    }
}

fn stack_trace_get_class_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let name = stack_trace_string_field(call, "className").unwrap_or_default();
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        name,
    )))))
}

fn stack_trace_get_method_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let name = stack_trace_string_field(call, "methodName").unwrap_or_default();
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        name,
    )))))
}

fn stack_trace_get_file_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        stack_trace_string_field(call, "fileName")
            .map_or(DexValue::Null, |name| DexValue::String(Rc::from(name))),
    )))
}

fn stack_trace_get_line_number(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let line = match call.read_field(&receiver, &stack_trace_element_field("lineNumber", "I")) {
        Some(DexValue::Int(line)) => line,
        _ => -1,
    };
    Ok(Some(DexExecutionResult::Int(line)))
}

fn stack_trace_get_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn stack_trace_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let class_name = stack_trace_string_field(call, "className").unwrap_or_default();
    let method_name = stack_trace_string_field(call, "methodName").unwrap_or_default();
    let file_name = stack_trace_string_field(call, "fileName");
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let line = match call.read_field(&receiver, &stack_trace_element_field("lineNumber", "I")) {
        Some(DexValue::Int(line)) => line,
        _ => -1,
    };
    let location = match file_name {
        Some(file) if line >= 0 => format!("{file}:{line}"),
        Some(file) => file,
        None => "Unknown Source".to_owned(),
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        format!("{class_name}.{method_name}({location})"),
    )))))
}
