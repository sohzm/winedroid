use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base AdapterView.java#AdapterView, OnItemClickListener, OnItemLongClickListener, OnItemSelectedListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/AdapterView;",
        superclass: Some("Landroid/view/ViewGroup;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AdapterView.java#AdapterView
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            // cite: frameworks-base AdapterView.java#setAdapter
            MethodSpec {
                name: "setAdapter",
                proto: "(Landroid/widget/ListAdapter;)V",
                handler: set_adapter,
            },
            // cite: frameworks-base AdapterView.java#getAdapter
            MethodSpec {
                name: "getAdapter",
                proto: "()Landroid/widget/Adapter;",
                handler: get_adapter,
            },
            MethodSpec {
                name: "getAdapter",
                proto: "()Landroid/widget/ListAdapter;",
                handler: get_adapter,
            },
            // cite: frameworks-base AdapterView.java#setOnItemClickListener
            MethodSpec {
                name: "setOnItemClickListener",
                proto: "(Landroid/widget/AdapterView$OnItemClickListener;)V",
                handler: set_on_item_click_listener,
            },
            // cite: frameworks-base AdapterView.java#getOnItemClickListener
            MethodSpec {
                name: "getOnItemClickListener",
                proto: "()Landroid/widget/AdapterView$OnItemClickListener;",
                handler: get_on_item_click_listener,
            },
            // cite: frameworks-base AdapterView.java#setOnItemLongClickListener
            MethodSpec {
                name: "setOnItemLongClickListener",
                proto: "(Landroid/widget/AdapterView$OnItemLongClickListener;)V",
                handler: set_on_item_long_click_listener,
            },
            // cite: frameworks-base AdapterView.java#setOnItemSelectedListener
            MethodSpec {
                name: "setOnItemSelectedListener",
                proto: "(Landroid/widget/AdapterView$OnItemSelectedListener;)V",
                handler: set_on_item_selected_listener,
            },
            // cite: frameworks-base AdapterView.java#getOnItemSelectedListener
            MethodSpec {
                name: "getOnItemSelectedListener",
                proto: "()Landroid/widget/AdapterView$OnItemSelectedListener;",
                handler: get_on_item_selected_listener,
            },
            // cite: frameworks-base AdapterView.java#setSelection
            MethodSpec {
                name: "setSelection",
                proto: "(I)V",
                handler: set_selection,
            },
            // cite: frameworks-base AdapterView.java#getSelectedItemPosition
            MethodSpec {
                name: "getSelectedItemPosition",
                proto: "()I",
                handler: get_selected_item_position,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/AdapterView$OnItemClickListener;",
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
        descriptor: "Landroid/widget/AdapterView$OnItemLongClickListener;",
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
        descriptor: "Landroid/widget/AdapterView$OnItemSelectedListener;",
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

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn set_adapter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_adapter_view_adapter(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_adapter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_adapter_view_adapter(invocation)
        .map(DexExecutionResult::Value))
}

fn set_on_item_click_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_adapter_view_item_click_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_on_item_click_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_adapter_view_item_click_listener(invocation)
        .map(DexExecutionResult::Value))
}

fn set_on_item_long_click_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_listener_field(
            invocation,
            "Landroid/widget/AdapterView;",
            "Landroid/widget/AdapterView$OnItemLongClickListener;",
            "onItemLongClickListener",
        )
        .map(|()| DexExecutionResult::Void))
}

fn set_on_item_selected_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_adapter_view_item_selected_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_on_item_selected_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_adapter_view_item_selected_listener(invocation)
        .map(DexExecutionResult::Value))
}

fn set_selection(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_adapter_view_selected_position(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_selected_item_position(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_adapter_view_selected_position(invocation)
        .map(DexExecutionResult::Int))
}
