use std::rc::Rc;

use super::*;
use crate::dex_run::runtime::{CanvasDrawOp, WebViewSessionState};
use crate::webengine::{self, WebEngineCommand, WebEngineEvent};

impl DexProgram {
    // cite: frameworks-base WebView.java#WebView
    pub(in crate::dex_run::view) fn webview_engine_id(&self, this: &DexValue) -> Option<u32> {
        {
            let runtime = self.runtime.borrow();
            if let Some(id) = runtime
                .framework
                .view
                .webview_sessions
                .get_value(this)
                .and_then(|session| session.engine_id)
            {
                return Some(id);
            }
        }

        let mut runtime = self.runtime.borrow_mut();
        let view_state = &mut runtime.framework.view;
        if !view_state.webview_sessions.contains_value(this) {
            view_state
                .webview_sessions
                .insert_value(this, WebViewSessionState::default());
        }
        let id = view_state.next_webview_engine_id;
        view_state.next_webview_engine_id += 1;
        if let Some(session) = view_state.webview_sessions.get_value_mut(this) {
            session.engine_id = Some(id);
        }
        view_state.webview_engine_views.insert(id, this.clone());
        Some(id)
    }

    pub(in crate::dex_run::view) fn webview_engine_load_url(
        &self,
        this: &DexValue,
        url: &str,
    ) -> bool {
        let Some(view) = self.webview_engine_id(this) else {
            return false;
        };
        webengine::send_command(&WebEngineCommand::LoadUrl {
            view,
            url: url.to_owned(),
        })
    }

    pub(in crate::dex_run::view) fn webview_engine_load_data(
        &self,
        this: &DexValue,
        base: &str,
        data: &str,
        mime: &str,
        encoding: &str,
        history: &str,
    ) -> bool {
        let Some(view) = self.webview_engine_id(this) else {
            return false;
        };
        webengine::send_command(&WebEngineCommand::LoadData {
            view,
            base: base.to_owned(),
            data: data.to_owned(),
            mime: mime.to_owned(),
            encoding: encoding.to_owned(),
            history: history.to_owned(),
        })
    }

    pub(in crate::dex_run::view) fn webview_engine_simple(
        &self,
        this: &DexValue,
        command: fn(u32) -> WebEngineCommand,
    ) -> bool {
        let Some(view) = self.webview_engine_id(this) else {
            return false;
        };
        webengine::send_command(&command(view))
    }

    pub(in crate::dex_run::view) fn webview_engine_destroy(&self, this: &DexValue) {
        let Some(id) = self
            .runtime
            .borrow()
            .framework
            .view
            .webview_sessions
            .get_value(this)
            .and_then(|session| session.engine_id)
        else {
            return;
        };
        webengine::send_command(&WebEngineCommand::Destroy { view: id });
        self.runtime
            .borrow_mut()
            .framework
            .view
            .webview_engine_views
            .remove(&id);
    }

    pub(crate) fn pump_web_engine_events(&self, depth: usize) -> Result<usize> {
        let mut dispatched = 0;
        while let Some(event) = webengine::try_recv_event() {
            self.dispatch_web_engine_event(event, depth)?;
            dispatched += 1;
        }
        Ok(dispatched)
    }

