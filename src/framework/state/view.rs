use std::collections::HashMap;

use crate::dex_interpreter::DexValue;
use crate::framework::model::{DexAdapterRows, DexRuntimeViewRoot};

use super::ObjectMap;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AdapterItemClick {
    pub(crate) list_view: DexValue,
    pub(crate) position: i32,
    pub(crate) adapter_view_id: i32,
}

pub(crate) const ADAPTER_ITEM_CLICK_ID_BASE: i32 = 0x6F00_0000;
const ADAPTER_ITEM_CLICK_ID_MAX: i32 = 0x6FFF_FFFF;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct TraversalRequest {
    pub(crate) layout_requested: bool,
    pub(crate) draw_requested: bool,
}

pub(crate) struct ViewState {
    // cite: frameworks-base View.java#measure, requestLayout, mMeasureCache
    pub(crate) view_measure_caches: ObjectMap<Vec<(u64, u64)>>,
    // cite: frameworks-base RelativeLayout.java#addRule, mRules
    pub(crate) relative_layout_rules: HashMap<(String, i32), i32>,
    pub(crate) view_tags: HashMap<(String, i32), DexValue>,
    pub(crate) view_click_listeners: HashMap<String, DexValue>,
    pub(crate) view_text_watchers: HashMap<String, Vec<DexValue>>,
    pub(crate) view_attach_state_listeners: HashMap<String, Vec<DexValue>>,
    pub(crate) view_tree_global_layout_listeners: HashMap<String, Vec<DexValue>>,
    pub(crate) view_tree_draw_listeners: HashMap<String, Vec<DexValue>>,
    pub(crate) view_tree_pre_draw_listeners: HashMap<String, Vec<DexValue>>,
    pub(crate) view_tree_scroll_changed_listeners: HashMap<String, Vec<DexValue>>,
    pub(crate) view_tree_window_focus_change_listeners: HashMap<String, Vec<DexValue>>,
    pub(crate) view_tree_touch_mode_change_listeners: HashMap<String, Vec<DexValue>>,
    pub(crate) view_declared_on_click_handlers: HashMap<String, String>,
    pub(crate) view_group_children: ObjectMap<Vec<DexValue>>,
    pub(crate) view_parents: ObjectMap<DexValue>,
    pub(crate) adapter_bound_view: HashMap<String, DexValue>,
    pub(crate) adapter_rows: HashMap<i32, DexAdapterRows>,
    pub(crate) adapter_item_clicks: HashMap<i32, AdapterItemClick>,
    pub(crate) next_adapter_item_click_id: i32,
    pub(crate) adapter_item_click_listeners: HashMap<(String, i32), DexValue>,
    // cite: frameworks-base View.java#setOnClickListener
    pub(crate) dynamic_view_click_targets: HashMap<i32, DexValue>,
    pub(crate) focused_view: Option<DexValue>,
    pub(crate) back_invoked_callbacks: HashMap<String, Vec<(i32, DexValue)>>,
    pub(crate) accessibility_state_change_listeners: HashMap<String, Vec<DexValue>>,
    pub(crate) accessibility_touch_exploration_state_change_listeners:
        HashMap<String, Vec<DexValue>>,
    pub(crate) runtime_view_roots: Vec<DexRuntimeViewRoot>,
    pub(crate) traversal_request: TraversalRequest,
    pub(crate) window_visible_frame: Option<(i32, i32)>,
    pub(crate) inflated_view_children: HashMap<(String, i32), DexValue>,
    pub(crate) layout_root_descriptors: HashMap<i32, Option<String>>,
    pub(crate) view_lookup_ids: Vec<i32>,
    // cite: frameworks-base WebView.java#WebView, setWebViewClient, setWebChromeClient
    pub(crate) webview_sessions: ObjectMap<WebViewSessionState>,
    pub(crate) webview_settings_owners: ObjectMap<DexValue>,
    pub(crate) webview_settings: ObjectMap<DexValue>,
    pub(crate) web_resource_responses: ObjectMap<WebResourceResponseState>,
    // cite: frameworks-base WebView.java#WebView
    pub(crate) webview_engine_views: HashMap<u32, DexValue>,
    pub(crate) next_webview_engine_id: u32,
    pub(crate) surface_holder_views: ObjectMap<DexValue>,
    pub(crate) surface_holder_surfaces: ObjectMap<DexValue>,
    pub(crate) surface_view_owners: HashMap<String, DexValue>,
    pub(crate) native_surface_frames: ObjectMap<NativeSurfaceFrameState>,
    pub(crate) next_surface_id: u64,
    pub(crate) view_sizes: HashMap<String, (i32, i32)>,
}

