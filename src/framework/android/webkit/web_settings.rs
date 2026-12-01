use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::state::WebSettingsField;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT,
    ACC_PUBLIC,
};

// cite: frameworks-base WebSettings.java#WebSettings
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/webkit/WebSettings;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_ABSTRACT,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[
        // cite: frameworks-base WebSettings.java#LOAD_DEFAULT
        StaticFieldSpec {
            name: "LOAD_DEFAULT",
            type_descriptor: "I",
            value: StaticFieldValue::Int(-1),
        },
        // cite: frameworks-base WebSettings.java#LOAD_NORMAL
        StaticFieldSpec {
            name: "LOAD_NORMAL",
            type_descriptor: "I",
            value: StaticFieldValue::Int(0),
        },
        // cite: frameworks-base WebSettings.java#LOAD_CACHE_ELSE_NETWORK
        StaticFieldSpec {
            name: "LOAD_CACHE_ELSE_NETWORK",
            type_descriptor: "I",
            value: StaticFieldValue::Int(1),
        },
        // cite: frameworks-base WebSettings.java#LOAD_NO_CACHE
        StaticFieldSpec {
            name: "LOAD_NO_CACHE",
            type_descriptor: "I",
            value: StaticFieldValue::Int(2),
        },
        // cite: frameworks-base WebSettings.java#LOAD_CACHE_ONLY
        StaticFieldSpec {
            name: "LOAD_CACHE_ONLY",
            type_descriptor: "I",
            value: StaticFieldValue::Int(3),
        },
        // cite: frameworks-base WebSettings.java#MIXED_CONTENT_ALWAYS_ALLOW
        StaticFieldSpec {
            name: "MIXED_CONTENT_ALWAYS_ALLOW",
            type_descriptor: "I",
            value: StaticFieldValue::Int(0),
        },
        // cite: frameworks-base WebSettings.java#MIXED_CONTENT_NEVER_ALLOW
        StaticFieldSpec {
            name: "MIXED_CONTENT_NEVER_ALLOW",
            type_descriptor: "I",
            value: StaticFieldValue::Int(1),
        },
        // cite: frameworks-base WebSettings.java#MIXED_CONTENT_COMPATIBILITY_MODE
        StaticFieldSpec {
            name: "MIXED_CONTENT_COMPATIBILITY_MODE",
            type_descriptor: "I",
            value: StaticFieldValue::Int(2),
        },
    ],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base WebSettings.java#setJavaScriptEnabled, getJavaScriptEnabled
        MethodSpec {
            name: "setJavaScriptEnabled",
            proto: "(Z)V",
            handler: set_javascript_enabled,
        },
        MethodSpec {
            name: "getJavaScriptEnabled",
            proto: "()Z",
            handler: get_javascript_enabled,
        },
        // cite: frameworks-base WebSettings.java#setDomStorageEnabled, getDomStorageEnabled
        MethodSpec {
            name: "setDomStorageEnabled",
            proto: "(Z)V",
            handler: set_dom_storage_enabled,
        },
        MethodSpec {
            name: "getDomStorageEnabled",
            proto: "()Z",
            handler: get_dom_storage_enabled,
        },
        // cite: frameworks-base WebSettings.java#setDatabaseEnabled, getDatabaseEnabled
        MethodSpec {
            name: "setDatabaseEnabled",
            proto: "(Z)V",
            handler: set_database_enabled,
        },
        MethodSpec {
            name: "getDatabaseEnabled",
            proto: "()Z",
            handler: get_database_enabled,
        },
        // cite: frameworks-base WebSettings.java#setUserAgentString, getUserAgentString
        MethodSpec {
            name: "setUserAgentString",
            proto: "(Ljava/lang/String;)V",
            handler: set_user_agent_string,
        },
        MethodSpec {
            name: "getUserAgentString",
            proto: "()Ljava/lang/String;",
            handler: get_user_agent_string,
        },
        // cite: frameworks-base WebSettings.java#setLoadWithOverviewMode, getLoadWithOverviewMode
        MethodSpec {
            name: "setLoadWithOverviewMode",
            proto: "(Z)V",
            handler: set_load_with_overview_mode,
        },
        MethodSpec {
            name: "getLoadWithOverviewMode",
            proto: "()Z",
            handler: get_load_with_overview_mode,
        },
        // cite: frameworks-base WebSettings.java#setUseWideViewPort, getUseWideViewPort
        MethodSpec {
            name: "setUseWideViewPort",
            proto: "(Z)V",
            handler: set_use_wide_view_port,
        },
        MethodSpec {
            name: "getUseWideViewPort",
            proto: "()Z",
            handler: get_use_wide_view_port,
        },
        // cite: frameworks-base WebSettings.java#setSupportZoom, supportZoom
        MethodSpec {
            name: "setSupportZoom",
            proto: "(Z)V",
            handler: set_support_zoom,
        },
        MethodSpec {
            name: "supportZoom",
            proto: "()Z",
            handler: support_zoom,
        },
        // cite: frameworks-base WebSettings.java#setBuiltInZoomControls, getBuiltInZoomControls
        MethodSpec {
            name: "setBuiltInZoomControls",
            proto: "(Z)V",
            handler: set_built_in_zoom_controls,
        },
        MethodSpec {
            name: "getBuiltInZoomControls",
            proto: "()Z",
            handler: get_built_in_zoom_controls,
        },
        // cite: frameworks-base WebSettings.java#setDisplayZoomControls, getDisplayZoomControls
        MethodSpec {
            name: "setDisplayZoomControls",
            proto: "(Z)V",
            handler: set_display_zoom_controls,
        },
        MethodSpec {
            name: "getDisplayZoomControls",
            proto: "()Z",
            handler: get_display_zoom_controls,
        },
        // cite: frameworks-base WebSettings.java#setTextZoom, getTextZoom
        MethodSpec {
            name: "setTextZoom",
            proto: "(I)V",
            handler: set_text_zoom,
        },
        MethodSpec {
            name: "getTextZoom",
            proto: "()I",
            handler: get_text_zoom,
        },
        // cite: frameworks-base WebSettings.java#setDefaultFontSize, getDefaultFontSize
        MethodSpec {
            name: "setDefaultFontSize",
            proto: "(I)V",
            handler: set_default_font_size,
        },
        MethodSpec {
            name: "getDefaultFontSize",
            proto: "()I",
            handler: get_default_font_size,
        },
        // cite: frameworks-base WebSettings.java#setDefaultFixedFontSize, getDefaultFixedFontSize
        MethodSpec {
            name: "setDefaultFixedFontSize",
            proto: "(I)V",
            handler: set_default_fixed_font_size,
        },
        MethodSpec {
            name: "getDefaultFixedFontSize",
            proto: "()I",
            handler: get_default_fixed_font_size,
        },
        // cite: frameworks-base WebSettings.java#setMinimumFontSize, getMinimumFontSize
        MethodSpec {
            name: "setMinimumFontSize",
            proto: "(I)V",
            handler: set_minimum_font_size,
        },
        MethodSpec {
            name: "getMinimumFontSize",
            proto: "()I",
            handler: get_minimum_font_size,
        },
        // cite: frameworks-base WebSettings.java#setMixedContentMode, getMixedContentMode
        MethodSpec {
            name: "setMixedContentMode",
            proto: "(I)V",
            handler: set_mixed_content_mode,
        },
        MethodSpec {
            name: "getMixedContentMode",
            proto: "()I",
            handler: get_mixed_content_mode,
        },
        // cite: frameworks-base WebSettings.java#setMediaPlaybackRequiresUserGesture
        MethodSpec {
            name: "setMediaPlaybackRequiresUserGesture",
            proto: "(Z)V",
            handler: set_media_playback_requires_user_gesture,
        },
        // cite: frameworks-base WebSettings.java#getMediaPlaybackRequiresUserGesture
        MethodSpec {
            name: "getMediaPlaybackRequiresUserGesture",
            proto: "()Z",
            handler: get_media_playback_requires_user_gesture,
        },
        // cite: frameworks-base WebSettings.java#setCacheMode, getCacheMode
        MethodSpec {
            name: "setCacheMode",
            proto: "(I)V",
            handler: set_cache_mode,
        },
        MethodSpec {
            name: "getCacheMode",
            proto: "()I",
            handler: get_cache_mode,
        },
        // cite: frameworks-base WebSettings.java#setAllowFileAccess, getAllowFileAccess
        MethodSpec {
            name: "setAllowFileAccess",
            proto: "(Z)V",
            handler: set_allow_file_access,
        },
        MethodSpec {
            name: "getAllowFileAccess",
            proto: "()Z",
            handler: get_allow_file_access,
        },
        // cite: frameworks-base WebSettings.java#setAllowContentAccess, getAllowContentAccess
        MethodSpec {
            name: "setAllowContentAccess",
            proto: "(Z)V",
            handler: set_allow_content_access,
        },
        MethodSpec {
            name: "getAllowContentAccess",
            proto: "()Z",
            handler: get_allow_content_access,
        },
        // cite: frameworks-base WebSettings.java#setBlockNetworkImage, getBlockNetworkImage
        MethodSpec {
            name: "setBlockNetworkImage",
            proto: "(Z)V",
            handler: set_block_network_image,
        },
        MethodSpec {
            name: "getBlockNetworkImage",
            proto: "()Z",
            handler: get_block_network_image,
        },
        // cite: frameworks-base WebSettings.java#setBlockNetworkLoads, getBlockNetworkLoads
        MethodSpec {
            name: "setBlockNetworkLoads",
            proto: "(Z)V",
            handler: set_block_network_loads,
        },
        MethodSpec {
            name: "getBlockNetworkLoads",
            proto: "()Z",
            handler: get_block_network_loads,
        },
        // cite: frameworks-base WebSettings.java#setLoadsImagesAutomatically
        MethodSpec {
            name: "setLoadsImagesAutomatically",
            proto: "(Z)V",
            handler: set_loads_images_automatically,
        },
        // cite: frameworks-base WebSettings.java#getLoadsImagesAutomatically
        MethodSpec {
            name: "getLoadsImagesAutomatically",
            proto: "()Z",
            handler: get_loads_images_automatically,
        },
        // cite: frameworks-base WebSettings.java#setJavaScriptCanOpenWindowsAutomatically
        MethodSpec {
            name: "setJavaScriptCanOpenWindowsAutomatically",
            proto: "(Z)V",
            handler: set_javascript_can_open_windows_automatically,
        },
        // cite: frameworks-base WebSettings.java#getJavaScriptCanOpenWindowsAutomatically
        MethodSpec {
            name: "getJavaScriptCanOpenWindowsAutomatically",
            proto: "()Z",
            handler: get_javascript_can_open_windows_automatically,
        },
        // cite: frameworks-base WebSettings.java#setSupportMultipleWindows, supportMultipleWindows
        MethodSpec {
            name: "setSupportMultipleWindows",
            proto: "(Z)V",
            handler: set_support_multiple_windows,
        },
        MethodSpec {
            name: "supportMultipleWindows",
            proto: "()Z",
            handler: support_multiple_windows,
        },
    ],
}];

