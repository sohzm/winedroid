use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE,
    ACC_PUBLIC,
};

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
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/os/Looper;Landroid/os/Handler$Callback;)V",
                handler: init_with_callback,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/os/Handler$Callback;)V",
                handler: init_with_callback,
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
            // cite: frameworks-base Handler.java#postAtTime
            MethodSpec {
                name: "postAtTime",
                proto: "(Ljava/lang/Runnable;Ljava/lang/Object;J)Z",
                handler: post_at_time,
            },
            MethodSpec {
                name: "postAtTime",
                proto: "(Ljava/lang/Runnable;J)Z",
                handler: post_at_time,
            },
            // cite: frameworks-base Handler.java#removeCallbacks
            MethodSpec {
                name: "removeCallbacks",
                proto: "(Ljava/lang/Runnable;)V",
                handler: remove_callbacks,
            },
            // cite: frameworks-base Handler.java#removeCallbacksAndMessages
            MethodSpec {
                name: "removeCallbacksAndMessages",
                proto: "(Ljava/lang/Object;)V",
                handler: noop_void,
            },
            // cite: frameworks-base Handler.java#obtainMessage, sendMessage, sendEmptyMessage, removeMessages
            MethodSpec {
                name: "obtainMessage",
                proto: "(I)Landroid/os/Message;",
                handler: obtain_message_what,
            },
            MethodSpec {
                name: "obtainMessage",
                proto: "(ILjava/lang/Object;)Landroid/os/Message;",
                handler: obtain_message,
            },
            MethodSpec {
                name: "sendMessage",
                proto: "(Landroid/os/Message;)Z",
                handler: send_message,
            },
            MethodSpec {
                name: "sendEmptyMessage",
                proto: "(I)Z",
                handler: send_empty_message,
            },
            MethodSpec {
                name: "removeMessages",
                proto: "(I)V",
                handler: remove_messages,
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
            // cite: frameworks-base Looper.java#myQueue
            MethodSpec {
                name: "myQueue",
                proto: "()Landroid/os/MessageQueue;",
                handler: my_queue,
            },
        ],
    },
    // cite: frameworks-base MessageQueue.java#MessageQueue, addIdleHandler, removeIdleHandler
    FrameworkClassSpec {
        descriptor: "Landroid/os/MessageQueue;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "addIdleHandler",
                proto: "(Landroid/os/MessageQueue$IdleHandler;)V",
                handler: message_queue_add_idle_handler,
            },
            MethodSpec {
                name: "removeIdleHandler",
                proto: "(Landroid/os/MessageQueue$IdleHandler;)V",
                handler: noop_void,
            },
        ],
    },
    // cite: frameworks-base MessageQueue.java#IdleHandler
    FrameworkClassSpec {
        descriptor: "Landroid/os/MessageQueue$IdleHandler;",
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
    // cite: frameworks-base HandlerThread.java#HandlerThread, getLooper, quit, quitSafely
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
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "start",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getLooper",
                proto: "()Landroid/os/Looper;",
                handler: main_looper,
            },
            MethodSpec {
                name: "quit",
                proto: "()Z",
                handler: return_one,
            },
            MethodSpec {
                name: "quitSafely",
                proto: "()Z",
                handler: return_one,
            },
            // cite: frameworks-base HandlerThread.java#getThreadId
            // cite: libcore Thread.java#setPriority
            MethodSpec {
                name: "getThreadId",
                proto: "()I",
                handler: return_one,
            },
            MethodSpec {
                name: "setPriority",
                proto: "(I)V",
                handler: noop_void,
            },
        ],
    },
    // cite: frameworks-base ConditionVariable.java#ConditionVariable, open, close, block
    FrameworkClassSpec {
        descriptor: "Landroid/os/ConditionVariable;",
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
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "open",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "block",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "block",
                proto: "(J)Z",
                handler: return_one,
            },
        ],
    },
    // cite: frameworks-base Messenger.java#Messenger
    FrameworkClassSpec {
        descriptor: "Landroid/os/Messenger;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "(Landroid/os/Handler;)V",
            handler: noop_void,
        }],
    },
    // cite: frameworks-base Message.java#Message, obtain, sendToTarget
    FrameworkClassSpec {
        descriptor: "Landroid/os/Message;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "obtain",
                proto: "(Landroid/os/Handler;ILjava/lang/Object;)Landroid/os/Message;",
                handler: message_obtain_handler_what_obj,
            },
            MethodSpec {
                name: "obtain",
                proto: "(Landroid/os/Handler;I)Landroid/os/Message;",
                handler: message_obtain_handler_what,
            },
            MethodSpec {
                name: "sendToTarget",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_handler(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn init_with_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first() else {
        return Ok(None);
    };
    let looper = if args.len() == 3 {
        args[1].clone()
    } else {
        DexValue::Reference(Rc::from("Landroid/os/Looper;:main"))
    };
    let key = call.value_identity_key(receiver);
    call.vm().set_handler_looper(key, looper);
    Ok(Some(DexExecutionResult::Void))
}

fn create_async(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .create_async_handler(invocation)
        .map(DexExecutionResult::Value))
}

