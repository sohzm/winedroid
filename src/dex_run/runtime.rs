use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::binary_xml::XmlEvent;
use crate::dex::{DexFieldId, DexMethodId};
use crate::dex_interpreter::{DexInvocation, DexParkedExecution, DexValue};
use crate::resource_table::ResourcePrimitive;

use super::helpers::map_identity_key;
pub(in crate::dex_run) use super::vm_heap::*;
use super::{DexAdapterRows, DexHostAction, DexRuntimeViewRoot};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeSubList {
    pub(super) parent_key: String,
    pub(super) from_index: usize,
    pub(super) to_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AdapterItemClick {
    pub(super) list_view: DexValue,
    pub(super) position: i32,
    pub(super) adapter_view_id: i32,
}

pub(super) const ADAPTER_ITEM_CLICK_ID_BASE: i32 = 0x6F00_0000;
const ADAPTER_ITEM_CLICK_ID_MAX: i32 = 0x6FFF_FFFF;

pub(crate) struct VmHeap {
    pub(crate) next_object_id: u64,
    pub(crate) instance_fields: InstanceFieldStore,
    pub(crate) reference_fields: ReferenceFieldStore,
    pub(crate) static_fields: StaticFieldStore,
    pub(crate) array_entries: ArrayStore,
    pub(crate) enum_values: HashMap<String, EnumRuntimeValue>,
    pub(crate) bootstrap_field_owners: HashMap<String, BootstrapFieldOwner>,
    pub(crate) unsafe_field_offsets: HashMap<i64, DexFieldId>,
    pub(crate) annotation_elements: HashMap<(String, String), DexValue>,
}

impl VmHeap {
    pub(crate) fn new() -> Self {
        Self {
            next_object_id: 1,
            instance_fields: InstanceFieldStore::default(),
            reference_fields: ReferenceFieldStore::default(),
            static_fields: StaticFieldStore::default(),
            array_entries: ArrayStore::default(),
            enum_values: HashMap::new(),
            bootstrap_field_owners: HashMap::new(),
            unsafe_field_offsets: HashMap::new(),
            annotation_elements: HashMap::new(),
        }
    }
}

pub(crate) struct VmState {
    pub(crate) initialized_classes: HashSet<String>,
    pub(crate) initializing_classes: HashMap<String, String>,
    pub(crate) class_initialization_waiters: HashMap<String, Vec<ClassInitializationWaiter>>,
    pub(crate) current_guest_thread: DexValue,
    pub(crate) boot_wall_clock_millis: i64,
    pub(crate) main_thread_uptime_millis: i64,
    pub(crate) next_frame_time_nanos: i64,
    pub(crate) frame_time_taken_since_drive: bool,
    pub(crate) traversal_dispatched_since_drive: bool,
    pub(crate) frame_interval_nanos: i64,
    pub(crate) next_main_thread_sequence: u64,
    pub(crate) main_thread_tasks: Vec<MainThreadTask>,
    pub(crate) handler_loopers: HashMap<String, DexValue>,
    pub(crate) handler_posts: Vec<HandlerPost>,
    pub(crate) choreographer_frame_callbacks: Vec<DexValue>,
    pub(crate) choreographer_delayed_frame_callbacks: Vec<ChoreographerFrameCallback>,
    pub(crate) choreographer_runnable_callbacks: Vec<ChoreographerRunnableCallback>,
    pub(crate) parked_threads: HashMap<String, DexParkedExecution>,
    pub(crate) next_parked_runtime_action_id: u64,
    pub(crate) parked_runtime_actions: HashMap<u64, ParkedRuntimeAction>,
    pub(crate) thread_park_permits: HashSet<String>,
    pub(crate) parked_thread_values: HashMap<String, DexValue>,
    pub(crate) parked_thread_deadlines: HashMap<String, i64>,
    pub(crate) thread_resumes: Vec<ThreadResume>,
}

impl VmState {
    pub(crate) fn new() -> Self {
        Self {
            initialized_classes: HashSet::new(),
            initializing_classes: HashMap::new(),
            class_initialization_waiters: HashMap::new(),
            current_guest_thread: DexValue::Reference(std::rc::Rc::from("Ljava/lang/Thread;:main")),
            boot_wall_clock_millis: current_wall_clock_millis(),
            main_thread_uptime_millis: 0,
            next_frame_time_nanos: super::FRAME_INTERVAL_NANOS,
            frame_time_taken_since_drive: true,
            traversal_dispatched_since_drive: false,
            frame_interval_nanos: super::FRAME_INTERVAL_NANOS,
            next_main_thread_sequence: 1,
            main_thread_tasks: Vec::new(),
            handler_loopers: HashMap::new(),
            handler_posts: Vec::new(),
            choreographer_frame_callbacks: Vec::new(),
            choreographer_delayed_frame_callbacks: Vec::new(),
            choreographer_runnable_callbacks: Vec::new(),
            parked_threads: HashMap::new(),
            next_parked_runtime_action_id: 1,
            parked_runtime_actions: HashMap::new(),
            thread_park_permits: HashSet::new(),
            parked_thread_values: HashMap::new(),
            parked_thread_deadlines: HashMap::new(),
            thread_resumes: Vec::new(),
        }
    }
}

pub(crate) struct TextState {
    pub(crate) string_values: ObjectMap<String>,
    pub(crate) string_builder_values: ObjectMap<String>,
    pub(crate) string_writer_values: HashMap<String, String>,
    pub(crate) string_reader_values: HashMap<String, StringReaderState>,
    pub(crate) spannable_spans: HashMap<String, Vec<SpannableSpanState>>,
    pub(crate) regex_patterns: HashMap<String, String>,
    pub(crate) regex_matchers: HashMap<String, RegexMatcherState>,
    pub(crate) number_format_values: HashMap<String, NumberFormatState>,
    pub(crate) big_decimal_values: HashMap<String, String>,
    pub(crate) big_integer_values: HashMap<String, String>,
    pub(crate) math_context_values: HashMap<String, MathContextRuntimeValue>,
}

impl TextState {
    pub(crate) fn new() -> Self {
        Self {
            string_values: ObjectMap::default(),
            string_builder_values: ObjectMap::default(),
            string_writer_values: HashMap::new(),
            string_reader_values: HashMap::new(),
            spannable_spans: HashMap::new(),
            regex_patterns: HashMap::new(),
            regex_matchers: HashMap::new(),
            number_format_values: HashMap::new(),
            big_decimal_values: HashMap::new(),
            big_integer_values: HashMap::new(),
            math_context_values: HashMap::new(),
        }
    }
}

pub(crate) struct CollectionState {
    pub(crate) map_entries: ObjectMap<crate::fxhash::FxHashMap<String, (DexValue, DexValue)>>,
    pub(crate) map_entry_objects: HashMap<String, (DexValue, DexValue)>,
    pub(crate) list_entries: ObjectMap<Vec<DexValue>>,
    pub(crate) list_sub_lists: ObjectMap<RuntimeSubList>,
    pub(crate) tree_set_comparators: HashMap<String, DexValue>,
    pub(crate) iterator_entries: HashMap<String, Vec<DexValue>>,
    pub(crate) iterator_positions: HashMap<String, usize>,
    pub(crate) iterator_sources: HashMap<String, String>,
    pub(crate) iterator_last_returned_indices: HashMap<String, usize>,
    pub(crate) sparse_array_entries: ObjectMap<Vec<(i32, DexValue)>>,
    pub(crate) json_entries: HashMap<(String, String), DexValue>,
    pub(crate) bundle_entries: HashMap<(String, String), DexValue>,
    pub(crate) content_values_entries: HashMap<(String, String), DexValue>,
    pub(crate) random_seeds: HashMap<String, i64>,
    pub(crate) atomic_boolean_values: ObjectMap<i32>,
    pub(crate) atomic_integer_values: ObjectMap<i32>,
    pub(crate) atomic_reference_values: ObjectMap<DexValue>,
    pub(crate) weak_reference_values: ObjectMap<DexValue>,
}

impl CollectionState {
    pub(crate) fn new() -> Self {
        let mut list_entries = ObjectMap::default();
        for marker in [
            "Ljava/util/List;:collections:emptyList",
            "Ljava/util/Set;:collections:emptySet",
        ] {
            list_entries.insert_value(&DexValue::Reference(std::rc::Rc::from(marker)), Vec::new());
        }
        let mut map_entries = ObjectMap::default();
        map_entries.insert_value(
            &DexValue::Reference(std::rc::Rc::from("Ljava/util/Map;:collections:emptyMap")),
            crate::fxhash::FxHashMap::default(),
        );
        Self {
            map_entries,
            map_entry_objects: HashMap::new(),
            list_entries,
            list_sub_lists: ObjectMap::default(),
            tree_set_comparators: HashMap::new(),
            iterator_entries: HashMap::new(),
            iterator_positions: HashMap::new(),
            iterator_sources: HashMap::new(),
            iterator_last_returned_indices: HashMap::new(),
            sparse_array_entries: ObjectMap::default(),
            json_entries: HashMap::new(),
            bundle_entries: HashMap::new(),
            content_values_entries: HashMap::new(),
            random_seeds: HashMap::new(),
            atomic_boolean_values: ObjectMap::default(),
            atomic_integer_values: ObjectMap::default(),
            atomic_reference_values: ObjectMap::default(),
            weak_reference_values: ObjectMap::default(),
        }
    }
}

pub(crate) struct GraphicsState {
    pub(crate) matrix_values: ObjectMap<AndroidMatrixState>,
    pub(crate) path_ops: ObjectMap<Vec<PathOp>>,
    pub(crate) bitmap_encoded_images: HashMap<String, Vec<u8>>,
    pub(crate) bitmap_canvas_owners: crate::fxhash::FxHashMap<String, String>,
    pub(crate) canvas_draw_ops: ObjectMap<Vec<CanvasDrawOp>>,
    pub(crate) active_canvas_key: Option<String>,
    pub(crate) render_node_draw_ops: ObjectMap<Vec<CanvasDrawOp>>,
    pub(crate) render_node_generations: ObjectMap<u64>,
    pub(crate) view_render_nodes: HashMap<String, DexValue>,
    pub(crate) view_render_node_dirty: HashSet<String>,
    pub(crate) view_render_node_generations: HashMap<String, u64>,
    pub(crate) root_render_nodes: HashMap<String, DexValue>,
    pub(crate) root_render_node_generations: HashMap<String, u64>,
    pub(crate) runtime_canvas_frames: Vec<RuntimeCanvasFrame>,
}

impl GraphicsState {
    pub(crate) fn new() -> Self {
        Self {
            matrix_values: ObjectMap::default(),
            path_ops: ObjectMap::default(),
            bitmap_encoded_images: HashMap::new(),
            bitmap_canvas_owners: crate::fxhash::FxHashMap::default(),
            canvas_draw_ops: ObjectMap::default(),
            active_canvas_key: None,
            render_node_draw_ops: ObjectMap::default(),
            render_node_generations: ObjectMap::default(),
            view_render_nodes: HashMap::new(),
            view_render_node_dirty: HashSet::new(),
            view_render_node_generations: HashMap::new(),
            root_render_nodes: HashMap::new(),
            root_render_node_generations: HashMap::new(),
            runtime_canvas_frames: Vec::new(),
        }
    }
}

pub(crate) struct ViewState {
    // cite: frameworks-base View.java#measure, requestLayout, mMeasureCache
    pub(crate) view_measure_caches: ObjectMap<Vec<(u64, u64)>>,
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

pub(crate) struct AppState {
    pub(crate) activity_stack: Vec<RuntimeActivity>,
    pub(crate) activity_receiver: Option<DexValue>,
    pub(crate) application_instance: Option<DexValue>,
    pub(crate) activity_lifecycle_callbacks: HashMap<String, Vec<DexValue>>,
    pub(crate) component_callbacks: HashMap<String, Vec<DexValue>>,
    pub(crate) intent_extras: HashMap<(String, String), DexValue>,
    pub(crate) future_values: ObjectMap<DexValue>,
    pub(crate) next_future_id: u64,
    pub(crate) intent_filter_actions: HashMap<String, Vec<String>>,
    pub(crate) pending_fragment: Option<DexValue>,
    pub(crate) content_layouts: Vec<i32>,
    pub(crate) inflated_layouts: Vec<i32>,
    pub(crate) dialog_content_layouts: Vec<i32>,
    pub(crate) decor_action_bar: Option<bool>,
    pub(crate) action_bar_title: Option<String>,
    pub(crate) action_bar_nav_icon: Option<i32>,
    pub(crate) action_bar_nav_click: Option<DexValue>,
    pub(crate) action_bar_overflow_open: bool,
    pub(crate) action_bar_present: bool,
    pub(crate) action_bar_home_as_up: bool,
    pub(crate) options_menu: Vec<RuntimeMenuItem>,
    pub(crate) menus: HashMap<String, RuntimeMenu>,
    pub(crate) active_menu_overlays: Vec<RuntimeMenuOverlay>,
    pub(crate) active_dialog_overlays: Vec<RuntimeDialogOverlay>,
    pub(crate) inflated_preferences: Vec<InflatedPreference>,
    pub(crate) host_actions: Vec<DexHostAction>,
}

impl AppState {
    pub(crate) fn new() -> Self {
        Self {
            activity_stack: Vec::new(),
            activity_receiver: None,
            application_instance: None,
            activity_lifecycle_callbacks: HashMap::new(),
            component_callbacks: HashMap::new(),
            intent_extras: HashMap::new(),
            future_values: ObjectMap::default(),
            next_future_id: 1,
            intent_filter_actions: HashMap::new(),
            pending_fragment: None,
            content_layouts: Vec::new(),
            inflated_layouts: Vec::new(),
            dialog_content_layouts: Vec::new(),
            decor_action_bar: None,
            action_bar_title: None,
            action_bar_nav_icon: None,
            action_bar_nav_click: None,
            action_bar_overflow_open: false,
            action_bar_present: false,
            action_bar_home_as_up: false,
            options_menu: Vec::new(),
            menus: HashMap::new(),
            active_menu_overlays: Vec::new(),
            active_dialog_overlays: Vec::new(),
            inflated_preferences: Vec::new(),
            host_actions: Vec::new(),
        }
    }
}

pub(crate) struct ResourcesState {
    pub(crate) themes: HashMap<String, RuntimeTheme>,
    pub(crate) typed_arrays: HashMap<String, RuntimeTypedArray>,
    pub(crate) xml_parsers: HashMap<String, XmlParserState>,
}

impl ResourcesState {
    pub(crate) fn new() -> Self {
        Self {
            themes: HashMap::new(),
            typed_arrays: HashMap::new(),
            xml_parsers: HashMap::new(),
        }
    }
}

pub(crate) struct StorageState {
    pub(crate) sqlite_database_paths: HashMap<String, PathBuf>,
    pub(crate) sqlite_cursors: HashMap<String, SqliteCursorState>,
    // cite: frameworks-base SQLiteProgram.java#bindString, bindLong
    pub(crate) sqlite_bind_values: HashMap<(String, usize), DexValue>,
    // cite: frameworks-base SQLiteStatement.java#SQLiteStatement
    // cite: frameworks-base SQLiteProgram.java#mSql
    pub(crate) sqlite_statement_sql: HashMap<String, String>,
    pub(crate) sqlite_statement_database: HashMap<String, DexValue>,
    // cite: frameworks-base SQLiteOpenHelper.java#getDatabaseLocked, mDatabase
    pub(crate) sqlite_open_helpers_opened: HashSet<String>,
    pub(crate) shared_preferences_entries: HashMap<(String, String), DexValue>,
    pub(crate) shared_preferences_storage_kinds:
        HashMap<String, crate::guest_filesystem::PrivateStorageKind>,
    pub(crate) shared_preferences_editors: HashMap<String, SharedPreferencesEditorState>,
    pub(crate) context_storage_kinds: HashMap<String, crate::guest_filesystem::PrivateStorageKind>,
}

impl StorageState {
    pub(crate) fn new() -> Self {
        Self {
            sqlite_database_paths: HashMap::new(),
            sqlite_cursors: HashMap::new(),
            sqlite_bind_values: HashMap::new(),
            sqlite_statement_sql: HashMap::new(),
            sqlite_statement_database: HashMap::new(),
            sqlite_open_helpers_opened: HashSet::new(),
            shared_preferences_entries: HashMap::new(),
            shared_preferences_storage_kinds: HashMap::new(),
            shared_preferences_editors: HashMap::new(),
            context_storage_kinds: HashMap::new(),
        }
    }
}

pub(crate) struct IoNetState {
    pub(crate) input_stream_values: HashMap<String, InputStreamState>,
    pub(crate) sax_attributes: HashMap<String, Vec<(String, String)>>,
}

impl IoNetState {
    pub(crate) fn new() -> Self {
        Self {
            input_stream_values: HashMap::new(),
            sax_attributes: HashMap::new(),
        }
    }
}

pub(crate) struct FrameworkState {
    pub(crate) text: TextState,
    pub(crate) collections: CollectionState,
    pub(crate) graphics: GraphicsState,
    pub(crate) view: ViewState,
    pub(crate) app: AppState,
    pub(crate) resources: ResourcesState,
    pub(crate) storage: StorageState,
    pub(crate) io_net: IoNetState,
}

impl FrameworkState {
    pub(crate) fn new() -> Self {
        Self {
            text: TextState::new(),
            collections: CollectionState::new(),
            graphics: GraphicsState::new(),
            view: ViewState::new(),
            app: AppState::new(),
            resources: ResourcesState::new(),
            storage: StorageState::new(),
            io_net: IoNetState::new(),
        }
    }
}

pub(crate) struct DexRuntimeState {
    pub(crate) heap: VmHeap,
    pub(crate) vm: VmState,
    pub(crate) framework: FrameworkState,
}

impl DexRuntimeState {
    pub(super) fn allocate_adapter_item_click_id(&mut self) -> i32 {
        let id = self.framework.view.next_adapter_item_click_id;
        self.framework.view.next_adapter_item_click_id = if id >= ADAPTER_ITEM_CLICK_ID_MAX {
            ADAPTER_ITEM_CLICK_ID_BASE
        } else {
            id + 1
        };
        id
    }

    pub(super) fn field(&self, owner_key: &str, field_signature: &str) -> Option<DexValue> {
        match parse_owner(owner_key)? {
            Ok(id) => self.heap.instance_fields.object_field(id, field_signature),
            Err(reference) => self
                .heap
                .reference_fields
                .reference_field(reference, field_signature)
                .cloned(),
        }
    }

    pub(super) fn value_field(&self, object: &DexValue, field_signature: &str) -> Option<DexValue> {
        match object {
            DexValue::Object(object) => self
                .heap
                .instance_fields
                .object_field(object.id, field_signature),
            DexValue::Reference(reference) => self
                .heap
                .reference_fields
                .reference_field(reference, field_signature)
                .cloned(),
            _ => None,
        }
    }

    pub(super) fn value_field_cached(
        &self,
        object: &DexValue,
        field_signature: &str,
        ic: &mut Option<(u32, u16)>,
    ) -> Option<DexValue> {
        match object {
            DexValue::Object(object) => {
                self.heap
                    .instance_fields
                    .object_field_cached(object.id, field_signature, ic)
            }
            DexValue::Reference(reference) => self
                .heap
                .reference_fields
                .reference_field(reference, field_signature)
                .cloned(),
            _ => None,
        }
    }

    pub(super) fn set_field(&mut self, owner_key: &str, field_signature: &str, value: DexValue) {
        match parse_owner(owner_key) {
            Some(Ok(id)) => {
                let mut ic = None;
                self.heap.instance_fields.set_object_field_cached(
                    id,
                    field_signature,
                    value,
                    &mut ic,
                );
            }
            Some(Err(reference)) => {
                let reference = reference.to_owned();
                self.heap
                    .reference_fields
                    .set_reference_field(&reference, field_signature, value);
            }
            None => {}
        }
    }

    pub(crate) fn remove_field(
        &mut self,
        owner_key: &str,
        field_signature: &str,
    ) -> Option<DexValue> {
        match parse_owner(owner_key)? {
            Ok(id) => self
                .heap
                .instance_fields
                .remove_object_field(id, field_signature),
            Err(reference) => self
                .heap
                .reference_fields
                .remove_reference_field(reference, field_signature),
        }
    }

    pub(super) fn insert_field(
        &mut self,
        key: (String, String),
        value: DexValue,
    ) -> Option<DexValue> {
        let previous = self.field(&key.0, &key.1);
        self.set_field(&key.0, &key.1, value);
        previous
    }

    pub(super) fn fields_of(&self, owner_key: &str) -> Option<FieldsView<'_>> {
        match parse_owner(owner_key)? {
            Ok(id) => self.heap.instance_fields.fields_of_object(id),
            Err(reference) => self.heap.reference_fields.fields_of_reference(reference),
        }
    }

    pub(super) fn iter_owners_with_any_field<'a>(
        &'a self,
        field_signatures: &'a [&'a str],
    ) -> impl Iterator<Item = (OwnerRef<'a>, FieldsView<'a>)> + 'a {
        self.heap
            .instance_fields
            .iter_objects_with_any_field(field_signatures)
            .chain(
                self.heap
                    .reference_fields
                    .iter_references_with_any_field(field_signatures)
                    .map(|(reference, fields)| (OwnerRef::Reference(reference), fields)),
            )
    }

    pub(super) fn iter_reference_fields(&self) -> impl Iterator<Item = (&str, FieldsView<'_>)> {
        self.heap.reference_fields.iter_references()
    }

    pub(super) fn new() -> Self {
        Self {
            heap: VmHeap::new(),
            vm: VmState::new(),
            framework: FrameworkState::new(),
        }
    }

    pub(super) fn take_main_thread_work_with_limit(
        &mut self,
        include_frame_callbacks: bool,
        max_work_items: Option<usize>,
    ) -> MainThreadWork {
        self.resume_expired_parked_threads();
        let mut remaining = max_work_items.unwrap_or(usize::MAX);
        let mut immediate_handler_posts = Vec::new();
        let mut delayed_handler_posts = Vec::new();

        for post in self.vm.handler_posts.drain(..) {
            if post.due_time_millis <= self.vm.main_thread_uptime_millis {
                immediate_handler_posts.push(post);
            } else {
                delayed_handler_posts.push(post);
            }
        }

        self.vm.handler_posts = delayed_handler_posts;
        immediate_handler_posts.sort_by(handler_post_dispatch_order);

        let tasks = take_limited(&mut self.vm.main_thread_tasks, remaining);
        remaining = remaining.saturating_sub(tasks.len());
        let handler_posts = take_limited(&mut immediate_handler_posts, remaining);
        remaining = remaining.saturating_sub(handler_posts.len());
        immediate_handler_posts.extend(std::mem::take(&mut self.vm.handler_posts));
        self.vm.handler_posts = immediate_handler_posts;
        let thread_resumes = take_limited(&mut self.vm.thread_resumes, remaining);
        remaining = remaining.saturating_sub(thread_resumes.len());
        let choreographer_callbacks = if include_frame_callbacks
            && tasks.is_empty()
            && handler_posts.is_empty()
            && thread_resumes.is_empty()
        {
            self.take_due_choreographer_runnable_callbacks(remaining)
        } else {
            Vec::new()
        };
        remaining = remaining.saturating_sub(choreographer_callbacks.len());
        let delayed_frame_callbacks = if include_frame_callbacks
            && tasks.is_empty()
            && handler_posts.is_empty()
            && thread_resumes.is_empty()
        {
            self.take_due_choreographer_frame_callbacks(remaining)
        } else {
            Vec::new()
        };
        remaining = remaining.saturating_sub(delayed_frame_callbacks.len());
        let frame_callbacks = if include_frame_callbacks
            && tasks.is_empty()
            && handler_posts.is_empty()
            && thread_resumes.is_empty()
        {
            let mut callbacks = delayed_frame_callbacks;
            callbacks.extend(take_limited(
                &mut self.vm.choreographer_frame_callbacks,
                remaining,
            ));
            callbacks
        } else {
            Vec::new()
        };

        MainThreadWork {
            tasks,
            handler_posts,
            choreographer_callbacks,
            frame_callbacks,
            thread_resumes,
        }
    }

    fn take_due_choreographer_runnable_callbacks(
        &mut self,
        max_items: usize,
    ) -> Vec<ChoreographerRunnableCallback> {
        if max_items == 0 {
            return Vec::new();
        }

        let mut due = Vec::new();
        let mut pending = Vec::new();
        for callback in self.vm.choreographer_runnable_callbacks.drain(..) {
            if callback.due_time_millis <= self.vm.main_thread_uptime_millis {
                due.push(callback);
            } else {
                pending.push(callback);
            }
        }
        due.sort_by(choreographer_runnable_callback_dispatch_order);
        let mut selected = take_limited(&mut due, max_items);
        due.extend(pending);
        self.vm.choreographer_runnable_callbacks = due;
        selected.shrink_to_fit();
        selected
    }

    fn take_due_choreographer_frame_callbacks(&mut self, max_items: usize) -> Vec<DexValue> {
        if max_items == 0 {
            return Vec::new();
        }

        let mut due = Vec::new();
        let mut pending = Vec::new();
        for callback in self.vm.choreographer_delayed_frame_callbacks.drain(..) {
            if callback.due_time_millis <= self.vm.main_thread_uptime_millis {
                due.push(callback);
            } else {
                pending.push(callback);
            }
        }
        due.sort_by(choreographer_frame_callback_dispatch_order);
        let selected = take_limited(&mut due, max_items)
            .into_iter()
            .map(|callback| callback.callback)
            .collect();
        due.extend(pending);
        self.vm.choreographer_delayed_frame_callbacks = due;
        selected
    }

    pub(super) fn take_frame_time_nanos(&mut self) -> i64 {
        let frame_time_nanos = self.vm.next_frame_time_nanos;
        self.vm.next_frame_time_nanos = self
            .vm
            .next_frame_time_nanos
            .saturating_add(self.vm.frame_interval_nanos);
        self.vm.frame_time_taken_since_drive = true;
        frame_time_nanos
    }

    pub(super) fn begin_driven_frame(&mut self, skipped_intervals: i64) {
        self.advance_frame_clock_by_skipped_intervals(skipped_intervals);
        self.vm.frame_time_taken_since_drive = false;
        self.vm.traversal_dispatched_since_drive = false;
    }

    // cite: frameworks-base SystemClock.java#uptimeMillis
    pub(super) fn finish_driven_frame(&mut self) {
        if self.vm.frame_time_taken_since_drive {
            return;
        }
        let frame_time_nanos = self.take_frame_time_nanos();
        self.advance_main_thread_uptime_to_frame(frame_time_nanos);
    }

    pub(super) fn has_delayed_handler_posts(&self) -> bool {
        !self.vm.handler_posts.is_empty()
            || !self.vm.parked_thread_deadlines.is_empty()
            || !self.vm.choreographer_delayed_frame_callbacks.is_empty()
            || !self.vm.choreographer_runnable_callbacks.is_empty()
    }

    #[cfg(test)]
    pub(super) fn frame_interval_nanos(&self) -> i64 {
        self.vm.frame_interval_nanos
    }

    pub(super) fn frame_interval_millis_ceil(&self) -> i64 {
        (self.vm.frame_interval_nanos + 999_999) / 1_000_000
    }

    pub(super) fn set_frame_interval_nanos(&mut self, frame_interval_nanos: i64) {
        assert!(
            frame_interval_nanos > 0,
            "frame interval must be positive, got {frame_interval_nanos}"
        );
        if self.vm.next_frame_time_nanos == self.vm.frame_interval_nanos {
            self.vm.next_frame_time_nanos = frame_interval_nanos;
        }
        self.vm.frame_interval_nanos = frame_interval_nanos;
    }

    pub(super) fn advance_frame_clock_by_skipped_intervals(&mut self, skipped_intervals: i64) {
        if skipped_intervals <= 0 {
            return;
        }
        let advance = skipped_intervals.saturating_mul(self.vm.frame_interval_nanos);
        self.vm.next_frame_time_nanos = self.vm.next_frame_time_nanos.saturating_add(advance);
    }

    pub(crate) fn current_wall_clock_millis(&self) -> i64 {
        self.vm
            .boot_wall_clock_millis
            .saturating_add(self.vm.main_thread_uptime_millis)
    }

    pub(crate) fn current_monotonic_time_nanos(&self) -> i64 {
        let uptime_nanos = self.vm.main_thread_uptime_millis.saturating_mul(1_000_000);
        let last_frame_time_nanos = self
            .vm
            .next_frame_time_nanos
            .saturating_sub(self.vm.frame_interval_nanos);

        uptime_nanos.max(last_frame_time_nanos)
    }

    pub(super) fn advance_main_thread_uptime_to_frame(&mut self, frame_time_nanos: i64) {
        let frame_time_millis = frame_time_nanos.div_euclid(1_000_000);
        if frame_time_millis > self.vm.main_thread_uptime_millis {
            self.vm.main_thread_uptime_millis = frame_time_millis;
        }
    }

    pub(super) fn advance_main_thread_uptime_to_next_timed_event(
        &mut self,
        max_wait_millis: i64,
    ) -> bool {
        let next_post_due_millis = self
            .vm
            .handler_posts
            .iter()
            .map(|post| post.due_time_millis)
            .min();
        let next_park_deadline_millis = self.vm.parked_thread_deadlines.values().copied().min();
        let next_choreographer_frame_millis = self
            .vm
            .choreographer_delayed_frame_callbacks
            .iter()
            .map(|callback| callback.due_time_millis)
            .min();
        let next_choreographer_runnable_millis = self
            .vm
            .choreographer_runnable_callbacks
            .iter()
            .map(|callback| callback.due_time_millis)
            .min();
        let next_due_time_millis = [
            next_post_due_millis,
            next_park_deadline_millis,
            next_choreographer_frame_millis,
            next_choreographer_runnable_millis,
        ]
        .into_iter()
        .flatten()
        .min();
        let Some(next_due_time_millis) = next_due_time_millis else {
            return false;
        };

        if next_due_time_millis <= self.vm.main_thread_uptime_millis {
            return false;
        }

        if next_due_time_millis - self.vm.main_thread_uptime_millis > max_wait_millis {
            return false;
        }

        self.vm.main_thread_uptime_millis = next_due_time_millis;
        true
    }

    pub(super) fn main_thread_is_idle(&self) -> bool {
        !self.has_pending_main_work()
    }

    pub(super) fn register_parked_runtime_action(&mut self, action: ParkedRuntimeAction) -> u64 {
        let action_id = self.vm.next_parked_runtime_action_id;
        self.vm.next_parked_runtime_action_id =
            self.vm.next_parked_runtime_action_id.wrapping_add(1);
        self.vm.parked_runtime_actions.insert(action_id, action);
        action_id
    }

    pub(super) fn take_parked_runtime_action(
        &mut self,
        action_id: u64,
    ) -> Option<ParkedRuntimeAction> {
        self.vm.parked_runtime_actions.remove(&action_id)
    }

    pub(super) fn complete_class_initialization(&mut self, class_descriptor: &str) {
        self.vm.initializing_classes.remove(class_descriptor);
        self.vm
            .initialized_classes
            .insert(class_descriptor.to_owned());
        self.resume_class_initialization_waiters(class_descriptor);
    }

    pub(super) fn abort_class_initialization(&mut self, class_descriptor: &str) {
        self.vm.initializing_classes.remove(class_descriptor);
        self.resume_class_initialization_waiters(class_descriptor);
    }

    fn resume_class_initialization_waiters(&mut self, class_descriptor: &str) {
        let Some(waiters) = self
            .vm
            .class_initialization_waiters
            .remove(class_descriptor)
        else {
            return;
        };
        self.vm
            .thread_resumes
            .extend(waiters.into_iter().map(|waiter| ThreadResume {
                thread: waiter.thread,
                execution: waiter.execution,
            }));
    }

    pub(super) fn discard_parked_runtime_actions(&mut self, execution: &DexParkedExecution) {
        for action_id in execution.runtime_action_ids() {
            let Some(action) = self.vm.parked_runtime_actions.remove(&action_id) else {
                continue;
            };
            match action {
                ParkedRuntimeAction::ContinueClassInitialization(continuation) => {
                    self.abort_class_initialization(&continuation.class_descriptor);
                }
                ParkedRuntimeAction::FinishClassInitialization(class_descriptor) => {
                    self.abort_class_initialization(&class_descriptor);
                }
                ParkedRuntimeAction::InvokeExactVoid { .. }
                | ParkedRuntimeAction::InvokeBuiltinVoid { .. } => {}
            }
        }
    }

    // cite: libcore LockSupport.java#park, unpark
    pub(super) fn store_parked_thread(
        &mut self,
        thread: &DexValue,
        execution: DexParkedExecution,
    ) -> Option<()> {
        if let Some(class_descriptor) = execution.waiting_class_descriptor().map(str::to_owned) {
            self.vm
                .class_initialization_waiters
                .entry(class_descriptor)
                .or_default()
                .push(ClassInitializationWaiter {
                    thread: thread.clone(),
                    execution,
                });
            return Some(());
        }
        let key = thread_storage_key(thread)?;
        if self.vm.thread_park_permits.remove(&key) {
            self.vm.thread_resumes.push(ThreadResume {
                thread: thread.clone(),
                execution,
            });
            return Some(());
        }
        // cite: libcore LockSupport.java#parkNanos
        if let Some(nanos) = execution.park_timeout_nanos() {
            let deadline = self
                .vm
                .main_thread_uptime_millis
                .saturating_add(nanos.max(0) / 1_000_000);
            self.vm
                .parked_thread_deadlines
                .insert(key.clone(), deadline);
        }
        self.vm
            .parked_thread_values
            .insert(key.clone(), thread.clone());
        self.vm.parked_threads.insert(key, execution);
        Some(())
    }

    pub(super) fn resume_expired_parked_threads(&mut self) {
        let expired: Vec<String> = self
            .vm
            .parked_thread_deadlines
            .iter()
            .filter(|(_, deadline)| **deadline <= self.vm.main_thread_uptime_millis)
            .map(|(key, _)| key.clone())
            .collect();
        for key in expired {
            self.vm.parked_thread_deadlines.remove(&key);
            let Some(execution) = self.vm.parked_threads.remove(&key) else {
                continue;
            };
            let Some(thread) = self.vm.parked_thread_values.remove(&key) else {
                continue;
            };
            self.vm
                .thread_resumes
                .push(ThreadResume { thread, execution });
        }
    }

    // cite: libcore LockSupport.java#unpark
    pub(super) fn unpark_thread(&mut self, thread: &DexValue) -> Option<bool> {
        let key = thread_storage_key(thread)?;
        let Some(execution) = self.vm.parked_threads.remove(&key) else {
            self.vm.thread_park_permits.insert(key);
            return Some(false);
        };
        self.vm.parked_thread_deadlines.remove(&key);
        self.vm.parked_thread_values.remove(&key);

        self.vm.thread_resumes.push(ThreadResume {
            thread: thread.clone(),
            execution,
        });
        Some(true)
    }

    pub(super) fn post_main_thread_task(&mut self, task: MainThreadTask) {
        self.vm.main_thread_tasks.push(task);
    }

    pub(crate) fn post_handler_runnable(
        &mut self,
        handler_key: String,
        runnable: DexValue,
        delay_millis: i64,
        at_front: bool,
    ) {
        let sequence = self.vm.next_main_thread_sequence;
        self.vm.next_main_thread_sequence += 1;
        let due_time_millis = self.vm.main_thread_uptime_millis + delay_millis.max(0);
        let post = HandlerPost {
            handler_key,
            runnable,
            delay_millis,
            due_time_millis,
            sequence,
            at_front,
        };
        if at_front {
            self.vm.handler_posts.insert(0, post);
        } else {
            self.vm.handler_posts.push(post);
        }
    }

    pub(crate) fn post_choreographer_frame_callback(
        &mut self,
        callback: DexValue,
        delay_millis: i64,
    ) {
        if delay_millis <= 0 {
            self.vm.choreographer_frame_callbacks.push(callback);
            return;
        }

        let sequence = self.vm.next_main_thread_sequence;
        self.vm.next_main_thread_sequence += 1;
        self.vm
            .choreographer_delayed_frame_callbacks
            .push(ChoreographerFrameCallback {
                callback,
                due_time_millis: self.vm.main_thread_uptime_millis + delay_millis,
                sequence,
            });
    }

    pub(crate) fn remove_choreographer_frame_callback(&mut self, callback: &DexValue) {
        let callback_key = map_identity_key(callback);
        self.vm
            .choreographer_frame_callbacks
            .retain(|registered| map_identity_key(registered) != callback_key);
        self.vm
            .choreographer_delayed_frame_callbacks
            .retain(|registered| map_identity_key(&registered.callback) != callback_key);
    }

    pub(super) fn post_choreographer_runnable_callback(
        &mut self,
        callback_type: i32,
        action: DexValue,
        token: DexValue,
        delay_millis: i64,
    ) {
        let sequence = self.vm.next_main_thread_sequence;
        self.vm.next_main_thread_sequence += 1;
        self.vm
            .choreographer_runnable_callbacks
            .push(ChoreographerRunnableCallback {
                callback_type,
                action,
                token,
                due_time_millis: self.vm.main_thread_uptime_millis + delay_millis.max(0),
                sequence,
            });
    }

    pub(super) fn remove_choreographer_runnable_callbacks(
        &mut self,
        callback_type: i32,
        action: &DexValue,
        token: &DexValue,
    ) {
        let action_key = runtime_value_is_object_like(action).then(|| map_identity_key(action));
        let token_key = runtime_value_is_object_like(token).then(|| map_identity_key(token));
        self.vm.choreographer_runnable_callbacks.retain(|callback| {
            if callback.callback_type != callback_type {
                return true;
            }
            let action_matches = match action_key.as_ref() {
                Some(key) => map_identity_key(&callback.action) == *key,
                None => true,
            };
            let token_matches = match token_key.as_ref() {
                Some(key) => map_identity_key(&callback.token) == *key,
                None => true,
            };
            !(action_matches && token_matches)
        });
    }

    pub(super) fn request_layout_traversal(&mut self) {
        self.framework.view.traversal_request.layout_requested = true;
        self.framework.view.traversal_request.draw_requested = true;
    }

    pub(super) fn request_draw_traversal(&mut self) {
        self.framework.view.traversal_request.draw_requested = true;
    }

    pub(super) fn has_traversal_request(&self) -> bool {
        self.framework.view.traversal_request.layout_requested
            || self.framework.view.traversal_request.draw_requested
    }

    pub(super) fn has_dispatchable_traversal_request(&self) -> bool {
        self.has_traversal_request() && !self.vm.traversal_dispatched_since_drive
    }

    // cite: frameworks-base ViewRootImpl.java#scheduleTraversals
    // cite: androidx AndroidUiDispatcher.android.kt#postFrameCallback
    pub(super) fn next_wake_delay_millis(&self) -> Option<i64> {
        if self.has_traversal_request()
            || !self.vm.main_thread_tasks.is_empty()
            || !self.vm.thread_resumes.is_empty()
            || !self.vm.choreographer_frame_callbacks.is_empty()
            || self.has_due_choreographer_frame_work()
        {
            return Some(0);
        }

        let frame_interval = self.frame_interval_millis_ceil();
        let now = self.vm.main_thread_uptime_millis;
        let mut earliest: Option<i64> = None;
        for post in &self.vm.handler_posts {
            let delay = post.due_time_millis.saturating_sub(now).max(0);
            earliest = Some(earliest.map_or(delay, |current| current.min(delay)));
        }
        for deadline in self.vm.parked_thread_deadlines.values() {
            let delay = deadline.saturating_sub(now).max(0);
            earliest = Some(earliest.map_or(delay, |current| current.min(delay)));
        }
        for callback in &self.vm.choreographer_delayed_frame_callbacks {
            let delay = callback.due_time_millis.saturating_sub(now).max(0);
            earliest = Some(earliest.map_or(delay, |current| current.min(delay)));
        }
        for callback in &self.vm.choreographer_runnable_callbacks {
            let delay = callback.due_time_millis.saturating_sub(now).max(0);
            earliest = Some(earliest.map_or(delay, |current| current.min(delay)));
        }

        match earliest {
            Some(delay) if delay <= frame_interval => Some(0),
            Some(delay) => Some(delay),
            None => None,
        }
    }

    fn has_due_choreographer_frame_work(&self) -> bool {
        self.vm
            .choreographer_delayed_frame_callbacks
            .iter()
            .any(|callback| callback.due_time_millis <= self.vm.main_thread_uptime_millis)
            || self
                .vm
                .choreographer_runnable_callbacks
                .iter()
                .any(|callback| callback.due_time_millis <= self.vm.main_thread_uptime_millis)
    }

    pub(super) fn has_pending_non_frame_main_work(&self) -> bool {
        let horizon = self
            .vm
            .main_thread_uptime_millis
            .saturating_add(self.frame_interval_millis_ceil());
        self.has_traversal_request()
            || !self.vm.main_thread_tasks.is_empty()
            || !self.vm.thread_resumes.is_empty()
            || self
                .vm
                .handler_posts
                .iter()
                .any(|post| post.due_time_millis <= horizon)
            || self
                .vm
                .parked_thread_deadlines
                .values()
                .any(|deadline| *deadline <= horizon)
    }

    pub(super) fn has_pending_main_work(&self) -> bool {
        self.has_pending_non_frame_main_work()
            || !self.vm.choreographer_frame_callbacks.is_empty()
            || self.has_due_choreographer_frame_work()
    }

    pub(super) fn take_traversal_request(&mut self) -> Option<TraversalRequest> {
        if self.vm.traversal_dispatched_since_drive {
            return None;
        }

        let request = std::mem::take(&mut self.framework.view.traversal_request);
        if !request.layout_requested && !request.draw_requested {
            return None;
        }

        self.vm.traversal_dispatched_since_drive = true;
        Some(request)
    }
}

