use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_PUBLIC,
};

// cite: androidx RecyclerView.java#RecyclerView, LayoutManager, ItemDecoration
// cite: androidx LinearLayoutManager.java#LinearLayoutManager
// cite: androidx ItemTouchHelper.java#ItemTouchHelper
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroidx/recyclerview/widget/RecyclerView;",
        superclass: Some("Landroid/view/ViewGroup;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: androidx RecyclerView.java#setLayoutManager, addItemDecoration, setAdapter, scrollToPosition, stopScroll
            MethodSpec {
                name: "setLayoutManager",
                proto: "(Landroidx/recyclerview/widget/RecyclerView$LayoutManager;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "addItemDecoration",
                proto: "(Landroidx/recyclerview/widget/RecyclerView$ItemDecoration;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "addItemDecoration",
                proto: "(Landroidx/recyclerview/widget/RecyclerView$ItemDecoration;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setAdapter",
                proto: "(Landroidx/recyclerview/widget/RecyclerView$Adapter;)V",
                handler: set_adapter,
            },
            MethodSpec {
                name: "scrollToPosition",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "stopScroll",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroidx/recyclerview/widget/RecyclerView$LayoutManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroidx/recyclerview/widget/RecyclerView$ItemDecoration;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroidx/recyclerview/widget/LinearLayoutManager;",
        superclass: Some("Landroidx/recyclerview/widget/RecyclerView$LayoutManager;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: androidx LinearLayoutManager.java#LinearLayoutManager
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;IZ)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroidx/recyclerview/widget/ItemTouchHelper;",
        superclass: Some("Landroidx/recyclerview/widget/RecyclerView$ItemDecoration;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: androidx ItemTouchHelper.java#attachToRecyclerView
            MethodSpec {
                name: "attachToRecyclerView",
                proto: "(Landroidx/recyclerview/widget/RecyclerView;)V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn set_adapter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call.vm().recycler_view_set_adapter(invocation).is_none() {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}
