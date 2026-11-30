use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore Executor.java#Executor
// cite: libcore ExecutorService.java#ExecutorService
// cite: libcore Executors.java#Executors
// cite: libcore Future.java#Future
// cite: libcore RunnableFuture.java#RunnableFuture
// cite: libcore FutureTask.java#FutureTask
// cite: libcore ExecutionException.java#ExecutionException
// cite: libcore CancellationException.java#CancellationException
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Executor;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base HandlerExecutor.java#execute
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_post,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ExecutorService;",
        superclass: None,
        interfaces: &["Ljava/util/concurrent/Executor;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ThreadPoolExecutor.java#execute
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            // cite: libcore ExecutorService.java#submit
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_submit,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_submit,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Future;",
                handler: executor_submit,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ScheduledExecutorService;",
        superclass: None,
        interfaces: &["Ljava/util/concurrent/ExecutorService;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            // cite: libcore ExecutorService.java#submit
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_submit,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_submit,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Future;",
                handler: executor_submit,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Executors;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Executors.java#newFixedThreadPool, newCachedThreadPool, newSingleThreadExecutor, newSingleThreadScheduledExecutor
            MethodSpec {
                name: "newFixedThreadPool",
                proto: "(I)Ljava/util/concurrent/ExecutorService;",
                handler: new_fixed_thread_pool,
            },
            MethodSpec {
                name: "newFixedThreadPool",
                proto: "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;",
                handler: new_fixed_thread_pool,
            },
            MethodSpec {
                name: "newCachedThreadPool",
                proto: "()Ljava/util/concurrent/ExecutorService;",
                handler: new_cached_thread_pool,
            },
            MethodSpec {
                name: "newCachedThreadPool",
                proto: "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;",
                handler: new_cached_thread_pool,
            },
            MethodSpec {
                name: "newSingleThreadExecutor",
                proto: "()Ljava/util/concurrent/ExecutorService;",
                handler: new_single_thread_executor,
            },
            MethodSpec {
                name: "newSingleThreadExecutor",
                proto: "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;",
                handler: new_single_thread_executor,
            },
            MethodSpec {
                name: "newSingleThreadScheduledExecutor",
                proto: "()Ljava/util/concurrent/ScheduledExecutorService;",
                handler: new_single_thread_scheduled_executor,
            },
            MethodSpec {
                name: "newSingleThreadScheduledExecutor",
                proto: "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ScheduledExecutorService;",
                handler: new_single_thread_scheduled_executor,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Future;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Future.java#get
            MethodSpec {
                name: "get",
                proto: "()Ljava/lang/Object;",
                handler: future_get,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/RunnableFuture;",
        superclass: None,
        interfaces: &["Ljava/lang/Runnable;", "Ljava/util/concurrent/Future;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/FutureTask;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/RunnableFuture;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore FutureTask.java#FutureTask, cancel, isCancelled, isDone, get
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/util/concurrent/Callable;)V",
                handler: future_task_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/Runnable;Ljava/lang/Object;)V",
                handler: future_task_init_runnable,
            },
            MethodSpec {
                name: "cancel",
                proto: "(Z)Z",
                handler: future_task_cancel,
            },
            MethodSpec {
                name: "isCancelled",
                proto: "()Z",
                handler: future_task_is_cancelled,
            },
            MethodSpec {
                name: "isDone",
                proto: "()Z",
                handler: future_task_is_done,
            },
            MethodSpec {
                name: "get",
                proto: "()Ljava/lang/Object;",
                handler: future_task_get,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/AbstractExecutorService;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/ExecutorService;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ThreadPoolExecutor;",
        superclass: Some("Ljava/util/concurrent/AbstractExecutorService;"),
        interfaces: &["Ljava/util/concurrent/ExecutorService;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ThreadPoolExecutor.java#ThreadPoolExecutor
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;)V",
                handler: thread_pool_constructor,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;)V",
                handler: thread_pool_constructor,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/RejectedExecutionHandler;)V",
                handler: thread_pool_constructor,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;Ljava/util/concurrent/RejectedExecutionHandler;)V",
                handler: thread_pool_constructor,
            },
            // cite: libcore ThreadPoolExecutor.java#execute, shutdown, shutdownNow
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            MethodSpec {
                name: "shutdown",
                proto: "()V",
                handler: thread_pool_shutdown,
            },
            MethodSpec {
                name: "shutdownNow",
                proto: "()Ljava/util/List;",
                handler: thread_pool_empty_list,
            },
            MethodSpec {
                name: "isShutdown",
                proto: "()Z",
                handler: thread_pool_zero,
            },
            MethodSpec {
                name: "isTerminated",
                proto: "()Z",
                handler: thread_pool_one,
            },
            MethodSpec {
                name: "awaitTermination",
                proto: "(JLjava/util/concurrent/TimeUnit;)Z",
                handler: thread_pool_one,
            },
            MethodSpec {
                name: "getActiveCount",
                proto: "()I",
                handler: thread_pool_zero,
            },
            MethodSpec {
                name: "getPoolSize",
                proto: "()I",
                handler: thread_pool_zero,
            },
            MethodSpec {
                name: "getCorePoolSize",
                proto: "()I",
                handler: thread_pool_zero,
            },
            MethodSpec {
                name: "getQueue",
                proto: "()Ljava/util/concurrent/BlockingQueue;",
                handler: thread_pool_queue,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ThreadFactory;",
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
        descriptor: "Ljava/util/concurrent/RejectedExecutionHandler;",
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
        descriptor: "Ljava/util/concurrent/ExecutionException;",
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
        descriptor: "Ljava/util/concurrent/CancellationException;",
        superclass: Some("Ljava/lang/IllegalStateException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS,
    },
];

