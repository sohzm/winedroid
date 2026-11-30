use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base WebChromeClient.java#WebChromeClient
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/webkit/WebChromeClient;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base WebChromeClient.java#WebChromeClient
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base WebChromeClient.java#onProgressChanged
        MethodSpec {
            name: "onProgressChanged",
            proto: "(Landroid/webkit/WebView;I)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebChromeClient.java#onReceivedTitle
        MethodSpec {
            name: "onReceivedTitle",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebChromeClient.java#onReceivedIcon
        MethodSpec {
            name: "onReceivedIcon",
            proto: "(Landroid/webkit/WebView;Landroid/graphics/Bitmap;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebChromeClient.java#onJsAlert
        MethodSpec {
            name: "onJsAlert",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;Ljava/lang/String;Landroid/webkit/JsResult;)Z",
            handler: default_false,
        },
        // cite: frameworks-base WebChromeClient.java#onJsConfirm
        MethodSpec {
            name: "onJsConfirm",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;Ljava/lang/String;Landroid/webkit/JsResult;)Z",
            handler: default_false,
        },
        // cite: frameworks-base WebChromeClient.java#onJsPrompt
        MethodSpec {
            name: "onJsPrompt",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Landroid/webkit/JsPromptResult;)Z",
            handler: default_false,
        },
        // cite: frameworks-base WebChromeClient.java#onCreateWindow
        MethodSpec {
            name: "onCreateWindow",
            proto: "(Landroid/webkit/WebView;ZZLandroid/os/Message;)Z",
            handler: default_false,
        },
        // cite: frameworks-base WebChromeClient.java#onCloseWindow
        MethodSpec {
            name: "onCloseWindow",
            proto: "(Landroid/webkit/WebView;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebChromeClient.java#onRequestFocus
        MethodSpec {
            name: "onRequestFocus",
            proto: "(Landroid/webkit/WebView;)V",
            handler: noop_void,
        },
    ],
}];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn default_false(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}
