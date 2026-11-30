use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::dex_run::{java_core, java_primitives};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore Thread.java#Thread, UncaughtExceptionHandler
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Thread;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Runnable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: thread_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/Runnable;)V",
                handler: thread_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;)V",
                handler: thread_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/Runnable;Ljava/lang/String;)V",
                handler: thread_init,
            },
            MethodSpec {
                name: "currentThread",
                proto: "()Ljava/lang/Thread;",
                handler: thread_current_thread,
            },
            MethodSpec {
                name: "interrupted",
                proto: "()Z",
                handler: false_int,
            },
            MethodSpec {
                name: "isInterrupted",
                proto: "()Z",
                handler: false_int,
            },
            MethodSpec {
                name: "getUncaughtExceptionHandler",
                proto: "()Ljava/lang/Thread$UncaughtExceptionHandler;",
                handler: thread_get_uncaught_exception_handler,
            },
            MethodSpec {
                name: "getDefaultUncaughtExceptionHandler",
                proto: "()Ljava/lang/Thread$UncaughtExceptionHandler;",
                handler: thread_get_default_uncaught_exception_handler,
            },
            MethodSpec {
                name: "start",
                proto: "()V",
                handler: thread_start,
            },
            MethodSpec {
                name: "setDaemon",
                proto: "(Z)V",
                handler: thread_set_daemon,
            },
            MethodSpec {
                name: "setContextClassLoader",
                proto: "(Ljava/lang/ClassLoader;)V",
                handler: thread_set_context_class_loader,
            },
            MethodSpec {
                name: "setName",
                proto: "(Ljava/lang/String;)V",
                handler: thread_set_name,
            },
            MethodSpec {
                name: "getId",
                proto: "()J",
                handler: thread_get_id,
            },
            // cite: libcore Thread.java#getStackTrace
            MethodSpec {
                name: "getStackTrace",
                proto: "()[Ljava/lang/StackTraceElement;",
                handler: thread_get_stack_trace,
            },
            // cite: libcore Thread.java#getAllStackTraces
            MethodSpec {
                name: "getAllStackTraces",
                proto: "()Ljava/util/Map;",
                handler: thread_empty_map,
            },
            // cite: libcore Thread.java#getName
            MethodSpec {
                name: "getName",
                proto: "()Ljava/lang/String;",
                handler: thread_get_name,
            },
            // cite: libcore Thread.java#isAlive
            MethodSpec {
                name: "isAlive",
                proto: "()Z",
                handler: false_int,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Thread$UncaughtExceptionHandler;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "uncaughtException",
            proto: "(Ljava/lang/Thread;Ljava/lang/Throwable;)V",
            handler: thread_uncaught_exception,
        }],
    },
];

fn false_int(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn thread_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        let descriptor = call.method().proto.descriptor();
        if call
            .program()
            .initialize_thread(invocation, &descriptor)
            .is_none()
        {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn thread_current_thread(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Thread.java#currentThread
    Ok(Some(DexExecutionResult::Value(
        call.program().current_guest_thread(),
    )))
}

fn thread_get_uncaught_exception_handler(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if java_core::thread_reference(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(
        java_core::thread_uncaught_exception_handler(),
    )))
}

fn thread_get_default_uncaught_exception_handler(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        java_core::thread_uncaught_exception_handler(),
    )))
}

fn thread_start(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().thread_start(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn thread_set_daemon(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().thread_set_daemon(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn thread_set_context_class_loader(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .program()
        .thread_set_context_class_loader(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn thread_set_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().thread_set_name(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn thread_get_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if java_primitives::thread_get_id(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Long(1))))
}

fn thread_get_stack_trace(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let _ = invocation;
    let array = call
        .program()
        .allocate_array("[Ljava/lang/StackTraceElement;".to_owned(), 0);
    Ok(array.map(DexExecutionResult::Value))
}

fn thread_empty_map(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let map = call
        .program()
        .allocate_object("Ljava/util/HashMap;".to_owned());
    Ok(Some(DexExecutionResult::Value(map)))
}

fn thread_get_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let name = call
        .program()
        .read_stored_instance_field(
            &invocation.arguments[0],
            &crate::dex::DexFieldId {
                class_descriptor: "Ljava/lang/Thread;".to_owned(),
                type_descriptor: "Ljava/lang/String;".to_owned(),
                name: "name".to_owned(),
            },
        )
        .unwrap_or_else(|| DexValue::String(std::rc::Rc::from("main")));
    Ok(Some(DexExecutionResult::Value(name)))
}

fn thread_uncaught_exception(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if java_core::thread_uncaught_exception(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}