fn settings_get(
    call: &mut FrameworkCall<'_>,
    field: WebSettingsField,
) -> Result<Option<DexExecutionResult>> {
    let Some(settings) = call.arg(0).cloned() else {
        return Ok(None);
    };
    Ok(call.program().webview_settings_get(&settings, field))
}

fn settings_set(
    call: &mut FrameworkCall<'_>,
    field: WebSettingsField,
) -> Result<Option<DexExecutionResult>> {
    let Some(settings) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let Some(value) = call.arg(1).cloned() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .webview_settings_set(&settings, field, &value)
        .map(|()| DexExecutionResult::Void))
}

fn set_javascript_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::JavaScriptEnabled)
}

fn get_javascript_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::JavaScriptEnabled)
}

fn set_dom_storage_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::DomStorageEnabled)
}

fn get_dom_storage_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::DomStorageEnabled)
}

fn set_database_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::DatabaseEnabled)
}

fn get_database_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::DatabaseEnabled)
}

fn set_user_agent_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::UserAgentString)
}

fn get_user_agent_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::UserAgentString)
}

fn set_load_with_overview_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::LoadWithOverviewMode)
}

fn get_load_with_overview_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::LoadWithOverviewMode)
}

fn set_use_wide_view_port(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::UseWideViewPort)
}