fn post(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_handler_runnable(invocation)
        .map(|()| DexExecutionResult::Int(1)))
}

fn post_delayed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_delayed_handler_runnable(invocation)
        .map(|()| DexExecutionResult::Int(1)))
}

fn post_at_front(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_handler_runnable_at_front(invocation)
        .map(|()| DexExecutionResult::Int(1)))
}

// cite: frameworks-base Handler.java#postAtTime
fn post_at_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() < 3 {
        return Ok(None);
    }
    let handler_key = call.value_identity_key(&args[0]);
    let runnable = match &args[1] {
        DexValue::Object(_) | DexValue::Reference(_) => args[1].clone(),
        _ => return Ok(Some(DexExecutionResult::Int(0))),
    };
    call.vm()
        .vm_post_handler_runnable(handler_key, runnable, 0, false);
    Ok(Some(DexExecutionResult::Int(1)))
}

fn remove_callbacks(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .remove_handler_callbacks(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn obtain_message(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .handler_obtain_message(invocation)
        .map(DexExecutionResult::Value))
}

// cite: frameworks-base Handler.java#obtainMessage
fn obtain_message_what(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([handler, DexValue::Int(what)]) = call.args() else {
        return Ok(None);
    };
    let handler = handler.clone();
    let what = *what;
    let message = call.alloc_object("Landroid/os/Message;");
    call.write_field(
        &message,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/os/Message;".to_owned(),
            name: "what".to_owned(),
            type_descriptor: "I".to_owned(),
        },
        DexValue::Int(what),
    );
    call.write_field(
        &message,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/os/Message;".to_owned(),
            name: "target".to_owned(),
            type_descriptor: "Landroid/os/Handler;".to_owned(),
        },
        handler,
    );
    Ok(Some(DexExecutionResult::Value(message)))
}

// cite: frameworks-base Handler.java#sendMessage, dispatchMessage, handleMessage
fn send_message(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([handler, message]) = call.args() else {
        return Ok(None);
    };
    let handler = handler.clone();
    let message = message.clone();
    if let Some(handler_class) = call.value_class_descriptor(&handler).map(str::to_owned) {
        let method = crate::dex::DexMethodId {
            class_descriptor: handler_class.clone(),
            name: "handleMessage".to_owned(),
            proto: crate::dex::DexProto {
                shorty: "VL".to_owned(),
                return_type: "V".to_owned(),
                parameters: vec!["Landroid/os/Message;".to_owned()],
            },
        };
        if let Some(resolved) = call
            .vm()
            .resolve_exact_method_in_class_hierarchy(&handler_class, &method)?
        {
            let _ = call.vm().execute_method(
                None,
                &resolved,
                Some(&[handler, message]),
                call.depth() + 1,
            )?;
        }
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Handler.java#sendEmptyMessage
fn send_empty_message(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([handler, DexValue::Int(what)]) = call.args() else {
        return Ok(None);
    };
    let handler = handler.clone();
    let what = *what;
    let message = call.alloc_object("Landroid/os/Message;");
    call.write_field(
        &message,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/os/Message;".to_owned(),
            name: "what".to_owned(),
            type_descriptor: "I".to_owned(),
        },
        DexValue::Int(what),
    );
    if let Some(handler_class) = call.value_class_descriptor(&handler).map(str::to_owned) {
        let method = crate::dex::DexMethodId {
            class_descriptor: handler_class.clone(),
            name: "handleMessage".to_owned(),
            proto: crate::dex::DexProto {
                shorty: "VL".to_owned(),
                return_type: "V".to_owned(),
                parameters: vec!["Landroid/os/Message;".to_owned()],
            },
        };
        if let Some(resolved) = call
            .vm()
            .resolve_exact_method_in_class_hierarchy(&handler_class, &method)?
        {
            let _ = call.vm().execute_method(
                None,
                &resolved,
                Some(&[handler, message]),
                call.depth() + 1,
            )?;
        }
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Handler.java#removeMessages
fn remove_messages(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn get_looper(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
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
        call.vm().main_thread_uptime_millis(),
    ))))
}