fn executor_post(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().executor_execute(invocation).is_some() {
        return Ok(Some(DexExecutionResult::Void));
    }
    Ok(call
        .program()
        .post_handler_runnable(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn executor_service_execute(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .executor_execute(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn executor_submit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .executor_submit(invocation)
        .map(DexExecutionResult::Value))
}

fn new_fixed_thread_pool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.is_empty() || args.len() > 2 {
        return Ok(None);
    }
    let DexValue::Int(thread_count) = args[0] else {
        return Ok(None);
    };
    if thread_count <= 0 {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Ljava/util/concurrent/ExecutorService;.fixed/{thread_count}"
        )),
    ))))
}

fn new_cached_thread_pool(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ExecutorService;.cached"),
    ))))
}

fn new_single_thread_executor(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ExecutorService;.single"),
    ))))
}

fn new_single_thread_scheduled_executor(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ScheduledExecutorService;.single"),
    ))))
}

fn future_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if let Some(value) = call.program().future_completed_value(invocation) {
            return Ok(Some(DexExecutionResult::Value(value)));
        }
    }
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    let DexValue::Reference(reference) = &args[0] else {
        return Ok(None);
    };
    let Some(tag) = reference
        .strip_prefix("Lcom/google/common/util/concurrent/ListenableFuture;:workInfosByTag:")
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Ljava/util/List;:workInfosByTag:{tag}:empty")),
    ))))
}

fn future_task_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .future_task_init(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn future_task_init_runnable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .future_task_init_runnable(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn future_task_cancel(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .future_task_cancel(invocation)
        .map(DexExecutionResult::Int))
}

fn future_task_is_cancelled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .future_task_is_cancelled(invocation)
        .map(DexExecutionResult::Int))
}

fn future_task_is_done(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .future_task_is_done(invocation)
        .map(DexExecutionResult::Int))
}

fn future_task_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(Some(
        call.program().future_task_get(invocation, call.depth())?,
    ))
}

fn thread_pool_shutdown(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ThreadPoolExecutor.java#shutdown
    Ok(Some(DexExecutionResult::Void))
}

fn thread_pool_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn thread_pool_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn thread_pool_constructor(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ThreadPoolExecutor.java#ThreadPoolExecutor
    Ok(Some(DexExecutionResult::Void))
}

fn thread_pool_empty_list(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ThreadPoolExecutor.java#shutdownNow
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/Collections$EmptyList;:thread-pool"),
    ))))
}

fn thread_pool_queue(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ThreadPoolExecutor.java#getQueue
    let queue = call
        .program()
        .allocate_object("Ljava/util/concurrent/LinkedBlockingQueue;".to_owned());
    Ok(Some(DexExecutionResult::Value(queue)))
}