fn take_limited<T>(items: &mut Vec<T>, max_items: usize) -> Vec<T> {
    if max_items == 0 {
        return Vec::new();
    }
    if items.len() <= max_items {
        return std::mem::take(items);
    }

    let remaining = items.split_off(max_items);
    std::mem::replace(items, remaining)
}

pub(crate) fn current_wall_clock_millis() -> i64 {
    let Ok(duration) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return 0;
    };

    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RuntimeTheme {
    pub(super) styles: Vec<RuntimeThemeStyle>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeThemeStyle {
    pub(super) resource_id: u32,
    pub(super) force: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RuntimeTypedArray {
    pub(super) values: HashMap<i32, ResourcePrimitive>,
}

// cite: art array.h#Array, PrimitiveArray
// cite: art object_array.h#ObjectArray
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AndroidMatrixState {
    pub(super) values: [f32; 9],
}

impl AndroidMatrixState {
    pub(super) fn identity() -> Self {
        Self {
            values: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SharedPreferencesEditorState {
    pub(super) preferences_key: String,
    pub(super) clear_first: bool,
    pub(super) changes: Vec<SharedPreferencesEditorChange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InputStreamState {
    pub(crate) bytes: Vec<u8>,
    pub(crate) position: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NumberFormatState {
    pub(crate) minimum_fraction_digits: u32,
    pub(crate) maximum_fraction_digits: u32,
    pub(crate) grouping_used: bool,
}

impl Default for NumberFormatState {
    fn default() -> Self {
        Self {
            minimum_fraction_digits: 0,
            maximum_fraction_digits: 3,
            grouping_used: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SharedPreferencesEditorChange {
    Put { key: String, value: DexValue },
    Remove { key: String },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StringReaderState {
    pub(super) units: Vec<u16>,
    pub(super) position: usize,
    pub(super) closed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SpannableSpanState {
    pub(crate) value: DexValue,
    pub(crate) start: i32,
    pub(crate) end: i32,
    pub(crate) flags: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct XmlParserState {
    pub(super) resource_id: i32,
    pub(super) events: Vec<XmlEvent>,
    pub(super) position: XmlParserPosition,
    pub(super) closed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeMenu {
    pub(super) resource_id: i32,
    pub(super) items: Vec<RuntimeMenuItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeMenuItem {
    pub(super) item_id: i32,
    pub(super) title: String,
    pub(super) enabled: bool,
    pub(super) visible: bool,
    pub(super) on_click: Option<String>,
    pub(super) icon_resource: Option<i32>,
    pub(super) show_as_action: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InflatedPreference {
    pub(super) key: Option<String>,
    pub(super) title: String,
    pub(super) summary: Option<String>,
    pub(super) icon_resource_id: Option<u32>,
    pub(super) class_descriptor: String,
    pub(super) kind: crate::dex_run::DexPreferenceKind,
    pub(super) depth: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RuntimeMenuOverlay {
    pub(super) popup_key: String,
    pub(super) anchor_view_id: Option<i32>,
    pub(super) list_view: DexValue,
    pub(super) items: Vec<RuntimeMenuOverlayItem>,
    pub(super) menu_item_click_listener: Option<DexValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeMenuOverlayItem {
    pub(super) item_id: i32,
    pub(super) title: String,
    pub(super) enabled: bool,
    pub(super) position: i32,
    pub(super) on_click: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeDialogOverlay {
    pub(super) dialog_key: String,
    pub(super) title: Option<String>,
    pub(super) content_layouts: Vec<i32>,
    pub(super) items: Vec<RuntimeDialogItem>,
    pub(super) buttons: Vec<RuntimeDialogButton>,
    pub(super) input_value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeDialogItem {
    pub(super) text: String,
    pub(super) enabled: bool,
    pub(super) selected: bool,
    pub(super) action: RuntimeDialogItemAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RuntimeDialogItemAction {
    ListPreferenceValue {
        preference_key: String,
        value: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeDialogButton {
    pub(super) text: String,
    pub(super) enabled: bool,
    pub(super) action: RuntimeDialogButtonAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RuntimeDialogButtonAction {
    Dismiss,
    CommitEditTextPreference { preference_key: String },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RuntimeActivity {
    pub(super) class_descriptor: String,
    pub(super) receiver: DexValue,
    pub(super) method_signature: String,
    pub(super) result: String,
    pub(super) object_start: u64,
    pub(super) content_layout_start: usize,
    pub(super) inflated_layout_start: usize,
    pub(super) initial_inflated_layout_end: usize,
    pub(super) dialog_content_layout_start: usize,
    pub(super) runtime_view_root_start: usize,
    pub(super) view_lookup_start: usize,
    pub(super) saved_chrome: Option<SavedActivityChrome>,
    pub(super) result_target: Option<(DexValue, i32)>,
    pub(super) result_code: i32,
    pub(super) result_intent: Option<DexValue>,
    // cite: frameworks-base ActivityThread.java#performLaunchActivity
    pub(super) adapter_rows_snapshot: HashMap<i32, DexAdapterRows>,
    pub(super) adapter_item_clicks_snapshot: HashMap<i32, AdapterItemClick>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SavedActivityChrome {
    pub(super) action_bar_title: Option<String>,
    pub(super) action_bar_nav_icon: Option<i32>,
    pub(super) action_bar_nav_click: Option<DexValue>,
    pub(super) action_bar_present: bool,
    pub(super) action_bar_home_as_up: bool,
    pub(super) options_menu: Vec<RuntimeMenuItem>,
    pub(super) inflated_preferences: Vec<InflatedPreference>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum XmlParserPosition {
    StartDocument,
    Event(usize),
    EndDocument,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum MainThreadTask {
    LaunchActivity { class_descriptor: String },
    InvalidateOptionsMenu { activity: DexValue },
    StartThread { thread: DexValue },
}

fn handler_post_dispatch_order(left: &HandlerPost, right: &HandlerPost) -> std::cmp::Ordering {
    match (left.at_front, right.at_front) {
        (true, true) => right.sequence.cmp(&left.sequence),
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        (false, false) => left.sequence.cmp(&right.sequence),
    }
}

fn choreographer_frame_callback_dispatch_order(
    left: &ChoreographerFrameCallback,
    right: &ChoreographerFrameCallback,
) -> std::cmp::Ordering {
    left.due_time_millis
        .cmp(&right.due_time_millis)
        .then_with(|| left.sequence.cmp(&right.sequence))
}

fn choreographer_runnable_callback_dispatch_order(
    left: &ChoreographerRunnableCallback,
    right: &ChoreographerRunnableCallback,
) -> std::cmp::Ordering {
    left.callback_type
        .cmp(&right.callback_type)
        .then_with(|| left.due_time_millis.cmp(&right.due_time_millis))
        .then_with(|| left.sequence.cmp(&right.sequence))
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HandlerPost {
    pub(super) handler_key: String,
    pub(super) runnable: DexValue,
    pub(super) delay_millis: i64,
    pub(super) due_time_millis: i64,
    pub(super) sequence: u64,
    pub(super) at_front: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChoreographerFrameCallback {
    pub(super) callback: DexValue,
    pub(super) due_time_millis: i64,
    pub(super) sequence: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChoreographerRunnableCallback {
    pub(super) callback_type: i32,
    pub(super) action: DexValue,
    pub(super) token: DexValue,
    pub(super) due_time_millis: i64,
    pub(super) sequence: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MainThreadWork {
    pub(super) tasks: Vec<MainThreadTask>,
    pub(super) handler_posts: Vec<HandlerPost>,
    pub(super) choreographer_callbacks: Vec<ChoreographerRunnableCallback>,
    pub(super) frame_callbacks: Vec<DexValue>,
    pub(super) thread_resumes: Vec<ThreadResume>,
}

fn runtime_value_is_object_like(value: &DexValue) -> bool {
    matches!(value, DexValue::Object(_) | DexValue::Reference(_))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ClassInitializationContinuation {
    pub(super) class_descriptor: String,
    pub(super) default_interfaces: Vec<String>,
    pub(super) next_interface_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ParkedRuntimeAction {
    ContinueClassInitialization(ClassInitializationContinuation),
    FinishClassInitialization(String),
    InvokeExactVoid {
        method: DexMethodId,
        arguments: Vec<DexValue>,
    },
    InvokeBuiltinVoid {
        method: DexMethodId,
        invocation: DexInvocation,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ThreadResume {
    pub(super) thread: DexValue,
    pub(super) execution: DexParkedExecution,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClassInitializationWaiter {
    pub(super) thread: DexValue,
    pub(super) execution: DexParkedExecution,
}

fn thread_storage_key(thread: &DexValue) -> Option<String> {
    match thread {
        DexValue::Object(object) => {
            Some(format!("object:{}:{}", object.id, object.class_descriptor))
        }
        DexValue::Reference(reference) => Some(format!("reference:{reference}")),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct TraversalRequest {
    pub(super) layout_requested: bool,
    pub(super) draw_requested: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeCanvasFrame {
    pub(super) root_view_key: String,
    pub(super) class_descriptor: String,
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) canvas_key: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CanvasDrawOp {
    Save,
    Restore,
    Translate {
        dx: f32,
        dy: f32,
    },
    Scale {
        sx: f32,
        sy: f32,
    },
    Rotate {
        degrees: f32,
    },
    ConcatMatrix {
        matrix: DexValue,
    },
    ClipRect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        op: DexValue,
    },
    ClipPath {
        ops: Vec<PathOp>,
        op: DexValue,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        paint: DexValue,
    },
    Rect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        paint: DexValue,
    },
    Circle {
        cx: f32,
        cy: f32,
        radius: f32,
        paint: DexValue,
    },
    RoundRect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        rx: f32,
        ry: f32,
        paint: DexValue,
    },
    TextLayout {
        text: String,
        paint: DexValue,
        layout: DexValue,
    },
    Path {
        ops: Vec<PathOp>,
        paint: DexValue,
    },
    Bitmap {
        bitmap: DexValue,
        source: DexValue,
        destination: DexValue,
        paint: DexValue,
    },
    RenderNode {
        render_node: DexValue,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PathOp {
    MoveTo {
        x: f32,
        y: f32,
    },
    LineTo {
        x: f32,
        y: f32,
    },
    RLineTo {
        dx: f32,
        dy: f32,
    },
    QuadTo {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
    CubicTo {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
    },
    RCubicTo {
        dx1: f32,
        dy1: f32,
        dx2: f32,
        dy2: f32,
        dx3: f32,
        dy3: f32,
    },
    BooleanOp {
        left: Vec<PathOp>,
        right: Vec<PathOp>,
        op: PathBooleanOp,
    },
    // cite: frameworks-base Path.java#addRect, addRoundRect
    Rect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        clockwise: bool,
    },
    RoundRect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        radii: Vec<f32>,
        clockwise: bool,
    },
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathBooleanOp {
    Difference,
    Intersect,
    Union,
    Xor,
    ReverseDifference,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SqliteCursorState {
    pub(super) columns: Vec<String>,
    pub(super) rows: Vec<Vec<DexValue>>,
    pub(super) position: isize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RegexMatcherState {
    pub(super) pattern: String,
    pub(super) input: String,
    pub(super) search_start: usize,
    pub(super) last_groups: Vec<Option<RegexMatchRange>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RegexMatchRange {
    pub(super) start: usize,
    pub(super) end: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BootstrapFieldOwner {
    pub(super) value: DexValue,
    pub(super) class_descriptor: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EnumRuntimeValue {
    pub(super) class_descriptor: String,
    pub(super) name: String,
    pub(super) ordinal: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MathContextRuntimeValue {
    pub(super) precision: i32,
    pub(super) rounding_mode: String,
}

#[derive(Debug)]
pub(crate) struct ObjectMap<V> {
    by_id: crate::fxhash::FxHashMap<u64, V>,
    by_other: crate::fxhash::FxHashMap<String, V>,
}

impl<V> Default for ObjectMap<V> {
    fn default() -> Self {
        Self {
            by_id: crate::fxhash::FxHashMap::default(),
            by_other: crate::fxhash::FxHashMap::default(),
        }
    }
}

pub(crate) enum ObjectMapEntry<'a, V> {
    Id(std::collections::hash_map::Entry<'a, u64, V>),
    Other(std::collections::hash_map::Entry<'a, String, V>),
}

impl<'a, V> ObjectMapEntry<'a, V> {
    pub(super) fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        match self {
            Self::Id(entry) => entry.or_default(),
            Self::Other(entry) => entry.or_default(),
        }
    }

    pub(super) fn or_insert(self, default: V) -> &'a mut V {
        match self {
            Self::Id(entry) => entry.or_insert(default),
            Self::Other(entry) => entry.or_insert(default),
        }
    }

    pub(super) fn or_insert_with<F: FnOnce() -> V>(self, default: F) -> &'a mut V {
        match self {
            Self::Id(entry) => entry.or_insert_with(default),
            Self::Other(entry) => entry.or_insert_with(default),
        }
    }
}

#[inline]
fn parse_object_id_key(key: &str) -> Option<u64> {
    key.strip_prefix("object:")?.parse::<u64>().ok()
}

impl<V> ObjectMap<V> {
    #[inline]
    pub(super) fn get_id(&self, id: u64) -> Option<&V> {
        self.by_id.get(&id)
    }

    #[inline]
    pub(super) fn get_id_mut(&mut self, id: u64) -> Option<&mut V> {
        self.by_id.get_mut(&id)
    }

    #[inline]
    pub(super) fn contains_id(&self, id: u64) -> bool {
        self.by_id.contains_key(&id)
    }

    #[inline]
    pub(super) fn insert_id(&mut self, id: u64, val: V) -> Option<V> {
        self.by_id.insert(id, val)
    }

    #[inline]
    pub(super) fn remove_id(&mut self, id: u64) -> Option<V> {
        self.by_id.remove(&id)
    }

    #[inline]
    pub(super) fn entry_id_or_default(&mut self, id: u64) -> &mut V
    where
        V: Default,
    {
        self.by_id.entry(id).or_default()
    }

    #[inline]
    pub(super) fn entry_id_or_insert(&mut self, id: u64, default: V) -> &mut V {
        self.by_id.entry(id).or_insert(default)
    }

    #[inline]
    pub(super) fn get_value(&self, value: &DexValue) -> Option<&V> {
        match value {
            DexValue::Object(obj) => self.by_id.get(&obj.id),
            other => self.by_other.get(&map_identity_key(other)),
        }
    }

    #[inline]
    pub(super) fn get_value_mut(&mut self, value: &DexValue) -> Option<&mut V> {
        match value {
            DexValue::Object(obj) => self.by_id.get_mut(&obj.id),
            other => self.by_other.get_mut(&map_identity_key(other)),
        }
    }

    #[inline]
    pub(super) fn insert_value(&mut self, value: &DexValue, val: V) -> Option<V> {
        match value {
            DexValue::Object(obj) => self.by_id.insert(obj.id, val),
            other => self.by_other.insert(map_identity_key(other), val),
        }
    }

    #[inline]
    pub(super) fn remove_value(&mut self, value: &DexValue) -> Option<V> {
        match value {
            DexValue::Object(obj) => self.by_id.remove(&obj.id),
            other => self.by_other.remove(&map_identity_key(other)),
        }
    }

    #[inline]
    pub(super) fn contains_value(&self, value: &DexValue) -> bool {
        match value {
            DexValue::Object(obj) => self.by_id.contains_key(&obj.id),
            other => self.by_other.contains_key(&map_identity_key(other)),
        }
    }

    #[inline]
    pub(super) fn entry_or_default_value(&mut self, value: &DexValue) -> &mut V
    where
        V: Default,
    {
        match value {
            DexValue::Object(obj) => self.by_id.entry(obj.id).or_default(),
            other => self.by_other.entry(map_identity_key(other)).or_default(),
        }
    }

    #[inline]
    pub(super) fn entry_or_insert_value(&mut self, value: &DexValue, default: V) -> &mut V {
        match value {
            DexValue::Object(obj) => self.by_id.entry(obj.id).or_insert(default),
            other => self
                .by_other
                .entry(map_identity_key(other))
                .or_insert(default),
        }
    }

    #[inline]
    pub(crate) fn get(&self, key: &str) -> Option<&V> {
        if let Some(id) = parse_object_id_key(key) {
            return self.by_id.get(&id);
        }
        self.by_other.get(key)
    }

    #[inline]
    pub(crate) fn get_mut(&mut self, key: &str) -> Option<&mut V> {
        if let Some(id) = parse_object_id_key(key) {
            return self.by_id.get_mut(&id);
        }
        self.by_other.get_mut(key)
    }

    #[inline]
    pub(crate) fn insert(&mut self, key: String, val: V) -> Option<V> {
        if let Some(id) = parse_object_id_key(&key) {
            return self.by_id.insert(id, val);
        }
        self.by_other.insert(key, val)
    }

    #[inline]
    pub(crate) fn remove(&mut self, key: &str) -> Option<V> {
        if let Some(id) = parse_object_id_key(key) {
            return self.by_id.remove(&id);
        }
        self.by_other.remove(key)
    }

    #[inline]
    pub(crate) fn contains_key(&self, key: &str) -> bool {
        if let Some(id) = parse_object_id_key(key) {
            return self.by_id.contains_key(&id);
        }
        self.by_other.contains_key(key)
    }

    #[inline]
    pub(crate) fn entry(&mut self, key: String) -> ObjectMapEntry<'_, V> {
        if let Some(id) = parse_object_id_key(&key) {
            return ObjectMapEntry::Id(self.by_id.entry(id));
        }
        ObjectMapEntry::Other(self.by_other.entry(key))
    }

    #[allow(dead_code)]
    pub(super) fn is_empty(&self) -> bool {
        self.by_id.is_empty() && self.by_other.is_empty()
    }

    pub(super) fn iter_other(&self) -> impl Iterator<Item = (&str, &V)> {
        self.by_other
            .iter()
            .map(|(key, value)| (key.as_str(), value))
    }
}

impl<V> std::ops::Index<&str> for ObjectMap<V> {
    type Output = V;

    fn index(&self, key: &str) -> &Self::Output {
        self.get(key).expect("ObjectMap key not found")
    }
}

impl<V> std::ops::Index<&String> for ObjectMap<V> {
    type Output = V;

    fn index(&self, key: &String) -> &Self::Output {
        self.get(key.as_str()).expect("ObjectMap key not found")
    }
}

#[cfg(test)]
mod object_map_tests {
    use std::rc::Rc;

    use crate::dex_interpreter::DexObjectRef;

    use super::*;

    #[test]
    fn object_map_routes_objects_and_string_keys_to_same_slot() {
        let mut map = ObjectMap::<i32>::default();
        let obj = DexValue::Object(DexObjectRef {
            id: 42,
            class_descriptor: Rc::from("Ljava/lang/Object;"),
        });
        assert_eq!(map.insert_value(&obj, 7), None);
        assert_eq!(map.get_value(&obj), Some(&7));
        assert_eq!(map.get("object:42"), Some(&7));
        *map.entry("object:42".to_owned()).or_insert(0) += 3;
        assert_eq!(map.get_value(&obj), Some(&10));
        assert_eq!(map.remove("object:42"), Some(10));
        assert_eq!(map.get_value(&obj), None);

        let reference = DexValue::Reference(Rc::from("Landroid/view/View;:1"));
        assert_eq!(map.insert_value(&reference, 99), None);
        assert_eq!(map.get_value(&reference), Some(&99));
        assert_eq!(map.get("reference:Landroid/view/View;:1"), Some(&99));
    }
}
