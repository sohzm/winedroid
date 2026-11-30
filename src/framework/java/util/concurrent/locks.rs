use crate::dex_interpreter::{DexExecutionResult, DexParkedExecution, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore ReentrantReadWriteLock.java#ReentrantReadWriteLock, ReadLock, WriteLock, readLock, writeLock
// cite: libcore Lock.java#Lock
// cite: libcore ReentrantLock.java#ReentrantLock
// cite: libcore LockSupport.java#LockSupport
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/locks/Lock;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Lock.java#lock, unlock, tryLock
            MethodSpec {
                name: "lock",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unlock",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "tryLock",
                proto: "()Z",
                handler: return_one,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/locks/ReentrantLock;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/io/Serializable;",
            "Ljava/util/concurrent/locks/Lock;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ReentrantLock.java#ReentrantLock, lock, unlock, tryLock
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
                name: "lock",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unlock",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "tryLock",
                proto: "()Z",
                handler: return_one,
            },
            // cite: libcore ReentrantLock.java#newCondition
            MethodSpec {
                name: "newCondition",
                proto: "()Ljava/util/concurrent/locks/Condition;",
                handler: new_condition,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/locks/ReentrantReadWriteLock;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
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
                name: "readLock",
                proto: "()Ljava/util/concurrent/locks/ReentrantReadWriteLock$ReadLock;",
                handler: read_lock,
            },
            MethodSpec {
                name: "writeLock",
                proto: "()Ljava/util/concurrent/locks/ReentrantReadWriteLock$WriteLock;",
                handler: write_lock,
            },
            MethodSpec {
                name: "isFair",
                proto: "()Z",
                handler: return_one,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/locks/ReentrantReadWriteLock$ReadLock;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/locks/Lock;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "lock",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unlock",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "tryLock",
                proto: "()Z",
                handler: return_one,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/locks/ReentrantReadWriteLock$WriteLock;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/locks/Lock;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "lock",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unlock",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "tryLock",
                proto: "()Z",
                handler: return_one,
            },
            // cite: libcore ReentrantReadWriteLock.java#WriteLock.newCondition
            MethodSpec {
                name: "newCondition",
                proto: "()Ljava/util/concurrent/locks/Condition;",
                handler: new_condition,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/locks/Condition;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Condition.java#await, awaitUninterruptibly
            MethodSpec {
                name: "await",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "awaitUninterruptibly",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "awaitNanos",
                proto: "(J)J",
                handler: return_zero,
            },
            MethodSpec {
                name: "await",
                proto: "(JLjava/util/concurrent/TimeUnit;)Z",
                handler: return_one,
            },
            MethodSpec {
                name: "awaitUntil",
                proto: "(Ljava/util/Date;)Z",
                handler: return_one,
            },
            // cite: libcore Condition.java#signal, signalAll
            MethodSpec {
                name: "signal",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "signalAll",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/locks/LockSupport;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore LockSupport.java#parkNanos, unpark
            MethodSpec {
                name: "parkNanos",
                proto: "(J)V",
                handler: park_nanos,
            },
            MethodSpec {
                name: "parkNanos",
                proto: "(Ljava/lang/Object;J)V",
                handler: park_nanos_with_blocker,
            },
            MethodSpec {
                name: "unpark",
                proto: "(Ljava/lang/Thread;)V",
                handler: unpark,
            },
        ],
    },
];

fn read_lock(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(call.alloc_object(
        "Ljava/util/concurrent/locks/ReentrantReadWriteLock$ReadLock;",
    ))))
}

fn write_lock(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(call.alloc_object(
        "Ljava/util/concurrent/locks/ReentrantReadWriteLock$WriteLock;",
    ))))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn park_nanos(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Long(nanos) = args[0] else {
        return Ok(None);
    };
    let DexValue::Long(high_slot) = args[1] else {
        return Ok(None);
    };
    if nanos != high_slot {
        return Ok(None);
    }
    if nanos <= 0 {
        return Ok(Some(DexExecutionResult::Void));
    }
    Ok(Some(DexExecutionResult::Parked(
        DexParkedExecution::with_park_timeout(nanos),
    )))
}

fn park_nanos_with_blocker(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 {
        return Ok(None);
    }
    if !(matches!(args[0], DexValue::Null | DexValue::Int(0))
        || call.value_is_object_like(&args[0]))
    {
        return Ok(None);
    }
    let DexValue::Long(nanos) = args[1] else {
        return Ok(None);
    };
    let DexValue::Long(high_slot) = args[2] else {
        return Ok(None);
    };
    if nanos != high_slot {
        return Ok(None);
    }
    if nanos <= 0 {
        return Ok(Some(DexExecutionResult::Void));
    }
    Ok(Some(DexExecutionResult::Parked(
        DexParkedExecution::with_park_timeout(nanos),
    )))
}

fn unpark(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .lock_support_unpark(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn new_condition(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ConditionObject.java#newCondition
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from("Ljava/util/concurrent/locks/Condition;:lock"),
    ))))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}
