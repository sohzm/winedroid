use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, InstanceFieldSpec, MethodSpec,
    ACC_ABSTRACT, ACC_PUBLIC,
};

// cite: frameworks-base Observable.java#Observable, mObservers, registerObserver, unregisterObserver
// cite: frameworks-base ContentObserver.java#ContentObserver
// cite: frameworks-base DataSetObserver.java#DataSetObserver, onChanged, onInvalidated
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/database/Observable;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[InstanceFieldSpec {
            name: "mObservers",
            type_descriptor: "Ljava/util/ArrayList;",
            default: default_observers_field,
            writable: false,
        }],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "registerObserver",
                proto: "(Ljava/lang/Object;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unregisterObserver",
                proto: "(Ljava/lang/Object;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/ContentObserver;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "(Landroid/os/Handler;)V",
            handler: content_observer_init,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/DataSetObserver;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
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
                name: "onChanged",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onInvalidated",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn default_observers_field(_: &FrameworkFieldContext<'_>, _: &DexValue) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/database/Observable;.mObservers:Ljava/util/ArrayList;",
    )))
}

fn noop_void(_: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn content_observer_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_initialize_content_observer(invocation)
        .map(|()| DexExecutionResult::Void))
}
