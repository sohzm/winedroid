use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base WebViewClient.java#WebViewClient
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/webkit/WebViewClient;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base WebViewClient.java#WebViewClient
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#shouldOverrideUrlLoading
        MethodSpec {
            name: "shouldOverrideUrlLoading",
            proto: "(Landroid/webkit/WebView;Landroid/webkit/WebResourceRequest;)Z",
            handler: default_false,
        },
        MethodSpec {
            name: "shouldOverrideUrlLoading",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;)Z",
            handler: default_false,
        },
        // cite: frameworks-base WebViewClient.java#shouldInterceptRequest
        MethodSpec {
            name: "shouldInterceptRequest",
            proto: "(Landroid/webkit/WebView;Landroid/webkit/WebResourceRequest;)Landroid/webkit/WebResourceResponse;",
            handler: default_null,
        },
        MethodSpec {
            name: "shouldInterceptRequest",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;)Landroid/webkit/WebResourceResponse;",
            handler: default_null,
        },
        // cite: frameworks-base WebViewClient.java#onPageStarted
        MethodSpec {
            name: "onPageStarted",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;Landroid/graphics/Bitmap;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#onPageFinished
        MethodSpec {
            name: "onPageFinished",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#onPageCommitVisible
        MethodSpec {
            name: "onPageCommitVisible",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#onLoadResource
        MethodSpec {
            name: "onLoadResource",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#onTooManyRedirects
        MethodSpec {
            name: "onTooManyRedirects",
            proto: "(Landroid/webkit/WebView;Landroid/os/Message;Landroid/os/Message;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#onFormResubmission
        MethodSpec {
            name: "onFormResubmission",
            proto: "(Landroid/webkit/WebView;Landroid/os/Message;Landroid/os/Message;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#doUpdateVisitedHistory
        MethodSpec {
            name: "doUpdateVisitedHistory",
            proto: "(Landroid/webkit/WebView;Ljava/lang/String;Z)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#onReceivedError
        MethodSpec {
            name: "onReceivedError",
            proto: "(Landroid/webkit/WebView;ILjava/lang/String;Ljava/lang/String;)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "onReceivedError",
            proto: "(Landroid/webkit/WebView;Landroid/webkit/WebResourceRequest;Landroid/webkit/WebResourceError;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#onReceivedHttpError
        MethodSpec {
            name: "onReceivedHttpError",
            proto: "(Landroid/webkit/WebView;Landroid/webkit/WebResourceRequest;Landroid/webkit/WebResourceResponse;)V",
            handler: noop_void,
        },
        // cite: frameworks-base WebViewClient.java#onScaleChanged
        MethodSpec {
            name: "onScaleChanged",
            proto: "(Landroid/webkit/WebView;FF)V",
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

fn default_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}
