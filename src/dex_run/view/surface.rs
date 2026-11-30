use std::rc::Rc;

use super::*;
use crate::dex_run::runtime::NativeSurfaceFrameState;

impl DexProgram {
    // cite: frameworks-base SurfaceView.java#getHolder
    pub(crate) fn surface_view_get_holder(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let view = invocation.arguments.first()?.clone();
        let holder = DexValue::Reference(Rc::from(format!(
            "Landroid/view/SurfaceHolder;:view:{}",
            map_identity_key(&view)
        )));
        self.runtime
            .borrow_mut()
            .framework
            .view
            .surface_holder_views
            .insert_value(&holder, view);
        Some(holder)
    }

    // cite: frameworks-base SurfaceHolder.java#getSurface
    pub(crate) fn surface_holder_get_surface(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        let holder = invocation.arguments.first()?.clone();
        {
            let runtime = self.runtime.borrow();
            if let Some(surface) = runtime
                .framework
                .view
                .surface_holder_surfaces
                .get_value(&holder)
            {
                return Some(surface.clone());
            }
        }
        self.create_surface_for_holder(&holder)
    }

    // cite: frameworks-base SurfaceHolder.java#addCallback
    pub(crate) fn surface_holder_add_callback(
        &self,
        invocation: &DexInvocation,
        depth: usize,
    ) -> Result<()> {
        let Some(holder) = invocation.arguments.first().cloned() else {
            return Ok(());
        };
        let Some(callback) = invocation.arguments.get(1).cloned() else {
            return Ok(());
        };
        let Some(surface) = self.create_surface_for_holder(&holder) else {
            return Ok(());
        };
        let identity = map_identity_key(&surface);
        let (width, height) = crate::native_runtime::surface_size(&identity).unwrap_or((0, 0));

        self.execute_optional_view_void_method(
            &callback,
            "surfaceCreated",
            vec!["Landroid/view/SurfaceHolder;".to_owned()],
            vec![callback.clone(), holder.clone()],
            depth,
        )?;
        self.send_flutter_viewport_metrics(width, height);
        self.execute_optional_view_void_method(
            &callback,
            "surfaceChanged",
            vec![
                "Landroid/view/SurfaceHolder;".to_owned(),
                "I".to_owned(),
                "I".to_owned(),
                "I".to_owned(),
            ],
            vec![
                callback.clone(),
                holder,
                DexValue::Int(1),
                DexValue::Int(width),
                DexValue::Int(height),
            ],
            depth,
        )?;
        Ok(())
    }

    fn send_flutter_viewport_metrics(&self, width: i32, height: i32) -> Option<()> {
        if width <= 0 || height <= 0 {
            return None;
        }
        let engine_id = crate::native_runtime::last_engine_id();
        if engine_id == 0 {
            return None;
        }
        let function = crate::native_runtime::find_native(
            "Lio/flutter/embedding/engine/FlutterJNI;",
            "nativeSetViewportMetrics",
            "(JFIIIIIIIIIIIIIII[I[I[IIIIIIIII)V",
        )?;
        let empty_array = self.allocate_filled_array("[I".to_owned(), Vec::new());
        let empty_identity = map_identity_key(&empty_array);
        let empty_handle =
            crate::native_runtime::object_reference(&empty_identity, &empty_array) as u64;
        let receiver_value = DexValue::Reference(Rc::from(
            "Lio/flutter/embedding/engine/FlutterJNI;.bootstrap",
        ));
        let receiver = crate::native_runtime::object_reference(
            &map_identity_key(&receiver_value),
            &receiver_value,
        ) as u64;
        crate::native_runtime::invoke_viewport_metrics(
            function,
            receiver,
            engine_id,
            1.0,
            width,
            height,
            [empty_handle, empty_handle, empty_handle],
        )
    }

