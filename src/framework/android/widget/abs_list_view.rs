use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base AbsListView.java#AbsListView, OnScrollListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/AbsListView;",
        superclass: Some("Landroid/widget/AdapterView;"),
        interfaces: &["Landroid/text/TextWatcher;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AbsListView.java#AbsListView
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
            // cite: frameworks-base AbsListView.java#setCacheColorHint
            MethodSpec {
                name: "setCacheColorHint",
                proto: "(I)V",
                handler: set_cache_color_hint,
            },
            // cite: frameworks-base AbsListView.java#getCacheColorHint
            MethodSpec {
                name: "getCacheColorHint",
                proto: "()I",
                handler: get_cache_color_hint,
            },
            // cite: frameworks-base AbsListView.java#setOnScrollListener
            MethodSpec {
                name: "setOnScrollListener",
                proto: "(Landroid/widget/AbsListView$OnScrollListener;)V",
                handler: set_on_scroll_listener,
            },
            // cite: frameworks-base AbsListView.java#getListPaddingLeft, getListPaddingTop, getListPaddingRight, getListPaddingBottom
            MethodSpec {
                name: "getListPaddingLeft",
                proto: "()I",
                handler: return_zero,
            },
            MethodSpec {
                name: "getListPaddingTop",
                proto: "()I",
                handler: return_zero,
            },
            MethodSpec {
                name: "getListPaddingRight",
                proto: "()I",
                handler: return_zero,
            },
            MethodSpec {
                name: "getListPaddingBottom",
                proto: "()I",
                handler: return_zero,
            },
            // cite: frameworks-base AbsListView.java#setAdapter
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
            // cite: frameworks-base View.java#isInTouchMode
            MethodSpec {
                name: "isInTouchMode",
                proto: "()Z",
                handler: return_zero,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/AbsListView$OnScrollListener;",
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

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn set_cache_color_hint(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_abs_list_view_cache_color_hint(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_cache_color_hint(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_abs_list_view_cache_color_hint(invocation)
        .map(DexExecutionResult::Int))
}

fn set_on_scroll_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_abs_list_view_scroll_listener(invocation)
        .map(|()| DexExecutionResult::Void))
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
