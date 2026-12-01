use std::rc::Rc;

use super::super::*;
use super::helpers::*;

const WEB_VIEW: &str = "Landroid/webkit/WebView;";
const WEB_SETTINGS: &str = "Landroid/webkit/WebSettings;";
const WEB_RESOURCE_RESPONSE: &str = "Landroid/webkit/WebResourceResponse;";

fn dex_proto(return_type: &str, parameters: &[&str]) -> crate::dex::DexProto {
    let mut shorty = String::new();
    shorty.push(return_type.chars().next().unwrap());
    for parameter in parameters {
        shorty.push(parameter.chars().next().unwrap());
    }
    crate::dex::DexProto {
        shorty,
        return_type: return_type.to_owned(),
        parameters: parameters
            .iter()
            .map(|parameter| parameter.to_string())
            .collect(),
    }
}

fn invoke(
    program: &DexProgram,
    class_descriptor: &str,
    name: &str,
    return_type: &str,
    parameters: &[&str],
    arguments: Vec<DexValue>,
) -> Option<DexExecutionResult> {
    let method = DexMethodId {
        class_descriptor: class_descriptor.to_owned(),
        name: name.to_owned(),
        proto: dex_proto(return_type, parameters),
    };
    program.invoke_builtin_method(&method, Some(&test_invocation(arguments)))
}

fn string(value: &str) -> DexValue {
    DexValue::String(Rc::from(value))
}

fn value(result: Option<DexExecutionResult>) -> DexValue {
    match result {
        Some(DexExecutionResult::Value(value)) => value,
        other => panic!("expected a value result, got {other:?}"),
    }
}

#[test]
fn webview_load_url_records_navigation_and_history() {
    let program = DexProgram::new(Vec::new());
    let web_view = program.fw_alloc_object(WEB_VIEW);

    assert_eq!(
        invoke(
            &program,
            WEB_VIEW,
            "<init>",
            "V",
            &["Landroid/content/Context;"],
            vec![web_view.clone(), DexValue::Null],
        ),
        Some(DexExecutionResult::Void)
    );
    // cite: frameworks-base WebView.java#WebView
    assert_eq!(
        value(invoke(
            &program,
            WEB_VIEW,
            "getUrl",
            "Ljava/lang/String;",
            &[],
            vec![web_view.clone()]
        )),
        DexValue::Null
    );

    for url in ["https://a.example/", "https://b.example/"] {
        assert_eq!(
            invoke(
                &program,
                WEB_VIEW,
                "loadUrl",
                "V",
                &["Ljava/lang/String;"],
                vec![web_view.clone(), string(url)],
            ),
            Some(DexExecutionResult::Void)
        );
    }

    // cite: frameworks-base WebView.java#getUrl, getOriginalUrl, getProgress
    assert_eq!(
        value(invoke(
            &program,
            WEB_VIEW,
            "getUrl",
            "Ljava/lang/String;",
            &[],
            vec![web_view.clone()]
        )),
        string("https://b.example/")
    );
    assert_eq!(
        value(invoke(
            &program,
            WEB_VIEW,
            "getOriginalUrl",
            "Ljava/lang/String;",
            &[],
            vec![web_view.clone()]
        )),
        string("https://a.example/")
    );
    assert_eq!(
        invoke(
            &program,
            WEB_VIEW,
            "getProgress",
            "I",
            &[],
            vec![web_view.clone()]
        ),
        Some(DexExecutionResult::Int(100))
    );

    // cite: frameworks-base WebView.java#canGoBack, goBack, canGoForward, goForward
    assert_eq!(
        invoke(
            &program,
            WEB_VIEW,
            "canGoBack",
            "Z",
            &[],
            vec![web_view.clone()]
        ),
        Some(DexExecutionResult::Int(1))
    );
    invoke(
        &program,
        WEB_VIEW,
        "goBack",
        "V",
        &[],
        vec![web_view.clone()],
    );
    assert_eq!(
        value(invoke(
            &program,
            WEB_VIEW,
            "getUrl",
            "Ljava/lang/String;",
            &[],
            vec![web_view.clone()]
        )),
        string("https://a.example/")
    );
    assert_eq!(
        invoke(
            &program,
            WEB_VIEW,
            "canGoForward",
            "Z",
            &[],
            vec![web_view.clone()]
        ),
        Some(DexExecutionResult::Int(1))
    );
    invoke(
        &program,
        WEB_VIEW,
        "goForward",
        "V",
        &[],
        vec![web_view.clone()],
    );
    assert_eq!(
        value(invoke(
            &program,
            WEB_VIEW,
            "getUrl",
            "Ljava/lang/String;",
            &[],
            vec![web_view.clone()]
        )),
        string("https://b.example/")
    );

    // cite: frameworks-base WebView.java#clearHistory
    invoke(
        &program,
        WEB_VIEW,
        "clearHistory",
        "V",
        &[],
        vec![web_view.clone()],
    );
    assert_eq!(
        invoke(&program, WEB_VIEW, "canGoBack", "Z", &[], vec![web_view]),
        Some(DexExecutionResult::Int(0))
    );
}

