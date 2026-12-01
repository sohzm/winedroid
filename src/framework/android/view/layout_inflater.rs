use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base LayoutInflater.java#LayoutInflater, Factory, Factory2, Filter
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/LayoutInflater;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base LayoutInflater.java#from
            MethodSpec {
                name: "from",
                proto: "(Landroid/content/Context;)Landroid/view/LayoutInflater;",
                handler: bootstrap_inflater,
            },
            // cite: frameworks-base LayoutInflater.java#getFactory
            MethodSpec {
                name: "getFactory",
                proto: "()Landroid/view/LayoutInflater$Factory;",
                handler: get_factory,
            },
            // cite: frameworks-base LayoutInflater.java#cloneInContext
            MethodSpec {
                name: "cloneInContext",
                proto: "(Landroid/content/Context;)Landroid/view/LayoutInflater;",
                handler: bootstrap_inflater,
            },
            // cite: frameworks-base LayoutInflater.java#setFactory2
            MethodSpec {
                name: "setFactory2",
                proto: "(Landroid/view/LayoutInflater$Factory2;)V",
                handler: noop_void,
            },
            // cite: frameworks-base LayoutInflater.java#inflate
            MethodSpec {
                name: "inflate",
                proto: "(ILandroid/view/ViewGroup;Z)Landroid/view/View;",
                handler: inflate_with_attach,
            },
            // cite: frameworks-base LayoutInflater.java#inflate
            MethodSpec {
                name: "inflate",
                proto: "(ILandroid/view/ViewGroup;)Landroid/view/View;",
                handler: inflate_without_attach,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/LayoutInflater$Factory;",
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
        descriptor: "Landroid/view/LayoutInflater$Factory2;",
        superclass: None,
        interfaces: &["Landroid/view/LayoutInflater$Factory;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/LayoutInflater$Filter;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn bootstrap_inflater(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/view/LayoutInflater;.bootstrap"),
    ))))
}

fn get_factory(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn inflate_with_attach(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let value = call
        .vm()
        .layout_inflater_inflate_and_finish(invocation, 4, call.depth())?;
    Ok(Some(DexExecutionResult::Value(value)))
}

fn inflate_without_attach(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let value = call
        .vm()
        .layout_inflater_inflate_and_finish(invocation, 3, call.depth())?;
    Ok(Some(DexExecutionResult::Value(value)))
}