pub(crate) struct NativeSurfaceFrameState {
    pub(crate) png: Vec<u8>,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) bitmap: Option<DexValue>,
    pub(crate) rect: Option<DexValue>,
}

impl ViewState {
    pub(crate) fn new() -> Self {
        Self {
            view_measure_caches: ObjectMap::default(),
            relative_layout_rules: HashMap::new(),
            view_tags: HashMap::new(),
            view_click_listeners: HashMap::new(),
            view_text_watchers: HashMap::new(),
            view_attach_state_listeners: HashMap::new(),
            view_tree_global_layout_listeners: HashMap::new(),
            view_tree_draw_listeners: HashMap::new(),
            view_tree_pre_draw_listeners: HashMap::new(),
            view_tree_scroll_changed_listeners: HashMap::new(),
            view_tree_window_focus_change_listeners: HashMap::new(),
            view_tree_touch_mode_change_listeners: HashMap::new(),
            view_declared_on_click_handlers: HashMap::new(),
            view_group_children: ObjectMap::default(),
            view_parents: ObjectMap::default(),
            adapter_bound_view: HashMap::new(),
            adapter_rows: HashMap::new(),
            adapter_item_clicks: HashMap::new(),
            next_adapter_item_click_id: ADAPTER_ITEM_CLICK_ID_BASE,
            adapter_item_click_listeners: HashMap::new(),
            dynamic_view_click_targets: HashMap::new(),
            focused_view: None,
            back_invoked_callbacks: HashMap::new(),
            accessibility_state_change_listeners: HashMap::new(),
            accessibility_touch_exploration_state_change_listeners: HashMap::new(),
            runtime_view_roots: Vec::new(),
            traversal_request: TraversalRequest::default(),
            window_visible_frame: None,
            inflated_view_children: HashMap::new(),
            layout_root_descriptors: HashMap::new(),
            view_lookup_ids: Vec::new(),
            webview_sessions: ObjectMap::default(),
            webview_settings_owners: ObjectMap::default(),
            webview_settings: ObjectMap::default(),
            web_resource_responses: ObjectMap::default(),
            webview_engine_views: HashMap::new(),
            next_webview_engine_id: 1,
            surface_holder_views: ObjectMap::default(),
            surface_holder_surfaces: ObjectMap::default(),
            surface_view_owners: HashMap::new(),
            native_surface_frames: ObjectMap::default(),
            next_surface_id: 1,
            view_sizes: HashMap::new(),
        }
    }

    pub(crate) fn allocate_adapter_item_click_id(&mut self) -> i32 {
        let id = self.next_adapter_item_click_id;
        self.next_adapter_item_click_id = if id >= ADAPTER_ITEM_CLICK_ID_MAX {
            ADAPTER_ITEM_CLICK_ID_BASE
        } else {
            id + 1
        };
        id
    }

    pub(crate) fn request_layout_traversal(&mut self) {
        self.traversal_request.layout_requested = true;
        self.traversal_request.draw_requested = true;
    }

    pub(crate) fn request_draw_traversal(&mut self) {
        self.traversal_request.draw_requested = true;
    }

    pub(crate) fn take_traversal_request(&mut self) -> Option<TraversalRequest> {
        let request = self.traversal_request;
        self.traversal_request = TraversalRequest::default();
        (request.layout_requested || request.draw_requested).then_some(request)
    }
}

// cite: frameworks-base WebView.java#WebView, setWebViewClient, setWebChromeClient
pub(crate) struct WebViewSessionState {
    pub(crate) url: Option<String>,
    pub(crate) original_url: Option<String>,
    pub(crate) title: Option<String>,
    pub(crate) history: Vec<String>,
    pub(crate) history_index: usize,
    pub(crate) progress: i32,
    pub(crate) settings: WebSettingsState,
    pub(crate) web_view_client: Option<DexValue>,
    pub(crate) web_chrome_client: Option<DexValue>,
    pub(crate) engine_id: Option<u32>,
    pub(crate) engine_size: Option<(u32, u32)>,
    pub(crate) frame: Option<WebViewFrame>,
    pub(crate) frame_bitmap: Option<DexValue>,
    pub(crate) frame_rect: Option<DexValue>,
}

