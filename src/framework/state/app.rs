use std::collections::HashMap;

use crate::dex_interpreter::DexValue;
use crate::framework::model::{DexAdapterRows, DexHostAction, DexPreferenceKind};

use super::{AdapterItemClick, ObjectMap};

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeMenu {
    pub(crate) resource_id: i32,
    pub(crate) items: Vec<RuntimeMenuItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeMenuItem {
    pub(crate) item_id: i32,
    pub(crate) title: String,
    pub(crate) enabled: bool,
    pub(crate) visible: bool,
    pub(crate) on_click: Option<String>,
    pub(crate) icon_resource: Option<i32>,
    pub(crate) show_as_action: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InflatedPreference {
    pub(crate) key: Option<String>,
    pub(crate) title: String,
    pub(crate) summary: Option<String>,
    pub(crate) icon_resource_id: Option<u32>,
    pub(crate) class_descriptor: String,
    pub(crate) kind: DexPreferenceKind,
    pub(crate) depth: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RuntimeMenuOverlay {
    pub(crate) popup_key: String,
    pub(crate) anchor_view_id: Option<i32>,
    pub(crate) list_view: DexValue,
    pub(crate) items: Vec<RuntimeMenuOverlayItem>,
    pub(crate) menu_item_click_listener: Option<DexValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeMenuOverlayItem {
    pub(crate) item_id: i32,
    pub(crate) title: String,
    pub(crate) enabled: bool,
    pub(crate) position: i32,
    pub(crate) on_click: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeDialogOverlay {
    pub(crate) dialog_key: String,
    pub(crate) title: Option<String>,
    pub(crate) content_layouts: Vec<i32>,
    pub(crate) items: Vec<RuntimeDialogItem>,
    pub(crate) buttons: Vec<RuntimeDialogButton>,
    pub(crate) input_value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeDialogItem {
    pub(crate) text: String,
    pub(crate) enabled: bool,
    pub(crate) selected: bool,
    pub(crate) action: RuntimeDialogItemAction,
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
    pub(crate) text: String,
    pub(crate) enabled: bool,
    pub(crate) action: RuntimeDialogButtonAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RuntimeDialogButtonAction {
    Dismiss,
    CommitEditTextPreference { preference_key: String },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RuntimeActivity {
    pub(crate) class_descriptor: String,
    pub(crate) receiver: DexValue,
    pub(crate) method_signature: String,
    pub(crate) result: String,
    pub(crate) object_start: u64,
    pub(crate) content_layout_start: usize,
    pub(crate) inflated_layout_start: usize,
    pub(crate) initial_inflated_layout_end: usize,
    pub(crate) dialog_content_layout_start: usize,
    pub(crate) runtime_view_root_start: usize,
    pub(crate) view_lookup_start: usize,
    pub(crate) saved_chrome: Option<SavedActivityChrome>,
    pub(crate) result_target: Option<(DexValue, i32)>,
    pub(crate) result_code: i32,
    pub(crate) result_intent: Option<DexValue>,
    // cite: frameworks-base ActivityThread.java#performLaunchActivity
    pub(crate) adapter_rows_snapshot: HashMap<i32, DexAdapterRows>,
    pub(crate) adapter_item_clicks_snapshot: HashMap<i32, AdapterItemClick>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SavedActivityChrome {
    pub(crate) action_bar_title: Option<String>,
    pub(crate) action_bar_nav_icon: Option<i32>,
    pub(crate) action_bar_nav_click: Option<DexValue>,
    pub(crate) action_bar_present: bool,
    pub(crate) action_bar_home_as_up: bool,
    pub(crate) options_menu: Vec<RuntimeMenuItem>,
    pub(crate) inflated_preferences: Vec<InflatedPreference>,
}
