use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore ThreadLocal.java#ThreadLocal
// cite: libcore Iterable.java#Iterable
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/lang/ThreadLocal;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: void_noop,
            },
            MethodSpec {
                name: "get",
                proto: "()Ljava/lang/Object;",
                handler: thread_local_get,
            },
            MethodSpec {
                name: "set",
                proto: "(Ljava/lang/Object;)V",
                handler: thread_local_set,
            },
            MethodSpec {
                name: "remove",
                proto: "()V",
                handler: thread_local_remove,
            },
        ],
    },
    // cite: libcore InheritableThreadLocal.java#InheritableThreadLocal
    FrameworkClassSpec {
        descriptor: "Ljava/lang/InheritableThreadLocal;",
        superclass: Some("Ljava/lang/ThreadLocal;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: void_noop,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Iterable;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "iterator",
            proto: "()Ljava/util/Iterator;",
            handler: iterable_iterator,
        }],
    },
];

fn void_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn thread_local_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ThreadLocal.java#get
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_thread_local_value(invocation)
        .map(DexExecutionResult::Value))
}

fn thread_local_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ThreadLocal.java#set
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().write_thread_local_value(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn thread_local_remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ThreadLocal.java#remove
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().remove_thread_local_value(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn iterable_iterator(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore AbstractList.java#iterator, Itr
    let Some(invocation) = call.invocation() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Reference(
            std::rc::Rc::from("Ljava/util/Iterator;.empty"),
        ))));
    };
    Ok(call
        .vm()
        .collection_iterator(&invocation.arguments[0])
        .or_else(|| call.vm().abstract_list_snapshot_iterator(invocation))
        .map(DexExecutionResult::Value))
}