pub(crate) struct WebViewFrame {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) png: Vec<u8>,
}

impl Default for WebViewSessionState {
    fn default() -> Self {
        Self {
            url: None,
            original_url: None,
            title: None,
            history: Vec::new(),
            history_index: 0,
            progress: 0,
            settings: WebSettingsState::default(),
            web_view_client: None,
            web_chrome_client: None,
            engine_id: None,
            engine_size: None,
            frame: None,
            frame_bitmap: None,
            frame_rect: None,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum WebSettingsField {
    JavaScriptEnabled,
    DomStorageEnabled,
    DatabaseEnabled,
    UserAgentString,
    LoadWithOverviewMode,
    UseWideViewPort,
    SupportZoom,
    BuiltInZoomControls,
    DisplayZoomControls,
    TextZoom,
    DefaultFontSize,
    DefaultFixedFontSize,
    MinimumFontSize,
    MixedContentMode,
    MediaPlaybackRequiresUserGesture,
    CacheMode,
    AllowFileAccess,
    AllowContentAccess,
    BlockNetworkImage,
    BlockNetworkLoads,
    LoadsImagesAutomatically,
    JavaScriptCanOpenWindowsAutomatically,
    SupportMultipleWindows,
}

// cite: frameworks-base WebSettings.java#WebSettings
pub(crate) struct WebSettingsState {
    pub(crate) javascript_enabled: bool,
    pub(crate) dom_storage_enabled: bool,
    pub(crate) database_enabled: bool,
    pub(crate) user_agent: Option<String>,
    pub(crate) load_with_overview_mode: bool,
    pub(crate) use_wide_view_port: bool,
    pub(crate) support_zoom: bool,
    pub(crate) built_in_zoom_controls: bool,
    pub(crate) display_zoom_controls: bool,
    pub(crate) text_zoom: i32,
    pub(crate) default_font_size: i32,
    pub(crate) default_fixed_font_size: i32,
    pub(crate) minimum_font_size: i32,
    pub(crate) mixed_content_mode: i32,
    pub(crate) media_playback_requires_user_gesture: bool,
    pub(crate) cache_mode: i32,
    pub(crate) allow_file_access: bool,
    pub(crate) allow_content_access: bool,
    pub(crate) block_network_image: bool,
    pub(crate) block_network_loads: bool,
    pub(crate) loads_images_automatically: bool,
    pub(crate) javascript_can_open_windows_automatically: bool,
    pub(crate) support_multiple_windows: bool,
}

impl Default for WebSettingsState {
    fn default() -> Self {
        Self {
            javascript_enabled: false,
            dom_storage_enabled: false,
            database_enabled: false,
            user_agent: None,
            load_with_overview_mode: false,
            use_wide_view_port: false,
            support_zoom: true,
            built_in_zoom_controls: false,
            display_zoom_controls: true,
            text_zoom: 100,
            default_font_size: 16,
            default_fixed_font_size: 13,
            minimum_font_size: 8,
            mixed_content_mode: 1,
            media_playback_requires_user_gesture: true,
            cache_mode: -1,
            allow_file_access: true,
            allow_content_access: true,
            block_network_image: false,
            block_network_loads: false,
            loads_images_automatically: true,
            javascript_can_open_windows_automatically: false,
            support_multiple_windows: false,
        }
    }
}

// cite: frameworks-base WebResourceResponse.java#WebResourceResponse
pub(crate) struct WebResourceResponseState {
    pub(crate) mime_type: Option<String>,
    pub(crate) encoding: Option<String>,
    pub(crate) status_code: i32,
    pub(crate) reason_phrase: Option<String>,
    pub(crate) response_headers: Option<DexValue>,
    pub(crate) data: Option<DexValue>,
}

impl Default for WebResourceResponseState {
    fn default() -> Self {
        Self {
            mime_type: None,
            encoding: None,
            status_code: 0,
            reason_phrase: None,
            response_headers: None,
            data: None,
        }
    }
}
