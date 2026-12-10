use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base Context.java#CONNECTIVITY_SERVICE
// cite: frameworks-base ConnectivityManager.java#NetworkCallback
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/net/ConnectivityManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getActiveNetworkInfo",
                proto: "()Landroid/net/NetworkInfo;",
                handler: return_null,
            },
            MethodSpec {
                name: "getActiveNetwork",
                proto: "()Landroid/net/Network;",
                handler: return_null,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/net/ConnectivityManager$NetworkCallback;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: return_void,
        }],
    },
];

fn return_null(_: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn return_void(_: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}