// cite: frameworks-base Looper.java#myQueue
fn my_queue(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from("Landroid/os/MessageQueue;:main"),
    ))))
}

// cite: frameworks-base MessageQueue.java#addIdleHandler
fn message_queue_add_idle_handler(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([_queue, idle_handler]) = call.args() else {
        return Ok(None);
    };
    let idle_handler = idle_handler.clone();
    if let Some(class_descriptor) = crate::framework::helpers::value_class_descriptor(&idle_handler)
    {
        let method = crate::dex::DexMethodId {
            class_descriptor: class_descriptor.to_owned(),
            name: "queueIdle".to_owned(),
            proto: crate::dex::DexProto {
                shorty: "Z".to_owned(),
                return_type: "Z".to_owned(),
                parameters: Vec::new(),
            },
        };
        if let Ok(Some(resolved)) = call
            .vm()
            .resolve_exact_method_in_class_hierarchy(class_descriptor, &method)
        {
            for _ in 0..16 {
                match call.vm().execute_method(
                    None,
                    &resolved,
                    Some(std::slice::from_ref(&idle_handler)),
                    call.depth() + 1,
                )? {
                    DexExecutionResult::Int(1) | DexExecutionResult::Value(DexValue::Int(1)) => {}
                    DexExecutionResult::Throw(thrown) => {
                        return Ok(Some(DexExecutionResult::Throw(thrown)));
                    }
                    _ => break,
                }
            }
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base Message.java#obtain
fn message_obtain_handler_what_obj(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([target, DexValue::Int(what), obj]) = call.args() else {
        return Ok(None);
    };
    let (target, what, obj) = (target.clone(), *what, obj.clone());
    let message = call.alloc_object("Landroid/os/Message;");
    call.write_field(
        &message,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/os/Message;".to_owned(),
            name: "what".to_owned(),
            type_descriptor: "I".to_owned(),
        },
        DexValue::Int(what),
    );
    call.write_field(
        &message,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/os/Message;".to_owned(),
            name: "obj".to_owned(),
            type_descriptor: "Ljava/lang/Object;".to_owned(),
        },
        obj,
    );
    call.write_field(
        &message,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/os/Message;".to_owned(),
            name: "target".to_owned(),
            type_descriptor: "Landroid/os/Handler;".to_owned(),
        },
        target,
    );
    Ok(Some(DexExecutionResult::Value(message)))
}

// cite: frameworks-base Message.java#obtain
fn message_obtain_handler_what(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([target, DexValue::Int(what)]) = call.args() else {
        return Ok(None);
    };
    let (target, what) = (target.clone(), *what);
    let message = call.alloc_object("Landroid/os/Message;");
    call.write_field(
        &message,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/os/Message;".to_owned(),
            name: "what".to_owned(),
            type_descriptor: "I".to_owned(),
        },
        DexValue::Int(what),
    );
    call.write_field(
        &message,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/os/Message;".to_owned(),
            name: "target".to_owned(),
            type_descriptor: "Landroid/os/Handler;".to_owned(),
        },
        target,
    );
    Ok(Some(DexExecutionResult::Value(message)))
}
