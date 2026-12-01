use std::rc::Rc;

use crate::framework::prelude::*;
use crate::framework::state::WebSettingsField;
use crate::webengine::WebEngineCommand;

impl dyn FrameworkVm + '_ {
    fn webview_this(invocation: &DexInvocation) -> Option<DexValue> {
        invocation.arguments.first().cloned()
    }

    // cite: frameworks-base WebView.java#WebView
    pub(crate) fn webview_ensure_session(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |_| ())
    }

    fn webview_session_with<R>(
        &self,
        this: &DexValue,
        f: impl FnOnce(&mut WebViewSessionState) -> R,
    ) -> Option<R> {
        let mut view_state = self.framework().view.borrow_mut();
        let sessions = &mut view_state.webview_sessions;
        if !sessions.contains_value(this) {
            sessions.insert_value(this, WebViewSessionState::default());
        }
        sessions.get_value_mut(this).map(f)
    }

    // cite: frameworks-base WebView.java#loadUrl
    pub(crate) fn webview_load_url(
        &self,
        invocation: &DexInvocation,
        url_index: usize,
    ) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        let DexValue::String(url) = invocation.arguments.get(url_index)? else {
            return None;
        };
        let url = url.to_string();
        self.webview_session_with(&this, |session| session.navigate(url.clone()));
        self.webview_engine_load_url(&this, &url);
        Some(())
    }

    // cite: frameworks-base WebView.java#loadData
    pub(crate) fn webview_load_data(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        let data = match invocation.arguments.get(1) {
            Some(DexValue::String(data)) => data.to_string(),
            _ => return None,
        };
        let mime = Self::string_argument(invocation, 2);
        let encoding = Self::string_argument(invocation, 3);
        self.webview_session_with(&this, |session| session.navigate("about:blank".to_owned()));
        self.webview_engine_load_data(&this, "", &data, &mime, &encoding, "");
        Some(())
    }

    // cite: frameworks-base WebView.java#loadDataWithBaseURL
    pub(crate) fn webview_load_data_with_base_url(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        let base = Self::string_argument(invocation, 1);
        let data = match invocation.arguments.get(2) {
            Some(DexValue::String(data)) => data.to_string(),
            _ => return None,
        };
        let mime = Self::string_argument(invocation, 3);
        let encoding = Self::string_argument(invocation, 4);
        let history = Self::string_argument(invocation, 5);
        let history_url = match invocation.arguments.get(5) {
            Some(DexValue::String(url)) if !url.is_empty() => url.to_string(),
            _ => "about:blank".to_owned(),
        };
        self.webview_session_with(&this, |session| session.navigate(history_url));
        self.webview_engine_load_data(&this, &base, &data, &mime, &encoding, &history);
        Some(())
    }

    // cite: frameworks-base WebView.java#reload
    pub(crate) fn webview_reload(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| {
            if session.url.is_some() {
                session.progress = 100;
            }
        });
        self.webview_engine_simple(&this, |view| WebEngineCommand::Reload { view });
        Some(())
    }

    // cite: frameworks-base WebView.java#stopLoading
    pub(crate) fn webview_stop_loading(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |_| ());
        self.webview_engine_simple(&this, |view| WebEngineCommand::Stop { view });
        Some(())
    }

    // cite: frameworks-base WebView.java#getUrl
    pub(crate) fn webview_get_url(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| option_string(session.url.as_deref()))
    }

    // cite: frameworks-base WebView.java#getOriginalUrl
    pub(crate) fn webview_get_original_url(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| {
            option_string(session.original_url.as_deref())
        })
    }

    // cite: frameworks-base WebView.java#getTitle
    pub(crate) fn webview_get_title(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| option_string(session.title.as_deref()))
    }

    // cite: frameworks-base WebView.java#getProgress
    pub(crate) fn webview_get_progress(&self, invocation: &DexInvocation) -> Option<i32> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| session.progress)
    }

    // cite: frameworks-base WebView.java#canGoBack
    pub(crate) fn webview_can_go_back(&self, invocation: &DexInvocation) -> Option<bool> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| session.history_index > 0)
    }

    // cite: frameworks-base WebView.java#canGoForward
    pub(crate) fn webview_can_go_forward(&self, invocation: &DexInvocation) -> Option<bool> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| {
            session.history_index + 1 < session.history.len()
        })
    }

    // cite: frameworks-base WebView.java#goBack
    pub(crate) fn webview_go_back(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| {
            if session.history_index > 0 {
                session.history_index -= 1;
            }
            session.sync_url_with_history();
        });
        self.webview_engine_simple(&this, |view| WebEngineCommand::Back { view });
        Some(())
    }

    // cite: frameworks-base WebView.java#goForward
    pub(crate) fn webview_go_forward(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| {
            if session.history_index + 1 < session.history.len() {
                session.history_index += 1;
            }
            session.sync_url_with_history();
        });
        self.webview_engine_simple(&this, |view| WebEngineCommand::Forward { view });
        Some(())
    }

    // cite: frameworks-base WebView.java#clearHistory
    pub(crate) fn webview_clear_history(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| {
            if let Some(url) = session.url.clone() {
                session.history = vec![url];
            } else {
                session.history.clear();
            }
            session.history_index = 0;
        })
    }

    // cite: frameworks-base WebView.java#destroy
    pub(crate) fn webview_destroy(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        self.webview_engine_destroy(&this);
        let mut view_state = self.framework().view.borrow_mut();
        let view_state = &mut view_state;
        if let Some(settings) = view_state.webview_settings.get_value(&this).cloned() {
            view_state.webview_settings_owners.remove_value(&settings);
            view_state.webview_settings.remove_value(&this);
        }
        view_state.webview_sessions.remove_value(&this);
        Some(())
    }

    // cite: frameworks-base WebView.java#setWebViewClient
    pub(crate) fn webview_set_client(
        &self,
        invocation: &DexInvocation,
        chrome_client: bool,
    ) -> Option<()> {
        let this = Self::webview_this(invocation)?;
        let client = invocation.arguments.get(1)?.clone();
        self.webview_session_with(&this, |session| {
            if chrome_client {
                session.web_chrome_client = Some(client);
            } else {
                session.web_view_client = Some(client);
            }
        })
    }

    // cite: frameworks-base WebView.java#getWebViewClient, getWebChromeClient
    pub(crate) fn webview_get_client(
        &self,
        invocation: &DexInvocation,
        chrome_client: bool,
    ) -> Option<DexValue> {
        let this = Self::webview_this(invocation)?;
        self.webview_session_with(&this, |session| {
            let client = if chrome_client {
                &session.web_chrome_client
            } else {
                &session.web_view_client
            };
            client.clone().unwrap_or(DexValue::Null)
        })
    }

    // cite: frameworks-base WebView.java#getSettings
    pub(crate) fn webview_settings_for(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let this = Self::webview_this(invocation)?;
        {
            let view_state = self.framework().view.borrow();
            if let Some(settings) = view_state.webview_settings.get_value(&this) {
                return Some(settings.clone());
            }
        }
        let settings = self.allocate_object("Landroid/webkit/WebSettings;".to_owned());
        let mut view_state = self.framework().view.borrow_mut();
        let view_state = &mut view_state;
        if !view_state.webview_sessions.contains_value(&this) {
            view_state
                .webview_sessions
                .insert_value(&this, WebViewSessionState::default());
        }
        view_state
            .webview_settings
            .insert_value(&this, settings.clone());
        view_state
            .webview_settings_owners
            .insert_value(&settings, this);
        Some(settings)
    }

    fn string_argument(invocation: &DexInvocation, index: usize) -> String {
        match invocation.arguments.get(index) {
            Some(DexValue::String(value)) => value.to_string(),
            _ => String::new(),
        }
    }

    fn webview_owner_of_settings(&self, settings: &DexValue) -> Option<DexValue> {
        self.framework()
            .view
            .borrow()
            .webview_settings_owners
            .get_value(settings)
            .cloned()
    }

    fn webview_settings_with<R>(
        &self,
        settings: &DexValue,
        f: impl FnOnce(&mut WebSettingsState) -> R,
    ) -> Option<R> {
        let owner = self.webview_owner_of_settings(settings)?;
        self.webview_session_with(&owner, |session| f(&mut session.settings))
    }

    fn webview_settings_read<R>(
        &self,
        settings: &DexValue,
        f: impl FnOnce(&WebSettingsState) -> R,
    ) -> Option<R> {
        let owner = self.webview_owner_of_settings(settings)?;
        self.webview_session_with(&owner, |session| f(&session.settings))
    }

    // cite: frameworks-base WebSettings.java#WebSettings
    pub(crate) fn webview_settings_get(
        &self,
        settings: &DexValue,
        field: WebSettingsField,
    ) -> Option<DexExecutionResult> {
        self.webview_settings_read(settings, |settings| match field {
            WebSettingsField::JavaScriptEnabled => int_bool(settings.javascript_enabled),
            WebSettingsField::DomStorageEnabled => int_bool(settings.dom_storage_enabled),
            WebSettingsField::DatabaseEnabled => int_bool(settings.database_enabled),
            WebSettingsField::UserAgentString => {
                DexExecutionResult::Value(option_string(settings.user_agent.as_deref()))
            }
            WebSettingsField::LoadWithOverviewMode => int_bool(settings.load_with_overview_mode),
            WebSettingsField::UseWideViewPort => int_bool(settings.use_wide_view_port),
            WebSettingsField::SupportZoom => int_bool(settings.support_zoom),
            WebSettingsField::BuiltInZoomControls => int_bool(settings.built_in_zoom_controls),
            WebSettingsField::DisplayZoomControls => int_bool(settings.display_zoom_controls),
            WebSettingsField::TextZoom => DexExecutionResult::Int(settings.text_zoom),
            WebSettingsField::DefaultFontSize => {
                DexExecutionResult::Int(settings.default_font_size)
            }
            WebSettingsField::DefaultFixedFontSize => {
                DexExecutionResult::Int(settings.default_fixed_font_size)
            }
            WebSettingsField::MinimumFontSize => {
                DexExecutionResult::Int(settings.minimum_font_size)
            }
            WebSettingsField::MixedContentMode => {
                DexExecutionResult::Int(settings.mixed_content_mode)
            }
            WebSettingsField::MediaPlaybackRequiresUserGesture => {
                int_bool(settings.media_playback_requires_user_gesture)
            }
            WebSettingsField::CacheMode => DexExecutionResult::Int(settings.cache_mode),
            WebSettingsField::AllowFileAccess => int_bool(settings.allow_file_access),
            WebSettingsField::AllowContentAccess => int_bool(settings.allow_content_access),
            WebSettingsField::BlockNetworkImage => int_bool(settings.block_network_image),
            WebSettingsField::BlockNetworkLoads => int_bool(settings.block_network_loads),
            WebSettingsField::LoadsImagesAutomatically => {
                int_bool(settings.loads_images_automatically)
            }
            WebSettingsField::JavaScriptCanOpenWindowsAutomatically => {
                int_bool(settings.javascript_can_open_windows_automatically)
            }
            WebSettingsField::SupportMultipleWindows => int_bool(settings.support_multiple_windows),
        })
    }

    // cite: frameworks-base WebSettings.java#WebSettings
    pub(crate) fn webview_settings_set(
        &self,
        settings: &DexValue,
        field: WebSettingsField,
        value: &DexValue,
    ) -> Option<()> {
        let is_enabled = matches!(value, DexValue::Int(1));
        let int_value = match value {
            DexValue::Int(value) => *value,
            _ => 0,
        };
        self.webview_settings_with(settings, |settings| match field {
            WebSettingsField::JavaScriptEnabled => settings.javascript_enabled = is_enabled,
            WebSettingsField::DomStorageEnabled => settings.dom_storage_enabled = is_enabled,
            WebSettingsField::DatabaseEnabled => settings.database_enabled = is_enabled,
            WebSettingsField::UserAgentString => {
                settings.user_agent = match value {
                    DexValue::String(agent) => Some(agent.to_string()),
                    _ => None,
                }
            }
            WebSettingsField::LoadWithOverviewMode => settings.load_with_overview_mode = is_enabled,
            WebSettingsField::UseWideViewPort => settings.use_wide_view_port = is_enabled,
            WebSettingsField::SupportZoom => settings.support_zoom = is_enabled,
            WebSettingsField::BuiltInZoomControls => settings.built_in_zoom_controls = is_enabled,
            WebSettingsField::DisplayZoomControls => settings.display_zoom_controls = is_enabled,
            WebSettingsField::TextZoom => settings.text_zoom = int_value,
            WebSettingsField::DefaultFontSize => {
                settings.default_font_size = int_value.clamp(1, 72)
            }
            WebSettingsField::DefaultFixedFontSize => {
                settings.default_fixed_font_size = int_value.clamp(1, 72)
            }
            WebSettingsField::MinimumFontSize => {
                settings.minimum_font_size = int_value.clamp(1, 72)
            }
            WebSettingsField::MixedContentMode => settings.mixed_content_mode = int_value,
            WebSettingsField::MediaPlaybackRequiresUserGesture => {
                settings.media_playback_requires_user_gesture = is_enabled
            }
            WebSettingsField::CacheMode => settings.cache_mode = int_value,
            WebSettingsField::AllowFileAccess => settings.allow_file_access = is_enabled,
            WebSettingsField::AllowContentAccess => settings.allow_content_access = is_enabled,
            WebSettingsField::BlockNetworkImage => settings.block_network_image = is_enabled,
            WebSettingsField::BlockNetworkLoads => settings.block_network_loads = is_enabled,
            WebSettingsField::LoadsImagesAutomatically => {
                settings.loads_images_automatically = is_enabled
            }
            WebSettingsField::JavaScriptCanOpenWindowsAutomatically => {
                settings.javascript_can_open_windows_automatically = is_enabled
            }
            WebSettingsField::SupportMultipleWindows => {
                settings.support_multiple_windows = is_enabled
            }
        })
    }
}

impl WebViewSessionState {
    // cite: frameworks-base WebView.java#loadUrl, goBack, goForward
    fn navigate(&mut self, url: String) {
        if self.original_url.is_none() {
            self.original_url = Some(url.clone());
        }
        self.url = Some(url.clone());
        if self.history.is_empty() {
            self.history.push(url);
            self.history_index = 0;
        } else {
            self.history.truncate(self.history_index + 1);
            self.history.push(url);
            self.history_index = self.history.len() - 1;
        }
        self.progress = 100;
    }

    fn sync_url_with_history(&mut self) {
        self.url = self.history.get(self.history_index).cloned();
    }
}

fn int_bool(value: bool) -> DexExecutionResult {
    DexExecutionResult::Int(i32::from(value))
}

fn option_string(value: Option<&str>) -> DexValue {
    match value {
        Some(value) => DexValue::String(Rc::from(value)),
        None => DexValue::Null,
    }
}
