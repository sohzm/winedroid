use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Lcom/google/android/material/tabs/TabLayout;",
        superclass: Some("Landroid/widget/HorizontalScrollView;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "removeAllTabs",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "newTab",
                proto: "()Lcom/google/android/material/tabs/TabLayout$Tab;",
                handler: new_tab,
            },
            MethodSpec {
                name: "addTab",
                proto: "(Lcom/google/android/material/tabs/TabLayout$Tab;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "addTab",
                proto: "(Lcom/google/android/material/tabs/TabLayout$Tab;Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "addTab",
                proto: "(Lcom/google/android/material/tabs/TabLayout$Tab;IZ)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getTabCount",
                proto: "()I",
                handler: return_zero,
            },
            MethodSpec {
                name: "getSelectedTabPosition",
                proto: "()I",
                handler: return_neg_one,
            },
            MethodSpec {
                name: "setScrollPosition",
                proto: "(IFZ)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setScrollPosition",
                proto: "(IFZZ)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setScrollPosition",
                proto: "(IFZZZ)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Lcom/google/android/material/tabs/TabLayout$Tab;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "setContentDescription",
                proto: "(Ljava/lang/CharSequence;)Lcom/google/android/material/tabs/TabLayout$Tab;",
                handler: return_self,
            },
            MethodSpec {
                name: "setContentDescription",
                proto: "(I)Lcom/google/android/material/tabs/TabLayout$Tab;",
                handler: return_self,
            },
            MethodSpec {
                name: "setText",
                proto: "(Ljava/lang/CharSequence;)Lcom/google/android/material/tabs/TabLayout$Tab;",
                handler: return_self,
            },
            MethodSpec {
                name: "setText",
                proto: "(I)Lcom/google/android/material/tabs/TabLayout$Tab;",
                handler: return_self,
            },
            MethodSpec {
                name: "setIcon",
                proto: "(Landroid/graphics/drawable/Drawable;)Lcom/google/android/material/tabs/TabLayout$Tab;",
                handler: return_self,
            },
            MethodSpec {
                name: "setIcon",
                proto: "(I)Lcom/google/android/material/tabs/TabLayout$Tab;",
                handler: return_self,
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

fn return_neg_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(-1)))
}

fn return_self(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call.arg(0).cloned().map(DexExecutionResult::Value))
}

fn new_tab(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().tab_layout_new_tab(),
    )))
}