    // cite: frameworks-base WebViewClient.java#onPageStarted, onPageFinished, onReceivedError
    // cite: frameworks-base WebChromeClient.java#onProgressChanged, onReceivedTitle
    fn dispatch_web_engine_event(&self, event: WebEngineEvent, depth: usize) -> Result<()> {
        match event {
            WebEngineEvent::Started { view, url } => {
                let Some(web_view) = self.webview_view_for_engine(view) else {
                    return Ok(());
                };
                self.with_webview_session(&web_view, |session| {
                    session.url = Some(url.clone());
                    session.progress = 0;
                });
                let client = self.webview_client(&web_view);
                self.invoke_webview_callback(
                    client,
                    "onPageStarted",
                    vec![
                        "Landroid/webkit/WebView;".to_owned(),
                        "Ljava/lang/String;".to_owned(),
                        "Landroid/graphics/Bitmap;".to_owned(),
                    ],
                    vec![web_view.clone(), string_value(&url), DexValue::Null],
                    depth,
                )?;
            }
            WebEngineEvent::Url { view, url } => {
                let Some(web_view) = self.webview_view_for_engine(view) else {
                    return Ok(());
                };
                self.with_webview_session(&web_view, |session| {
                    if session.original_url.is_none() {
                        session.original_url = Some(url.clone());
                    }
                    session.url = Some(url);
                });
            }
            WebEngineEvent::Title { view, title } => {
                let Some(web_view) = self.webview_view_for_engine(view) else {
                    return Ok(());
                };
                self.with_webview_session(&web_view, |session| {
                    session.title = (!title.is_empty()).then(|| title.clone());
                });
                let client = self.webview_chrome_client(&web_view);
                self.invoke_webview_callback(
                    client,
                    "onReceivedTitle",
                    vec![
                        "Landroid/webkit/WebView;".to_owned(),
                        "Ljava/lang/String;".to_owned(),
                    ],
                    vec![web_view.clone(), string_value(&title)],
                    depth,
                )?;
            }
            WebEngineEvent::Progress { view, progress } => {
                let Some(web_view) = self.webview_view_for_engine(view) else {
                    return Ok(());
                };
                self.with_webview_session(&web_view, |session| {
                    session.progress = progress;
                });
                let client = self.webview_chrome_client(&web_view);
                self.invoke_webview_callback(
                    client,
                    "onProgressChanged",
                    vec!["Landroid/webkit/WebView;".to_owned(), "I".to_owned()],
                    vec![web_view.clone(), DexValue::Int(progress)],
                    depth,
                )?;
            }
            WebEngineEvent::Finished { view, url } => {
                let Some(web_view) = self.webview_view_for_engine(view) else {
                    return Ok(());
                };
                self.with_webview_session(&web_view, |session| {
                    session.progress = 100;
                    session.url = Some(url.clone());
                });
                let client = self.webview_client(&web_view);
                self.invoke_webview_callback(
                    client,
                    "onPageFinished",
                    vec![
                        "Landroid/webkit/WebView;".to_owned(),
                        "Ljava/lang/String;".to_owned(),
                    ],
                    vec![web_view.clone(), string_value(&url)],
                    depth,
                )?;
            }
            WebEngineEvent::Failed {
                view,
                code,
                message,
                url,
            } => {
                let Some(web_view) = self.webview_view_for_engine(view) else {
                    return Ok(());
                };
                let client = self.webview_client(&web_view);
                self.invoke_webview_callback(
                    client,
                    "onReceivedError",
                    vec![
                        "Landroid/webkit/WebView;".to_owned(),
                        "I".to_owned(),
                        "Ljava/lang/String;".to_owned(),
                        "Ljava/lang/String;".to_owned(),
                    ],
                    vec![
                        web_view.clone(),
                        DexValue::Int(code),
                        string_value(&message),
                        string_value(&url),
                    ],
                    depth,
                )?;
            }
            WebEngineEvent::Frame {
                view,
                width,
                height,
                png,
            } => {
                let Some(web_view) = self.webview_view_for_engine(view) else {
                    return Ok(());
                };
                self.with_webview_session(&web_view, |session| {
                    session.frame =
                        Some(crate::dex_run::runtime::WebViewFrame { width, height, png });
                });
                self.runtime.borrow_mut().request_draw_traversal();
            }
        }
        Ok(())
    }

    fn webview_view_for_engine(&self, id: u32) -> Option<DexValue> {
        self.runtime
            .borrow()
            .framework
            .view
            .webview_engine_views
            .get(&id)
            .cloned()
    }

    fn with_webview_session(&self, view: &DexValue, update: impl FnOnce(&mut WebViewSessionState)) {
        let mut runtime = self.runtime.borrow_mut();
        if let Some(session) = runtime.framework.view.webview_sessions.get_value_mut(view) {
            update(session);
        }
    }