#[test]
fn webview_load_data_uses_the_history_url() {
    let program = DexProgram::new(Vec::new());
    let web_view = program.fw_alloc_object(WEB_VIEW);

    invoke(
        &program,
        WEB_VIEW,
        "loadDataWithBaseURL",
        "V",
        &[
            "Ljava/lang/String;",
            "Ljava/lang/String;",
            "Ljava/lang/String;",
            "Ljava/lang/String;",
            "Ljava/lang/String;",
        ],
        vec![
            web_view.clone(),
            string("https://base.example/"),
            string("<p>hello</p>"),
            string("text/html"),
            string("utf-8"),
            DexValue::Null,
        ],
    );
    // cite: frameworks-base WebView.java#loadDataWithBaseURL
    assert_eq!(
        value(invoke(
            &program,
            WEB_VIEW,
            "getUrl",
            "Ljava/lang/String;",
            &[],
            vec![web_view.clone()]
        )),
        string("about:blank")
    );

    invoke(
        &program,
        WEB_VIEW,
        "loadDataWithBaseURL",
        "V",
        &[
            "Ljava/lang/String;",
            "Ljava/lang/String;",
            "Ljava/lang/String;",
            "Ljava/lang/String;",
            "Ljava/lang/String;",
        ],
        vec![
            web_view.clone(),
            string("https://base.example/"),
            string("<p>hello</p>"),
            string("text/html"),
            string("utf-8"),
            string("https://bench.local/"),
        ],
    );
    assert_eq!(
        value(invoke(
            &program,
            WEB_VIEW,
            "getUrl",
            "Ljava/lang/String;",
            &[],
            vec![web_view.clone()]
        )),
        string("https://bench.local/")
    );

    invoke(
        &program,
        WEB_VIEW,
        "loadData",
        "V",
        &[
            "Ljava/lang/String;",
            "Ljava/lang/String;",
            "Ljava/lang/String;",
        ],
        vec![
            web_view.clone(),
            string("<p>inline</p>"),
            string("text/html"),
            string("utf-8"),
        ],
    );
    // cite: frameworks-base WebView.java#loadData
    assert_eq!(
        value(invoke(
            &program,
            WEB_VIEW,
            "getUrl",
            "Ljava/lang/String;",
            &[],
            vec![web_view]
        )),
        string("about:blank")
    );
}

#[test]
fn webview_settings_are_shared_per_view_and_isolated_between_views() {
    let program = DexProgram::new(Vec::new());
    let first = program.fw_alloc_object(WEB_VIEW);
    let second = program.fw_alloc_object(WEB_VIEW);

    let first_settings = value(invoke(
        &program,
        WEB_VIEW,
        "getSettings",
        "Landroid/webkit/WebSettings;",
        &[],
        vec![first.clone()],
    ));
    assert!(program.fw_value_matches_type(&first_settings, WEB_SETTINGS));
    // cite: frameworks-base WebView.java#getSettings
    assert_eq!(
        value(invoke(
            &program,
            WEB_VIEW,
            "getSettings",
            "Landroid/webkit/WebSettings;",
            &[],
            vec![first.clone()]
        )),
        first_settings.clone()
    );

    // cite: frameworks-base WebSettings.java#setJavaScriptEnabled, getJavaScriptEnabled
    assert_eq!(
        invoke(
            &program,
            WEB_SETTINGS,
            "getJavaScriptEnabled",
            "Z",
            &[],
            vec![first_settings.clone()]
        ),
        Some(DexExecutionResult::Int(0))
    );
    invoke(
        &program,
        WEB_SETTINGS,
        "setJavaScriptEnabled",
        "V",
        &["Z"],
        vec![first_settings.clone(), DexValue::Int(1)],
    );
    assert_eq!(
        invoke(
            &program,
            WEB_SETTINGS,
            "getJavaScriptEnabled",
            "Z",
            &[],
            vec![first_settings.clone()]
        ),
        Some(DexExecutionResult::Int(1))
    );

    let second_settings = value(invoke(
        &program,
        WEB_VIEW,
        "getSettings",
        "Landroid/webkit/WebSettings;",
        &[],
        vec![second],
    ));
    assert_eq!(
        invoke(
            &program,
            WEB_SETTINGS,
            "getJavaScriptEnabled",
            "Z",
            &[],
            vec![second_settings]
        ),
        Some(DexExecutionResult::Int(0))
    );

    // cite: frameworks-base WebSettings.java#setTextZoom
    invoke(
        &program,
        WEB_SETTINGS,
        "setTextZoom",
        "V",
        &["I"],
        vec![first_settings.clone(), DexValue::Int(150)],
    );
    assert_eq!(
        invoke(
            &program,
            WEB_SETTINGS,
            "getTextZoom",
            "I",
            &[],
            vec![first_settings]
        ),
        Some(DexExecutionResult::Int(150))
    );
}

