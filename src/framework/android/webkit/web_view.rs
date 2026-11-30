use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base WebView.java#WebView
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/webkit/WebView;",
    superclass: Some("Landroid/widget/AbsoluteLayout;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base WebView.java#WebView
        MethodSpec {
            name: "<init>",
            proto: "(Landroid/content/Context;)V",
            handler: init,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
            handler: init,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
            handler: init,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
            handler: init,
        },
        // cite: frameworks-base WebView.java#loadUrl
        MethodSpec {
            name: "loadUrl",
            proto: "(Ljava/lang/String;)V",
            handler: load_url,
        },
        MethodSpec {
            name: "loadUrl",
            proto: "(Ljava/lang/String;Ljava/util/Map;)V",
            handler: load_url,
        },
        // cite: frameworks-base WebView.java#loadData
        MethodSpec {
            name: "loadData",
            proto: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
            handler: load_data,
        },
        // cite: frameworks-base WebView.java#loadDataWithBaseURL
        MethodSpec {
            name: "loadDataWithBaseURL",
            proto: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
            handler: load_data_with_base_url,
        },
        // cite: frameworks-base WebView.java#reload
        MethodSpec {
            name: "reload",
            proto: "()V",
            handler: reload,
        },
        // cite: frameworks-base WebView.java#stopLoading
        MethodSpec {
            name: "stopLoading",
            proto: "()V",
            handler: stop_loading,
        },
        // cite: frameworks-base WebView.java#getUrl
        MethodSpec {
            name: "getUrl",
            proto: "()Ljava/lang/String;",
            handler: get_url,
        },
        // cite: frameworks-base WebView.java#getOriginalUrl
        MethodSpec {
            name: "getOriginalUrl",
            proto: "()Ljava/lang/String;",
            handler: get_original_url,
        },
        // cite: frameworks-base WebView.java#getTitle
        MethodSpec {
            name: "getTitle",
            proto: "()Ljava/lang/String;",
            handler: get_title,
        },
        // cite: frameworks-base WebView.java#getProgress
        MethodSpec {
            name: "getProgress",
            proto: "()I",
            handler: get_progress,
        },
        // cite: frameworks-base WebView.java#canGoBack
        MethodSpec {
            name: "canGoBack",
            proto: "()Z",
            handler: can_go_back,
        },
        // cite: frameworks-base WebView.java#canGoForward
        MethodSpec {
            name: "canGoForward",
            proto: "()Z",
            handler: can_go_forward,
        },
        // cite: frameworks-base WebView.java#goBack
        MethodSpec {
            name: "goBack",
            proto: "()V",
            handler: go_back,
        },
        // cite: frameworks-base WebView.java#goForward
        MethodSpec {
            name: "goForward",
            proto: "()V",
            handler: go_forward,
        },
        // cite: frameworks-base WebView.java#clearHistory
        MethodSpec {
            name: "clearHistory",
            proto: "()V",
            handler: clear_history,
        },
        // cite: frameworks-base WebView.java#getSettings
        MethodSpec {
            name: "getSettings",
            proto: "()Landroid/webkit/WebSettings;",
            handler: get_settings,
        },
        // cite: frameworks-base WebView.java#setWebViewClient
        MethodSpec {
            name: "setWebViewClient",
            proto: "(Landroid/webkit/WebViewClient;)V",
            handler: set_web_view_client,
        },
        // cite: frameworks-base WebView.java#getWebViewClient
        MethodSpec {
            name: "getWebViewClient",
            proto: "()Landroid/webkit/WebViewClient;",
            handler: get_web_view_client,
        },
        // cite: frameworks-base WebView.java#setWebChromeClient
        MethodSpec {
            name: "setWebChromeClient",
            proto: "(Landroid/webkit/WebChromeClient;)V",
            handler: set_web_chrome_client,
        },
        // cite: frameworks-base WebView.java#getWebChromeClient
        MethodSpec {
            name: "getWebChromeClient",
            proto: "()Landroid/webkit/WebChromeClient;",
            handler: get_web_chrome_client,
        },
        // cite: frameworks-base WebView.java#destroy
        MethodSpec {
            name: "destroy",
            proto: "()V",
            handler: destroy,
        },
        // cite: frameworks-base WebView.java#onPause
        MethodSpec {
            name: "onPause",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base WebView.java#onResume
        MethodSpec {
            name: "onResume",
            proto: "()V",
            handler: noop_void,
        },
    ],
}];

fn init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_ensure_session(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn load_url(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_load_url(invocation, 1)
        .map(|()| DexExecutionResult::Void))
}

fn load_data(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_load_data(invocation, None)
        .map(|()| DexExecutionResult::Void))
}

fn load_data_with_base_url(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_load_data(invocation, Some(1))
        .map(|()| DexExecutionResult::Void))
}

fn reload(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_reload(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn stop_loading(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_stop_loading(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_url(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_get_url(invocation)
        .map(DexExecutionResult::Value))
}

fn get_original_url(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_get_original_url(invocation)
        .map(DexExecutionResult::Value))
}

fn get_title(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_get_title(invocation)
        .map(DexExecutionResult::Value))
}

fn get_progress(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_get_progress(invocation)
        .map(DexExecutionResult::Int))
}

fn can_go_back(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_can_go_back(invocation)
        .map(|value| DexExecutionResult::Int(i32::from(value))))
}

fn can_go_forward(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_can_go_forward(invocation)
        .map(|value| DexExecutionResult::Int(i32::from(value))))
}

fn go_back(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_go_back(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn go_forward(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_go_forward(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn clear_history(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_clear_history(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_settings(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_settings_for(invocation)
        .map(DexExecutionResult::Value))
}

fn set_web_view_client(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_set_client(invocation, false)
        .map(|()| DexExecutionResult::Void))
}

fn get_web_view_client(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_get_client(invocation, false)
        .map(DexExecutionResult::Value))
}

fn set_web_chrome_client(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_set_client(invocation, true)
        .map(|()| DexExecutionResult::Void))
}

fn get_web_chrome_client(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_get_client(invocation, true)
        .map(DexExecutionResult::Value))
}

fn destroy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_destroy(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}
