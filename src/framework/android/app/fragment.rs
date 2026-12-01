use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_PUBLIC,
};

// cite: frameworks-base Fragment.java#Fragment
// cite: frameworks-base FragmentManager.java#FragmentManager
// cite: frameworks-base FragmentTransaction.java#FragmentTransaction
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/app/Fragment;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Fragment.java#Fragment
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base Fragment.java#getActivity, getContext
            MethodSpec {
                name: "getActivity",
                proto: "()Landroid/app/Activity;",
                handler: fragment_get_activity,
            },
            MethodSpec {
                name: "getContext",
                proto: "()Landroid/content/Context;",
                handler: fragment_get_activity,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/FragmentManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base FragmentManager.java#findFragmentByTag
            MethodSpec {
                name: "findFragmentByTag",
                proto: "(Ljava/lang/String;)Landroid/app/Fragment;",
                handler: return_null,
            },
            // cite: frameworks-base FragmentManager.java#beginTransaction
            MethodSpec {
                name: "beginTransaction",
                proto: "()Landroid/app/FragmentTransaction;",
                handler: begin_transaction,
            },
            // cite: frameworks-base FragmentManager.java#executePendingTransactions
            MethodSpec {
                name: "executePendingTransactions",
                proto: "()Z",
                handler: return_one,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/FragmentTransaction;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base FragmentTransaction.java#add
            MethodSpec {
                name: "add",
                proto:
                    "(Landroid/app/Fragment;Ljava/lang/String;)Landroid/app/FragmentTransaction;",
                handler: transaction_add,
            },
            // cite: frameworks-base FragmentTransaction.java#replace
            MethodSpec {
                name: "replace",
                proto: "(ILandroid/app/Fragment;)Landroid/app/FragmentTransaction;",
                handler: transaction_replace,
            },
            MethodSpec {
                name: "replace",
                proto:
                    "(ILandroid/app/Fragment;Ljava/lang/String;)Landroid/app/FragmentTransaction;",
                handler: transaction_replace,
            },
            // cite: frameworks-base FragmentTransaction.java#commit, commitAllowingStateLoss, commitNow, commitNowAllowingStateLoss
            MethodSpec {
                name: "commit",
                proto: "()I",
                handler: transaction_commit,
            },
            MethodSpec {
                name: "commitAllowingStateLoss",
                proto: "()I",
                handler: transaction_commit,
            },
            MethodSpec {
                name: "commitNow",
                proto: "()V",
                handler: transaction_commit_void,
            },
            MethodSpec {
                name: "commitNowAllowingStateLoss",
                proto: "()V",
                handler: transaction_commit_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

pub(crate) fn fragment_get_activity(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .vm()
        .active_activity_receiver()
        .map(DexExecutionResult::Value))
}

fn begin_transaction(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/app/FragmentTransaction;"),
    ))))
}

fn transaction_add(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/app/FragmentTransaction;"),
    ))))
}

pub(crate) fn transaction_replace(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if let Some(fragment) = args.get(2) {
        if matches!(fragment, DexValue::Object(_) | DexValue::Reference(_)) {
            call.app_mut().pending_fragment = Some(fragment.clone());
        }
    }
    Ok(args.first().cloned().map(DexExecutionResult::Value))
}

pub(crate) fn transaction_commit(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    call.vm().run_pending_fragment(call.depth())?;
    Ok(Some(DexExecutionResult::Int(0)))
}

pub(crate) fn transaction_commit_void(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    call.vm().run_pending_fragment(call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}