#[test]
fn webview_resource_response_matches_aosp_status_rules() {
    let program = DexProgram::new(Vec::new());

    let simple = program.fw_alloc_object(WEB_RESOURCE_RESPONSE);
    assert_eq!(
        invoke(
            &program,
            WEB_RESOURCE_RESPONSE,
            "<init>",
            "V",
            &[
                "Ljava/lang/String;",
                "Ljava/lang/String;",
                "Ljava/io/InputStream;",
            ],
            vec![
                simple.clone(),
                string("text/html"),
                string("utf-8"),
                DexValue::Null
            ],
        ),
        Some(DexExecutionResult::Void)
    );
    // cite: frameworks-base WebResourceResponse.java#WebResourceResponse
    assert_eq!(
        invoke(
            &program,
            WEB_RESOURCE_RESPONSE,
            "getStatusCode",
            "I",
            &[],
            vec![simple.clone()]
        ),
        Some(DexExecutionResult::Int(0))
    );
    assert_eq!(
        value(invoke(
            &program,
            WEB_RESOURCE_RESPONSE,
            "getReasonPhrase",
            "Ljava/lang/String;",
            &[],
            vec![simple.clone()]
        )),
        DexValue::Null
    );
    assert_eq!(
        value(invoke(
            &program,
            WEB_RESOURCE_RESPONSE,
            "getMimeType",
            "Ljava/lang/String;",
            &[],
            vec![simple.clone()]
        )),
        string("text/html")
    );

    invoke(
        &program,
        WEB_RESOURCE_RESPONSE,
        "setStatusCodeAndReasonPhrase",
        "V",
        &["I", "Ljava/lang/String;"],
        vec![simple.clone(), DexValue::Int(200), string("OK")],
    );
    assert_eq!(
        invoke(
            &program,
            WEB_RESOURCE_RESPONSE,
            "getStatusCode",
            "I",
            &[],
            vec![simple.clone()]
        ),
        Some(DexExecutionResult::Int(200))
    );

    // cite: frameworks-base WebResourceResponse.java#setStatusCodeAndReasonPhrase
    for status_code in [99, 302, 600] {
        let thrown = invoke(
            &program,
            WEB_RESOURCE_RESPONSE,
            "setStatusCodeAndReasonPhrase",
            "V",
            &["I", "Ljava/lang/String;"],
            vec![simple.clone(), DexValue::Int(status_code), string("Bad")],
        );
        assert!(matches!(
            thrown,
            Some(DexExecutionResult::Throw(ref exception))
                if program.value_matches_type(exception, "Ljava/lang/IllegalArgumentException;")
        ));
    }
    let thrown = invoke(
        &program,
        WEB_RESOURCE_RESPONSE,
        "setStatusCodeAndReasonPhrase",
        "V",
        &["I", "Ljava/lang/String;"],
        vec![simple, DexValue::Int(200), DexValue::Null],
    );
    assert!(matches!(thrown, Some(DexExecutionResult::Throw(_))));
}

#[test]
fn webview_destroy_drops_the_navigation_session() {
    let program = DexProgram::new(Vec::new());
    let web_view = program.fw_alloc_object(WEB_VIEW);
    invoke(
        &program,
        WEB_VIEW,
        "loadUrl",
        "V",
        &["Ljava/lang/String;"],
        vec![web_view.clone(), string("https://a.example/")],
    );

    invoke(
        &program,
        WEB_VIEW,
        "destroy",
        "V",
        &[],
        vec![web_view.clone()],
    );
    // cite: frameworks-base WebView.java#destroy
    assert_eq!(
        invoke(
            &program,
            WEB_VIEW,
            "getUrl",
            "Ljava/lang/String;",
            &[],
            vec![web_view.clone()]
        ),
        Some(DexExecutionResult::Value(DexValue::Null))
    );
    assert_eq!(
        invoke(&program, WEB_VIEW, "getProgress", "I", &[], vec![web_view]),
        Some(DexExecutionResult::Int(0))
    );
}

