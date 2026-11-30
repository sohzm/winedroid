use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base Handler.java#Handler
// cite: frameworks-base Looper.java#Looper
// cite: frameworks-base SystemClock.java#SystemClock
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/os/Handler;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Handler.java#Handler
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/os/Looper;)V",
                handler: init,
            },
            // cite: frameworks-base Handler.java#createAsync
            MethodSpec {
                name: "createAsync",
                proto: "(Landroid/os/Looper;)Landroid/os/Handler;",
                handler: create_async,
            },
            // cite: frameworks-base Handler.java#post, postDelayed, postAtFrontOfQueue
            MethodSpec {
                name: "post",
                proto: "(Ljava/lang/Runnable;)Z",
                handler: post,
            },
            MethodSpec {
                name: "postDelayed",
                proto: "(Ljava/lang/Runnable;J)Z",
                handler: post_delayed,
            },
            MethodSpec {
                name: "postAtFrontOfQueue",
                proto: "(Ljava/lang/Runnable;)Z",
                handler: post_at_front,
            },
            // cite: frameworks-base Handler.java#removeCallbacks
            MethodSpec {
                name: "removeCallbacks",
                proto: "(Ljava/lang/Runnable;)V",
                handler: remove_callbacks,
            },
            // cite: frameworks-base Handler.java#obtainMessage
            MethodSpec {
                name: "obtainMessage",
                proto: "(ILjava/lang/Object;)Landroid/os/Message;",
                handler: obtain_message,
            },
            // cite: frameworks-base Handler.java#getLooper
            MethodSpec {
                name: "getLooper",
                proto: "()Landroid/os/Looper;",
                handler: get_looper,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/Looper;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Looper.java#getMainLooper, myLooper, getThread
            MethodSpec {
                name: "getMainLooper",
                proto: "()Landroid/os/Looper;",
                handler: main_looper,
            },
            MethodSpec {
                name: "myLooper",
                proto: "()Landroid/os/Looper;",
                handler: main_looper,
            },
            MethodSpec {
                name: "getThread",
                proto: "()Ljava/lang/Thread;",
                handler: get_thread,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/HandlerThread;",
        superclass: Some("Ljava/lang/Thread;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base HandlerThread.java#HandlerThread
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;)V",
                handler: handler_thread_noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;I)V",
                handler: handler_thread_noop_void,
            },
            // cite: frameworks-base HandlerThread.java#getLooper, start, quit, quitSafely, isAlive
            MethodSpec {
                name: "getLooper",
                proto: "()Landroid/os/Looper;",
                handler: handler_thread_looper,
            },
            MethodSpec {
                name: "start",
                proto: "()V",
                handler: handler_thread_noop_void,
            },
            MethodSpec {
                name: "run",
                proto: "()V",
                handler: handler_thread_noop_void,
            },
            MethodSpec {
                name: "quit",
                proto: "()V",
                handler: handler_thread_noop_void,
            },
            MethodSpec {
                name: "quitSafely",
                proto: "()V",
                handler: handler_thread_noop_void,
            },
            MethodSpec {
                name: "getThreadId",
                proto: "()I",
                handler: handler_thread_zero,
            },
            MethodSpec {
                name: "isAlive",
                proto: "()Z",
                handler: handler_thread_one,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/SystemClock;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SystemClock.java#elapsedRealtime, uptimeMillis
            MethodSpec {
                name: "elapsedRealtime",
                proto: "()J",
                handler: uptime_millis,
            },
            MethodSpec {
                name: "uptimeMillis",
                proto: "()J",
                handler: uptime_millis,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/os/ext/SdkExtensions;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "getExtensionVersion",
            proto: "(I)I",
            handler: return_zero,
        }],
    },
];

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .initialize_handler(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn create_async(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .create_async_handler(invocation)
        .map(DexExecutionResult::Value))
}

fn post(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .post_handler_runnable(invocation)
        .map(|()| DexExecutionResult::Int(1)))
}

fn post_delayed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .post_delayed_handler_runnable(invocation)
        .map(|()| DexExecutionResult::Int(1)))
}

fn post_at_front(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .post_handler_runnable_at_front(invocation)
        .map(|()| DexExecutionResult::Int(1)))
}

fn remove_callbacks(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .remove_handler_callbacks(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn obtain_message(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .handler_obtain_message(invocation)
        .map(DexExecutionResult::Value))
}

fn get_looper(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .handler_looper(invocation)
        .map(DexExecutionResult::Value))
}

fn main_looper(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/Looper;:main"),
    ))))
}

fn get_thread(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/lang/Thread;:main"),
    ))))
}

fn uptime_millis(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Long(
        call.program().main_thread_uptime_millis(),
    ))))
}

fn handler_thread_noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn handler_thread_looper(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: frameworks-base HandlerThread.java#getLooper
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/Looper;:main"),
    ))))
}

fn handler_thread_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn handler_thread_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}