fn get_use_wide_view_port(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::UseWideViewPort)
}

fn set_support_zoom(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::SupportZoom)
}

fn support_zoom(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::SupportZoom)
}

fn set_built_in_zoom_controls(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::BuiltInZoomControls)
}

fn get_built_in_zoom_controls(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::BuiltInZoomControls)
}

fn set_display_zoom_controls(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::DisplayZoomControls)
}

fn get_display_zoom_controls(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::DisplayZoomControls)
}

fn set_text_zoom(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::TextZoom)
}

fn get_text_zoom(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::TextZoom)
}

fn set_default_font_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::DefaultFontSize)
}

fn get_default_font_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::DefaultFontSize)
}

fn set_default_fixed_font_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::DefaultFixedFontSize)
}

fn get_default_fixed_font_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::DefaultFixedFontSize)
}

fn set_minimum_font_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::MinimumFontSize)
}

fn get_minimum_font_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::MinimumFontSize)
}

fn set_mixed_content_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::MixedContentMode)
}

fn get_mixed_content_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::MixedContentMode)
}

fn set_media_playback_requires_user_gesture(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::MediaPlaybackRequiresUserGesture)
}

fn get_media_playback_requires_user_gesture(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::MediaPlaybackRequiresUserGesture)
}

fn set_cache_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::CacheMode)
}

fn get_cache_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::CacheMode)
}

fn set_allow_file_access(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::AllowFileAccess)
}

fn get_allow_file_access(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::AllowFileAccess)
}

fn set_allow_content_access(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::AllowContentAccess)
}

fn get_allow_content_access(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::AllowContentAccess)
}

fn set_block_network_image(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::BlockNetworkImage)
}

fn get_block_network_image(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::BlockNetworkImage)
}

fn set_block_network_loads(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::BlockNetworkLoads)
}

fn get_block_network_loads(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::BlockNetworkLoads)
}

fn set_loads_images_automatically(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::LoadsImagesAutomatically)
}

fn get_loads_images_automatically(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::LoadsImagesAutomatically)
}

fn set_javascript_can_open_windows_automatically(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    settings_set(
        call,
        WebSettingsField::JavaScriptCanOpenWindowsAutomatically,
    )
}

fn get_javascript_can_open_windows_automatically(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    settings_get(
        call,
        WebSettingsField::JavaScriptCanOpenWindowsAutomatically,
    )
}

fn set_support_multiple_windows(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    settings_set(call, WebSettingsField::SupportMultipleWindows)
}

fn support_multiple_windows(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    settings_get(call, WebSettingsField::SupportMultipleWindows)
}