#[test]
fn webview_matches_the_aosp_view_hierarchy() {
    // cite: frameworks-base WebView.java#WebView
    let program = DexProgram::new_empty_for_test();
    let web_view = program.fw_alloc_object(WEB_VIEW);
    for descriptor in [
        "Landroid/widget/AbsoluteLayout;",
        "Landroid/view/ViewGroup;",
        "Landroid/view/View;",
        "Ljava/lang/Object;",
    ] {
        assert!(program.fw_value_matches_type(&web_view, descriptor));
    }
}

#[test]
fn webview_settings_pin_font_sizes_to_the_documented_range() {
    // cite: frameworks-base WebSettings.java#setMinimumFontSize, setDefaultFontSize, setDefaultFixedFontSize
    let program = DexProgram::new(Vec::new());
    let web_view = program.fw_alloc_object(WEB_VIEW);
    let settings = value(invoke(
        &program,
        WEB_VIEW,
        "getSettings",
        "Landroid/webkit/WebSettings;",
        &[],
        vec![web_view],
    ));

    for (setter, getter, value) in [
        ("setMinimumFontSize", "getMinimumFontSize", DexValue::Int(0)),
        (
            "setDefaultFontSize",
            "getDefaultFontSize",
            DexValue::Int(100),
        ),
        (
            "setDefaultFixedFontSize",
            "getDefaultFixedFontSize",
            DexValue::Int(-3),
        ),
    ] {
        invoke(
            &program,
            WEB_SETTINGS,
            setter,
            "V",
            &["I"],
            vec![settings.clone(), value],
        );
        let pinned = match getter {
            "getDefaultFontSize" => 72,
            _ => 1,
        };
        assert_eq!(
            invoke(
                &program,
                WEB_SETTINGS,
                getter,
                "I",
                &[],
                vec![settings.clone()]
            ),
            Some(DexExecutionResult::Int(pinned))
        );
    }
}

// cite: frameworks-base WebView.java#onDraw
#[test]
fn webview_engine_frame_records_a_canvas_bitmap() {
    const PNG: [u8; 70] = [
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xfc,
        0xcf, 0xc0, 0x50, 0x0f, 0x00, 0x04, 0x85, 0x01, 0x80, 0x84, 0xa9, 0x8c, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    let program = DexProgram::new(Vec::new());
    let web_view = program.fw_alloc_object(WEB_VIEW);
    {
        let vm: &dyn crate::framework::vm::FrameworkVm = &program;
        vm.webview_ensure_session(&test_invocation(vec![web_view.clone()]));
    }
    program
        .runtime
        .framework
        .view
        .borrow_mut()
        .webview_sessions
        .get_value_mut(&web_view)
        .expect("web view session")
        .frame = Some(crate::framework::state::WebViewFrame {
        width: 1,
        height: 1,
        png: PNG.to_vec(),
    });

    let canvas = program.fw_alloc_object("Landroid/graphics/Canvas;");
    let bitmap = program
        .fw_webview_draw_engine_frame(&web_view, &canvas)
        .expect("frame bitmap");

    assert_eq!(
        program.fw_read_field(&bitmap, &bitmap_dimension_field("width")),
        Some(DexValue::Int(1))
    );
    assert_eq!(
        program.fw_read_field(&bitmap, &bitmap_dimension_field("height")),
        Some(DexValue::Int(1))
    );
    assert_eq!(program.fw_bitmap_encoded_image(&bitmap), Some(PNG.to_vec()));

    let graphics = program.runtime.framework.graphics.borrow();
    let ops = graphics
        .canvas_draw_ops
        .get(&crate::dex_run::fw_value_identity_key(&canvas))
        .expect("draw ops for the engine canvas");
    let crate::framework::state::CanvasDrawOp::Bitmap {
        bitmap: op_bitmap, ..
    } = ops.last().expect("bitmap op")
    else {
        panic!("expected a bitmap draw op, got {ops:?}");
    };
    assert_eq!(op_bitmap.clone(), bitmap);
}

fn bitmap_dimension_field(name: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/Bitmap;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: name.to_owned(),
    }
}
