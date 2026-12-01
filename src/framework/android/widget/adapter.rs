use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base Adapter.java#Adapter
// cite: frameworks-base ListAdapter.java#ListAdapter
// cite: frameworks-base SpinnerAdapter.java#SpinnerAdapter
// cite: frameworks-base BaseAdapter.java#BaseAdapter
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/Adapter;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Adapter.java#getItemViewType
            MethodSpec {
                name: "getItemViewType",
                proto: "(I)I",
                handler: return_zero,
            },
            // cite: frameworks-base Adapter.java#getViewTypeCount
            MethodSpec {
                name: "getViewTypeCount",
                proto: "()I",
                handler: return_one,
            },
            // cite: frameworks-base BaseAdapter.java#notifyDataSetChanged
            MethodSpec {
                name: "notifyDataSetChanged",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base BaseAdapter.java#notifyDataSetInvalidated
            MethodSpec {
                name: "notifyDataSetInvalidated",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base Adapter.java#registerDataSetObserver
            MethodSpec {
                name: "registerDataSetObserver",
                proto: "(Landroid/database/DataSetObserver;)V",
                handler: data_set_observer,
            },
            // cite: frameworks-base Adapter.java#unregisterDataSetObserver
            MethodSpec {
                name: "unregisterDataSetObserver",
                proto: "(Landroid/database/DataSetObserver;)V",
                handler: data_set_observer,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/ListAdapter;",
        superclass: None,
        interfaces: &["Landroid/widget/Adapter;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Adapter.java#registerDataSetObserver
            MethodSpec {
                name: "registerDataSetObserver",
                proto: "(Landroid/database/DataSetObserver;)V",
                handler: data_set_observer,
            },
            // cite: frameworks-base Adapter.java#unregisterDataSetObserver
            MethodSpec {
                name: "unregisterDataSetObserver",
                proto: "(Landroid/database/DataSetObserver;)V",
                handler: data_set_observer,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/SpinnerAdapter;",
        superclass: None,
        interfaces: &["Landroid/widget/Adapter;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/BaseAdapter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Landroid/widget/ListAdapter;",
            "Landroid/widget/SpinnerAdapter;",
        ],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base BaseAdapter.java#BaseAdapter
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base BaseAdapter.java#getItemViewType
            MethodSpec {
                name: "getItemViewType",
                proto: "(I)I",
                handler: return_zero,
            },
            // cite: frameworks-base BaseAdapter.java#getViewTypeCount
            MethodSpec {
                name: "getViewTypeCount",
                proto: "()I",
                handler: return_one,
            },
            // cite: frameworks-base BaseAdapter.java#hasStableIds
            MethodSpec {
                name: "hasStableIds",
                proto: "()Z",
                handler: return_zero,
            },
            // cite: frameworks-base BaseAdapter.java#notifyDataSetChanged
            MethodSpec {
                name: "notifyDataSetChanged",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base BaseAdapter.java#notifyDataSetInvalidated
            MethodSpec {
                name: "notifyDataSetInvalidated",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base BaseAdapter.java#registerDataSetObserver
            MethodSpec {
                name: "registerDataSetObserver",
                proto: "(Landroid/database/DataSetObserver;)V",
                handler: data_set_observer,
            },
            // cite: frameworks-base BaseAdapter.java#unregisterDataSetObserver
            MethodSpec {
                name: "unregisterDataSetObserver",
                proto: "(Landroid/database/DataSetObserver;)V",
                handler: data_set_observer,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn data_set_observer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_adapter_data_set_observer(invocation, call.method().name.as_str())
        .map(|()| DexExecutionResult::Void))
}