    fn create_surface_for_holder(&self, holder: &DexValue) -> Option<DexValue> {
        let view = {
            let runtime = self.runtime.borrow();
            runtime
                .framework
                .view
                .surface_holder_views
                .get_value(holder)?
                .clone()
        };
        let measured_width = self.view_measured_dimension_or(&view, "getMeasuredWidth", 0);
        let measured_height = self.view_measured_dimension_or(&view, "getMeasuredHeight", 0);
        let display = self.display_size();
        let width = if measured_width > 0 {
            measured_width
        } else {
            display.width() as i32
        };
        let height = if measured_height > 0 {
            measured_height
        } else {
            display.height() as i32
        };

        let (id, surface) = {
            let mut runtime = self.runtime.borrow_mut();
            let id = runtime.framework.view.next_surface_id;
            runtime.framework.view.next_surface_id += 1;
            let surface =
                DexValue::Reference(Rc::from(format!("Landroid/view/Surface;:flutter/{id}")));
            runtime
                .framework
                .view
                .surface_holder_surfaces
                .insert_value(holder, surface.clone());
            (id, surface)
        };
        let _ = id;
        let identity = map_identity_key(&surface);
        crate::native_runtime::create_surface(&identity, width, height);
        self.runtime
            .borrow_mut()
            .framework
            .view
            .surface_view_owners
            .insert(identity, view);
        Some(surface)
    }

    pub(crate) fn pump_native_surface_frames(&self) -> usize {
        let frames = crate::native_runtime::take_frames();
        let mut delivered = 0;
        for (identity, frame) in frames {
            let view = {
                let runtime = self.runtime.borrow();
                runtime
                    .framework
                    .view
                    .surface_view_owners
                    .get(&identity)
                    .cloned()
            };
            let Some(view) = view else {
                continue;
            };
            let Some(png) = encode_rgba_as_png(frame.width, frame.height, &frame.rgba) else {
                continue;
            };
            let mut runtime = self.runtime.borrow_mut();
            runtime.framework.view.native_surface_frames.insert_value(
                &view,
                NativeSurfaceFrameState {
                    png,
                    width: frame.width as u32,
                    height: frame.height as u32,
                    bitmap: None,
                    rect: None,
                },
            );
            runtime.request_draw_traversal();
            delivered += 1;
        }
        delivered
    }

    pub(crate) fn native_surface_draw_frame(
        &self,
        view: &DexValue,
        canvas: &DexValue,
    ) -> Option<()> {
        let (png, frame_width, frame_height, cached_bitmap, cached_rect) = {
            let runtime = self.runtime.borrow();
            let frame = runtime
                .framework
                .view
                .native_surface_frames
                .get_value(view)?;
            (
                frame.png.clone(),
                frame.width,
                frame.height,
                frame.bitmap.clone(),
                frame.rect.clone(),
            )
        };
        let measured_width = self.view_measured_dimension_or(view, "getMeasuredWidth", 0);
        let measured_height = self.view_measured_dimension_or(view, "getMeasuredHeight", 0);
        let destination_width = if measured_width > 0 {
            measured_width as u32
        } else {
            frame_width
        };
        let destination_height = if measured_height > 0 {
            measured_height as u32
        } else {
            frame_height
        };

        let bitmap = match cached_bitmap {
            Some(bitmap) => bitmap,
            None => {
                let bitmap = self.allocate_object("Landroid/graphics/Bitmap;".to_owned());
                self.runtime
                    .borrow_mut()
                    .framework
                    .view
                    .native_surface_frames
                    .get_value_mut(view)?
                    .bitmap = Some(bitmap.clone());
                bitmap
            }
        };
        let destination = match cached_rect {
            Some(rect) => rect,
            None => {
                let rect = self.allocate_object("Landroid/graphics/Rect;".to_owned());
                self.runtime
                    .borrow_mut()
                    .framework
                    .view
                    .native_surface_frames
                    .get_value_mut(view)?
                    .rect = Some(rect.clone());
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
            ("right", i32::try_from(destination_width).ok()?),
            ("bottom", i32::try_from(destination_height).ok()?),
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
                bitmap,
                source: DexValue::Null,
                destination,
                paint: DexValue::Null,
            },
        );
        Some(())
    }
}

#[allow(deprecated)]
fn encode_rgba_as_png(width: i32, height: i32, rgba: &[u8]) -> Option<Vec<u8>> {
    if width <= 0 || height <= 0 {
        return None;
    }
    let info = skia_safe::ImageInfo::new(
        (width, height),
        skia_safe::ColorType::RGBA8888,
        skia_safe::AlphaType::Premul,
        None,
    );
    let image = skia_safe::images::raster_from_data(
        &info,
        skia_safe::Data::new_copy(rgba),
        (width * 4) as usize,
    )?;
    let data = image.encode_to_data(skia_safe::EncodedImageFormat::PNG)?;
    Some(data.as_bytes().to_vec())
}