    fn webview_client(&self, view: &DexValue) -> Option<DexValue> {
        self.runtime
            .borrow()
            .framework
            .view
            .webview_sessions
            .get_value(view)
            .and_then(|session| session.web_view_client.clone())
    }

    fn webview_chrome_client(&self, view: &DexValue) -> Option<DexValue> {
        self.runtime
            .borrow()
            .framework
            .view
            .webview_sessions
            .get_value(view)
            .and_then(|session| session.web_chrome_client.clone())
    }

    fn invoke_webview_callback(
        &self,
        client: Option<DexValue>,
        method: &str,
        parameters: Vec<String>,
        mut arguments: Vec<DexValue>,
        depth: usize,
    ) -> Result<()> {
        let Some(client) = client.filter(|client| !matches!(client, DexValue::Null)) else {
            return Ok(());
        };
        arguments.insert(0, client.clone());
        self.execute_optional_view_void_method(&client, method, parameters, arguments, depth)?;
        Ok(())
    }

    // cite: frameworks-base WebView.java#onDraw
    pub(in crate::dex_run) fn webview_draw_engine_frame(
        &self,
        view: &DexValue,
        canvas: &DexValue,
    ) -> Option<DexValue> {
        let (frame_width, frame_height, png, cached_bitmap, cached_rect, engine_size) = {
            let runtime = self.runtime.borrow();
            let session = runtime.framework.view.webview_sessions.get_value(view)?;
            let frame = session.frame.as_ref()?;
            (
                frame.width,
                frame.height,
                frame.png.clone(),
                session.frame_bitmap.clone(),
                session.frame_rect.clone(),
                session.engine_size,
            )
        };

        let measured_width = self.view_measured_dimension_or(view, "getMeasuredWidth", 0);
        let measured_height = self.view_measured_dimension_or(view, "getMeasuredHeight", 0);
        if measured_width > 0 && measured_height > 0 {
            let size = (measured_width as u32, measured_height as u32);
            if engine_size != Some(size) {
                if let Some(id) = self.webview_engine_id(view) {
                    webengine::send_command(&WebEngineCommand::Resize {
                        view: id,
                        width: size.0,
                        height: size.1,
                    });
                }
                self.with_webview_session(view, |session| session.engine_size = Some(size));
            }
        }

        let bitmap = match cached_bitmap {
            Some(bitmap) => bitmap,
            None => {
                let bitmap = self.allocate_object("Landroid/graphics/Bitmap;".to_owned());
                self.with_webview_session(view, |session| {
                    session.frame_bitmap = Some(bitmap.clone());
                });
                bitmap
            }
        };
        let destination = match cached_rect {
            Some(rect) => rect,
            None => {
                let rect = self.allocate_object("Landroid/graphics/Rect;".to_owned());
                self.with_webview_session(view, |session| session.frame_rect = Some(rect.clone()));
                rect
            }
        };

        self.write_stored_instance_field(
            &bitmap,
            &bitmap_int_field("width"),
            DexValue::Int(i32::try_from(frame_width).ok()?),
        )
        .then_some(())?;
        self.write_stored_instance_field(
            &bitmap,
            &bitmap_int_field("height"),
            DexValue::Int(i32::try_from(frame_height).ok()?),
        )
        .then_some(())?;
        self.runtime
            .borrow_mut()
            .framework
            .graphics
            .bitmap_encoded_images
            .insert(map_identity_key(&bitmap), png);

        for (name, value) in [
            ("left", 0),
            ("top", 0),
            ("right", i32::try_from(frame_width).ok()?),
            ("bottom", i32::try_from(frame_height).ok()?),
        ] {
            self.write_stored_instance_field(
                &destination,
                &rect_int_field(name),
                DexValue::Int(value),
            )
            .then_some(())?;
        }

        self.record_canvas_draw_op(
            canvas,
            CanvasDrawOp::Bitmap {
                bitmap: bitmap.clone(),
                source: DexValue::Null,
                destination,
                paint: DexValue::Null,
            },
        );
        Some(bitmap)
    }
}

fn string_value(value: &str) -> DexValue {
    DexValue::String(Rc::from(value))
}
