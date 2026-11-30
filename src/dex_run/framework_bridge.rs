use std::cell::{Ref, RefMut};

use crate::config::DisplaySize;
use crate::dex::{DexFieldId, DexMethodId};
use crate::dex_interpreter::{DexExecutionResult, DexInvocation, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkRegistry};

use super::runtime::{
    AppState, CollectionState, GraphicsState, IoNetState, ResourcesState, StorageState, TextState,
    ViewState,
};
use super::{dex_value_is_object_like, map_identity_key, value_class_descriptor, DexProgram};

pub(crate) fn fw_value_is_object_like(value: &DexValue) -> bool {
    dex_value_is_object_like(value)
}

pub(crate) fn fw_value_identity_key(value: &DexValue) -> String {
    map_identity_key(value)
}

pub(crate) fn fw_value_class_descriptor(value: &DexValue) -> Option<&str> {
    value_class_descriptor(value)
}

#[allow(dead_code)]
impl DexProgram {
    #[cfg(test)]
    pub(crate) fn new_empty_for_test() -> Self {
        Self::new(Vec::new())
    }

    #[cfg(test)]
    pub(crate) fn fw_value_matches_type(&self, value: &DexValue, descriptor: &str) -> bool {
        self.value_matches_type(value, descriptor)
    }
    #[cfg(test)]
    pub(crate) fn fw_webview_draw_engine_frame(
        &self,
        view: &DexValue,
        canvas: &DexValue,
    ) -> Option<DexValue> {
        self.webview_draw_engine_frame(view, canvas)
    }

    #[cfg(test)]
    pub(crate) fn fw_bitmap_encoded_image(&self, bitmap: &DexValue) -> Option<Vec<u8>> {
        self.runtime
            .borrow()
            .framework
            .graphics
            .bitmap_encoded_images
            .get(&map_identity_key(bitmap))
            .cloned()
    }

    pub(crate) fn fw_alloc_object(&self, class_descriptor: &str) -> DexValue {
        self.allocate_object(class_descriptor.to_owned())
    }

    pub(crate) fn fw_alloc_filled_array(
        &self,
        class_descriptor: &str,
        values: Vec<DexValue>,
    ) -> DexValue {
        self.allocate_filled_array(class_descriptor.to_owned(), values)
    }

    pub(crate) fn fw_read_field(&self, object: &DexValue, field: &DexFieldId) -> Option<DexValue> {
        self.read_stored_instance_field(object, field)
    }

    pub(crate) fn fw_write_field(
        &self,
        object: &DexValue,
        field: &DexFieldId,
        value: DexValue,
    ) -> bool {
        self.write_stored_instance_field(object, field, value)
    }

    pub(crate) fn fw_remove_field(&self, object: &DexValue, field: &DexFieldId) {
        self.remove_stored_instance_field(object, field);
    }

    pub(crate) fn fw_paint_init_with_flags(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_init_with_flags(invocation)
    }

    pub(crate) fn fw_layout_alignment_values(&self) -> DexValue {
        self.layout_alignment_values()
    }

    pub(crate) fn fw_boring_layout_is_boring(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.boring_layout_is_boring(invocation)
    }

    pub(crate) fn fw_initialize_boring_layout(&self, invocation: &DexInvocation) -> Option<()> {
        self.initialize_boring_layout(invocation)
    }

    pub(crate) fn fw_static_layout_builder_obtain(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.static_layout_builder_obtain(invocation)
    }

    pub(crate) fn fw_static_layout_builder_set_object(
        &self,
        invocation: &DexInvocation,
        field_name: &str,
        type_descriptor: &str,
    ) -> Option<DexValue> {
        self.static_layout_builder_set_object(invocation, field_name, type_descriptor)
    }

    pub(crate) fn fw_static_layout_builder_set_nullable_object(
        &self,
        invocation: &DexInvocation,
        field_name: &str,
        type_descriptor: &str,
    ) -> Option<DexValue> {
        self.static_layout_builder_set_nullable_object(invocation, field_name, type_descriptor)
    }

    pub(crate) fn fw_static_layout_builder_set_int(
        &self,
        invocation: &DexInvocation,
        field_name: &str,
    ) -> Option<DexValue> {
        self.static_layout_builder_set_int(invocation, field_name)
    }

    pub(crate) fn fw_static_layout_builder_set_bool(
        &self,
        invocation: &DexInvocation,
        field_name: &str,
    ) -> Option<DexValue> {
        self.static_layout_builder_set_bool(invocation, field_name)
    }

    pub(crate) fn fw_static_layout_builder_set_line_spacing(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.static_layout_builder_set_line_spacing(invocation)
    }

    pub(crate) fn fw_static_layout_builder_set_indents(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.static_layout_builder_set_indents(invocation)
    }

    pub(crate) fn fw_static_layout_builder_build(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.static_layout_builder_build(invocation)
    }

    pub(crate) fn fw_text_layout_is_fallback_line_spacing_enabled(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.text_layout_is_fallback_line_spacing_enabled(invocation)
    }

    pub(crate) fn fw_text_layout_get_line_count(&self, invocation: &DexInvocation) -> Option<i32> {
        self.text_layout_get_line_count(invocation)
    }

    pub(crate) fn fw_text_layout_get_desired_width(
        &self,
        invocation: &DexInvocation,
    ) -> Option<f32> {
        self.text_layout_get_desired_width(invocation)
    }

    pub(crate) fn fw_text_layout_get_height(&self, invocation: &DexInvocation) -> Option<i32> {
        self.text_layout_get_height(invocation)
    }

    pub(crate) fn fw_text_layout_get_line_start(&self, invocation: &DexInvocation) -> Option<i32> {
        self.text_layout_get_line_start(invocation)
    }

    pub(crate) fn fw_text_layout_get_line_end(&self, invocation: &DexInvocation) -> Option<i32> {
        self.text_layout_get_line_end(invocation)
    }

    pub(crate) fn fw_text_layout_get_line_top(&self, invocation: &DexInvocation) -> Option<i32> {
        self.text_layout_get_line_top(invocation)
    }

    pub(crate) fn fw_text_layout_get_line_for_offset(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.text_layout_get_line_for_offset(invocation)
    }

    pub(crate) fn fw_text_layout_get_line_for_vertical(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.text_layout_get_line_for_vertical(invocation)
    }

    pub(crate) fn fw_text_layout_get_line_metric(
        &self,
        invocation: &DexInvocation,
        metric: &str,
    ) -> Option<i32> {
        self.text_layout_get_line_metric(invocation, metric)
    }

    pub(crate) fn fw_text_layout_get_line_baseline(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.text_layout_get_line_baseline(invocation)
    }

    pub(crate) fn fw_text_layout_get_line_bottom(&self, invocation: &DexInvocation) -> Option<i32> {
        self.text_layout_get_line_bottom(invocation)
    }

    pub(crate) fn fw_text_layout_get_line_left(&self, invocation: &DexInvocation) -> Option<f32> {
        self.text_layout_get_line_left(invocation)
    }

    pub(crate) fn fw_text_layout_get_primary_horizontal(
        &self,
        invocation: &DexInvocation,
    ) -> Option<f32> {
        self.text_layout_get_primary_horizontal(invocation)
    }

    pub(crate) fn fw_text_layout_get_offset_for_horizontal(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.text_layout_get_offset_for_horizontal(invocation)
    }

    pub(crate) fn fw_text_layout_get_ellipsis_count(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.text_layout_get_ellipsis_count(invocation)
    }

    pub(crate) fn fw_text_layout_get_text(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.text_layout_get_text(invocation)
    }

    pub(crate) fn fw_text_layout_draw(&self, invocation: &DexInvocation) -> Option<()> {
        self.text_layout_draw(invocation)
    }

    pub(crate) fn fw_text_layout_get_paint(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.text_layout_get_paint(invocation)
    }

    pub(crate) fn fw_parse_uri(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.parse_uri(invocation)
    }

    pub(crate) fn fw_uri_component(
        &self,
        invocation: &DexInvocation,
        component: &str,
    ) -> Option<DexValue> {
        self.uri_component(invocation, component)
    }

    pub(crate) fn fw_uri_path_segments(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.uri_path_segments(invocation)
    }

    pub(crate) fn fw_uri_query_pairs(
        &self,
        invocation: &DexInvocation,
    ) -> Option<Vec<(String, String)>> {
        self.uri_query_pairs(invocation)
    }

    pub(crate) fn fw_uri_to_string(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.uri_to_string(invocation)
    }

    pub(crate) fn fw_write_content_values_string(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_content_values_string(invocation)
    }

    pub(crate) fn fw_write_content_values_long(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_content_values_long(invocation)
    }

    pub(crate) fn fw_shared_preferences_contains(&self, invocation: &DexInvocation) -> Option<i32> {
        self.shared_preferences_contains(invocation)
    }

    pub(crate) fn fw_shared_preferences_get_boolean(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.shared_preferences_get_boolean(invocation)
    }

    pub(crate) fn fw_shared_preferences_get_string(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.shared_preferences_get_string(invocation)
    }

    pub(crate) fn fw_shared_preferences_get_int(&self, invocation: &DexInvocation) -> Option<i32> {
        self.shared_preferences_get_int(invocation)
    }

    pub(crate) fn fw_shared_preferences_get_long(&self, invocation: &DexInvocation) -> Option<i64> {
        self.shared_preferences_get_long(invocation)
    }

    pub(crate) fn fw_shared_preferences_edit(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.shared_preferences_edit(invocation)
    }

    pub(crate) fn fw_shared_preferences_editor_put_boolean(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.shared_preferences_editor_put_boolean(invocation)
    }

    pub(crate) fn fw_shared_preferences_editor_put_string(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.shared_preferences_editor_put_string(invocation)
    }

    pub(crate) fn fw_shared_preferences_editor_put_int(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.shared_preferences_editor_put_int(invocation)
    }

    pub(crate) fn fw_shared_preferences_editor_put_long(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.shared_preferences_editor_put_long(invocation)
    }

    pub(crate) fn fw_shared_preferences_editor_remove(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.shared_preferences_editor_remove(invocation)
    }

    pub(crate) fn fw_shared_preferences_editor_clear(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.shared_preferences_editor_clear(invocation)
    }

    pub(crate) fn fw_shared_preferences_editor_apply(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.shared_preferences_editor_apply(invocation)
    }

    pub(crate) fn fw_shared_preferences_editor_commit(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.shared_preferences_editor_commit(invocation)
    }

    pub(crate) fn fw_bitmap_create_bitmap(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.bitmap_create_bitmap(invocation)
    }

    pub(crate) fn fw_bitmap_prepare_to_draw(&self, invocation: &DexInvocation) -> Option<()> {
        self.bitmap_prepare_to_draw(invocation)
    }

    pub(crate) fn fw_bitmap_get_dimension(
        &self,
        invocation: &DexInvocation,
        name: &str,
    ) -> Option<i32> {
        self.bitmap_get_dimension(invocation, name)
    }

    pub(crate) fn fw_bitmap_get_config(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.bitmap_get_config(invocation)
    }

    pub(crate) fn fw_initialize_line_break_config_builder(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.initialize_line_break_config_builder(invocation)
    }

    pub(crate) fn fw_line_break_config_builder_set_int(
        &self,
        invocation: &DexInvocation,
        field_name: &str,
    ) -> Option<DexValue> {
        self.line_break_config_builder_set_int(invocation, field_name)
    }

    pub(crate) fn fw_line_break_config_builder_build(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.line_break_config_builder_build(invocation)
    }

    pub(crate) fn fw_char_sequence_text(&self, value: &DexValue) -> Option<String> {
        self.char_sequence_text(value)
    }

    pub(crate) fn fw_text(&self) -> Ref<'_, TextState> {
        Ref::map(self.runtime.borrow(), |runtime| &runtime.framework.text)
    }

    pub(crate) fn fw_text_mut(&self) -> RefMut<'_, TextState> {
        RefMut::map(self.runtime.borrow_mut(), |runtime| {
            &mut runtime.framework.text
        })
    }

    pub(crate) fn fw_collections(&self) -> Ref<'_, CollectionState> {
        Ref::map(self.runtime.borrow(), |runtime| {
            &runtime.framework.collections
        })
    }

    pub(crate) fn fw_collections_mut(&self) -> RefMut<'_, CollectionState> {
        RefMut::map(self.runtime.borrow_mut(), |runtime| {
            &mut runtime.framework.collections
        })
    }

    pub(crate) fn fw_graphics(&self) -> Ref<'_, GraphicsState> {
        Ref::map(self.runtime.borrow(), |runtime| &runtime.framework.graphics)
    }

    pub(crate) fn fw_graphics_mut(&self) -> RefMut<'_, GraphicsState> {
        RefMut::map(self.runtime.borrow_mut(), |runtime| {
            &mut runtime.framework.graphics
        })
    }

    pub(crate) fn fw_view(&self) -> Ref<'_, ViewState> {
        Ref::map(self.runtime.borrow(), |runtime| &runtime.framework.view)
    }

    pub(crate) fn fw_view_mut(&self) -> RefMut<'_, ViewState> {
        RefMut::map(self.runtime.borrow_mut(), |runtime| {
            &mut runtime.framework.view
        })
    }

    pub(crate) fn fw_app(&self) -> Ref<'_, AppState> {
        Ref::map(self.runtime.borrow(), |runtime| &runtime.framework.app)
    }

    pub(crate) fn fw_app_mut(&self) -> RefMut<'_, AppState> {
        RefMut::map(self.runtime.borrow_mut(), |runtime| {
            &mut runtime.framework.app
        })
    }

    pub(crate) fn fw_resources(&self) -> Ref<'_, ResourcesState> {
        Ref::map(self.runtime.borrow(), |runtime| {
            &runtime.framework.resources
        })
    }

    pub(crate) fn fw_resources_mut(&self) -> RefMut<'_, ResourcesState> {
        RefMut::map(self.runtime.borrow_mut(), |runtime| {
            &mut runtime.framework.resources
        })
    }

    pub(crate) fn fw_storage(&self) -> Ref<'_, StorageState> {
        Ref::map(self.runtime.borrow(), |runtime| &runtime.framework.storage)
    }

    pub(crate) fn fw_storage_mut(&self) -> RefMut<'_, StorageState> {
        RefMut::map(self.runtime.borrow_mut(), |runtime| {
            &mut runtime.framework.storage
        })
    }

    pub(crate) fn fw_io_net(&self) -> Ref<'_, IoNetState> {
        Ref::map(self.runtime.borrow(), |runtime| &runtime.framework.io_net)
    }

    pub(crate) fn fw_io_net_mut(&self) -> RefMut<'_, IoNetState> {
        RefMut::map(self.runtime.borrow_mut(), |runtime| {
            &mut runtime.framework.io_net
        })
    }

    pub(crate) fn fw_display_size(&self) -> DisplaySize {
        self.display_size()
    }

    pub(crate) fn fw_rect_set(&self, invocation: &DexInvocation) -> Option<()> {
        self.rect_set(invocation)
    }

    pub(crate) fn fw_rect_set_from_rect(&self, invocation: &DexInvocation) -> Option<()> {
        self.rect_set_from_rect(invocation)
    }

    pub(crate) fn fw_rect_set_empty(&self, invocation: &DexInvocation) -> Option<()> {
        self.rect_set_empty(invocation)
    }

    pub(crate) fn fw_rect_dimension(&self, invocation: &DexInvocation, name: &str) -> Option<i32> {
        self.rect_dimension(invocation, name)
    }

    pub(crate) fn fw_initialize_rectf(&self, invocation: &DexInvocation) -> Option<()> {
        self.initialize_rectf(invocation)
    }

    pub(crate) fn fw_rectf_set(&self, invocation: &DexInvocation) -> Option<()> {
        self.rectf_set(invocation)
    }

    pub(crate) fn fw_rectf_dimension(&self, invocation: &DexInvocation, name: &str) -> Option<f32> {
        self.rectf_dimension(invocation, name)
    }

    pub(crate) fn fw_insets_of(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.android_graphics_insets_of(invocation)
    }

    pub(crate) fn fw_blend_mode_color_filter_init(&self, invocation: &DexInvocation) -> Option<()> {
        self.blend_mode_color_filter_init(invocation)
    }

    pub(crate) fn fw_outline_set_round_rect(&self, invocation: &DexInvocation) -> Option<()> {
        self.outline_set_round_rect(invocation)
    }

    pub(crate) fn fw_outline_set_path(&self, invocation: &DexInvocation) -> Option<()> {
        self.outline_set_path(invocation)
    }

    pub(crate) fn fw_outline_set_alpha(&self, invocation: &DexInvocation) -> Option<()> {
        self.outline_set_alpha(invocation)
    }

    pub(crate) fn fw_initialize_matrix(&self, invocation: &DexInvocation) -> Option<()> {
        self.initialize_matrix(invocation)
    }

    pub(crate) fn fw_matrix_reset(&self, invocation: &DexInvocation) -> Option<()> {
        self.matrix_reset(invocation)
    }

    pub(crate) fn fw_matrix_translate(&self, invocation: &DexInvocation) -> Option<i32> {
        self.matrix_translate(invocation)
    }

    pub(crate) fn fw_matrix_set_translate(&self, invocation: &DexInvocation) -> Option<()> {
        self.matrix_set_translate(invocation)
    }

    pub(crate) fn fw_matrix_set_values(&self, invocation: &DexInvocation) -> Option<()> {
        self.matrix_set_values(invocation)
    }

    pub(crate) fn fw_matrix_get_values(&self, invocation: &DexInvocation) -> Option<()> {
        self.matrix_get_values(invocation)
    }

    pub(crate) fn fw_path_set_fill_type(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_set_fill_type(invocation)
    }

    pub(crate) fn fw_path_get_fill_type(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.path_get_fill_type(invocation)
    }

    pub(crate) fn fw_path_transform(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_transform(invocation)
    }

    pub(crate) fn fw_path_compute_bounds(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_compute_bounds(invocation)
    }

    pub(crate) fn fw_path_is_empty(&self, invocation: &DexInvocation) -> Option<i32> {
        self.path_is_empty(invocation)
    }

    pub(crate) fn fw_path_rewind(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_rewind(invocation)
    }

    pub(crate) fn fw_path_move_to(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_move_to(invocation)
    }

    pub(crate) fn fw_path_line_to(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_line_to(invocation)
    }

    pub(crate) fn fw_path_r_line_to(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_r_line_to(invocation)
    }

    pub(crate) fn fw_path_quad_to(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_quad_to(invocation)
    }

    pub(crate) fn fw_path_cubic_to(
        &self,
        invocation: &DexInvocation,
        relative: bool,
    ) -> Option<()> {
        self.path_cubic_to(invocation, relative)
    }

    pub(crate) fn fw_path_add_rect(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_add_rect(invocation)
    }

    pub(crate) fn fw_path_op(&self, invocation: &DexInvocation) -> Option<i32> {
        self.path_op(invocation)
    }

    pub(crate) fn fw_path_add_round_rect(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_add_round_rect(invocation)
    }

    pub(crate) fn fw_path_close(&self, invocation: &DexInvocation) -> Option<()> {
        self.path_close(invocation)
    }

    pub(crate) fn fw_canvas_init_with_bitmap(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_init_with_bitmap(invocation)
    }

    pub(crate) fn fw_canvas_translate(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_translate(invocation)
    }

    pub(crate) fn fw_canvas_scale(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_scale(invocation)
    }

    pub(crate) fn fw_canvas_rotate(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_rotate(invocation)
    }

    pub(crate) fn fw_canvas_save(&self, invocation: &DexInvocation) -> Option<i32> {
        self.canvas_save(invocation)
    }

    pub(crate) fn fw_canvas_save_layer(&self, invocation: &DexInvocation) -> Option<i32> {
        self.canvas_save_layer(invocation)
    }

    pub(crate) fn fw_canvas_restore(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_restore(invocation)
    }

    pub(crate) fn fw_canvas_set_z_enabled(
        &self,
        invocation: &DexInvocation,
        enabled: bool,
    ) -> Option<()> {
        self.canvas_set_z_enabled(invocation, enabled)
    }

    pub(crate) fn fw_canvas_concat_matrix(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_concat_matrix(invocation)
    }

    pub(crate) fn fw_canvas_clip_rect_region_op(&self, invocation: &DexInvocation) -> Option<i32> {
        self.canvas_clip_rect_region_op(invocation)
    }

    pub(crate) fn fw_canvas_clip_path_region_op(&self, invocation: &DexInvocation) -> Option<i32> {
        self.canvas_clip_path_region_op(invocation)
    }

    pub(crate) fn fw_canvas_is_hardware_accelerated(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.canvas_is_hardware_accelerated(invocation)
    }

    pub(crate) fn fw_canvas_get_clip_bounds(&self, invocation: &DexInvocation) -> Option<i32> {
        self.canvas_get_clip_bounds(invocation)
    }

    pub(crate) fn fw_canvas_draw_line(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_draw_line(invocation)
    }

    pub(crate) fn fw_canvas_draw_rect(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_draw_rect(invocation)
    }

    pub(crate) fn fw_canvas_draw_circle(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_draw_circle(invocation)
    }

    pub(crate) fn fw_canvas_draw_round_rect(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_draw_round_rect(invocation)
    }

    pub(crate) fn fw_canvas_draw_path(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_draw_path(invocation)
    }

    pub(crate) fn fw_canvas_draw_bitmap_rect(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_draw_bitmap_rect(invocation)
    }

    pub(crate) fn fw_canvas_draw_bitmap_at(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_draw_bitmap_at(invocation)
    }

    pub(crate) fn fw_canvas_draw_render_node(&self, invocation: &DexInvocation) -> Option<()> {
        self.canvas_draw_render_node(invocation)
    }

    pub(crate) fn fw_render_node_init(&self, invocation: &DexInvocation) -> Option<()> {
        self.render_node_init(invocation)
    }

    pub(crate) fn fw_render_node_set_clip_to_bounds(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.render_node_set_clip_to_bounds(invocation)
    }

    pub(crate) fn fw_render_node_begin_recording(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.render_node_begin_recording(invocation)
    }

    pub(crate) fn fw_render_node_end_recording(&self, invocation: &DexInvocation) -> Option<()> {
        self.render_node_end_recording(invocation)
    }

    pub(crate) fn fw_render_node_discard_display_list(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.render_node_discard_display_list(invocation)
    }

    pub(crate) fn fw_render_node_has_display_list(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.render_node_has_display_list(invocation)
    }

    pub(crate) fn fw_render_node_get_position_dimension(
        &self,
        invocation: &DexInvocation,
        name: &str,
    ) -> Option<i32> {
        self.render_node_get_position_dimension(invocation, name)
    }

    pub(crate) fn fw_render_node_get_unique_id(&self, invocation: &DexInvocation) -> Option<i64> {
        self.render_node_get_unique_id(invocation)
    }

    pub(crate) fn fw_render_node_offset_position(
        &self,
        invocation: &DexInvocation,
        horizontal: bool,
    ) -> Option<i32> {
        self.render_node_offset_position(invocation, horizontal)
    }

    pub(crate) fn fw_render_node_get_matrix(&self, invocation: &DexInvocation) -> Option<()> {
        self.render_node_get_matrix(invocation)
    }

    pub(crate) fn fw_render_node_get_float_property(
        &self,
        invocation: &DexInvocation,
        property: &str,
    ) -> Option<f32> {
        self.render_node_get_float_property(invocation, property)
    }

    pub(crate) fn fw_render_node_get_int_property(
        &self,
        invocation: &DexInvocation,
        property: &str,
    ) -> Option<i32> {
        self.render_node_get_int_property(invocation, property)
    }

    pub(crate) fn fw_render_node_get_bool_property(
        &self,
        invocation: &DexInvocation,
        property: &str,
    ) -> Option<i32> {
        self.render_node_get_bool_property(invocation, property)
    }

    pub(crate) fn fw_render_node_set_compositing_layer(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.render_node_set_compositing_layer(invocation)
    }

    pub(crate) fn fw_render_node_set_float_property(
        &self,
        invocation: &DexInvocation,
        property: &str,
    ) -> Option<i32> {
        self.render_node_set_float_property(invocation, property)
    }

    pub(crate) fn fw_render_node_set_int_property(
        &self,
        invocation: &DexInvocation,
        property: &str,
    ) -> Option<i32> {
        self.render_node_set_int_property(invocation, property)
    }

    pub(crate) fn fw_render_node_set_clip_to_outline(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.render_node_set_clip_to_outline(invocation)
    }

    pub(crate) fn fw_render_node_set_elevation(&self, invocation: &DexInvocation) -> Option<i32> {
        self.render_node_set_elevation(invocation)
    }

    pub(crate) fn fw_render_node_set_alpha(&self, invocation: &DexInvocation) -> Option<i32> {
        self.render_node_set_alpha(invocation)
    }

    pub(crate) fn fw_render_node_set_scale_x(&self, invocation: &DexInvocation) -> Option<i32> {
        self.render_node_set_scale_x(invocation)
    }

    pub(crate) fn fw_render_node_set_scale_y(&self, invocation: &DexInvocation) -> Option<i32> {
        self.render_node_set_scale_y(invocation)
    }

    pub(crate) fn fw_render_node_set_position(&self, invocation: &DexInvocation) -> Option<i32> {
        self.render_node_set_position(invocation)
    }

    pub(crate) fn fw_render_node_set_pivot_x(&self, invocation: &DexInvocation) -> Option<i32> {
        self.render_node_set_pivot_x(invocation)
    }

    pub(crate) fn fw_render_node_set_pivot_y(&self, invocation: &DexInvocation) -> Option<i32> {
        self.render_node_set_pivot_y(invocation)
    }

    pub(crate) fn fw_render_node_set_has_overlapping_rendering(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.render_node_set_has_overlapping_rendering(invocation)
    }

    pub(crate) fn fw_render_node_set_outline(&self, invocation: &DexInvocation) -> Option<i32> {
        self.render_node_set_outline(invocation)
    }

    pub(crate) fn fw_paint_style_values(&self) -> DexValue {
        self.paint_style_values()
    }

    pub(crate) fn fw_paint_cap_values(&self) -> DexValue {
        self.paint_cap_values()
    }

    pub(crate) fn fw_paint_join_values(&self) -> DexValue {
        self.paint_join_values()
    }

    pub(crate) fn fw_paint_init_default(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_init_default(invocation)
    }

    pub(crate) fn fw_paint_get_text_bounds(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_get_text_bounds(invocation)
    }

    pub(crate) fn fw_paint_get_flags(&self, invocation: &DexInvocation) -> Option<i32> {
        self.paint_get_flags(invocation)
    }

    pub(crate) fn fw_paint_get_color(&self, invocation: &DexInvocation) -> Option<i32> {
        self.paint_get_color(invocation)
    }

    pub(crate) fn fw_paint_get_color_long(&self, invocation: &DexInvocation) -> Option<i64> {
        self.paint_get_color_long(invocation)
    }

    pub(crate) fn fw_paint_get_alpha(&self, invocation: &DexInvocation) -> Option<i32> {
        self.paint_get_alpha(invocation)
    }

    pub(crate) fn fw_paint_is_filter_bitmap(&self, invocation: &DexInvocation) -> Option<i32> {
        self.paint_is_filter_bitmap(invocation)
    }

    pub(crate) fn fw_paint_get_text_size(&self, invocation: &DexInvocation) -> Option<f32> {
        self.paint_get_text_size(invocation)
    }

    pub(crate) fn fw_paint_get_text_scale_x(&self, invocation: &DexInvocation) -> Option<f32> {
        self.paint_get_text_scale_x(invocation)
    }

    pub(crate) fn fw_paint_get_letter_spacing(&self, invocation: &DexInvocation) -> Option<f32> {
        self.paint_get_letter_spacing(invocation)
    }

    pub(crate) fn fw_paint_get_text_locale(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.paint_get_text_locale(invocation)
    }

    pub(crate) fn fw_paint_get_stroke_width(&self, invocation: &DexInvocation) -> Option<f32> {
        self.paint_get_stroke_width(invocation)
    }

    pub(crate) fn fw_paint_get_stroke_miter(&self, invocation: &DexInvocation) -> Option<f32> {
        self.paint_get_stroke_miter(invocation)
    }

    pub(crate) fn fw_paint_get_stroke_cap(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.paint_get_stroke_cap(invocation)
    }

    pub(crate) fn fw_paint_get_stroke_join(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.paint_get_stroke_join(invocation)
    }

    pub(crate) fn fw_paint_set_flags(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_flags(invocation)
    }

    pub(crate) fn fw_paint_set_hinting(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_hinting(invocation)
    }

    pub(crate) fn fw_paint_set_color(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_color(invocation)
    }

    pub(crate) fn fw_paint_set_color_long(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_color_long(invocation)
    }

    pub(crate) fn fw_paint_set_alpha(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_alpha(invocation)
    }

    pub(crate) fn fw_paint_set_text_size(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_text_size(invocation)
    }

    pub(crate) fn fw_paint_set_text_scale_x(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_text_scale_x(invocation)
    }

    pub(crate) fn fw_paint_set_letter_spacing(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_letter_spacing(invocation)
    }

    pub(crate) fn fw_paint_set_stroke_width(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_stroke_width(invocation)
    }

    pub(crate) fn fw_paint_set_stroke_miter(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_stroke_miter(invocation)
    }

    pub(crate) fn fw_paint_set_stroke_cap(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_stroke_cap(invocation)
    }

    pub(crate) fn fw_paint_set_stroke_join(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_stroke_join(invocation)
    }

    pub(crate) fn fw_paint_set_shader(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.paint_set_shader(invocation)
    }

    pub(crate) fn fw_paint_set_style(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_style(invocation)
    }

    pub(crate) fn fw_paint_set_blend_mode(&self, invocation: &DexInvocation) -> Option<()> {
        self.paint_set_blend_mode(invocation)
    }

    pub(crate) fn fw_paint_set_color_filter(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.paint_set_color_filter(invocation)
    }

    pub(crate) fn fw_paint_set_typeface(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.paint_set_typeface(invocation)
    }

    pub(crate) fn fw_drawable_set_bounds_from_rect(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.drawable_set_bounds_from_rect(invocation)
    }

    pub(crate) fn fw_drawable_set_hotspot(&self, invocation: &DexInvocation) -> Option<()> {
        self.drawable_set_hotspot(invocation)
    }

    pub(crate) fn fw_drawable_set_state(&self, invocation: &DexInvocation) -> Option<i32> {
        self.drawable_set_state(invocation)
    }

    pub(crate) fn fw_drawable_set_visible(&self, invocation: &DexInvocation) -> Option<i32> {
        self.drawable_set_visible(invocation)
    }

    pub(crate) fn fw_bitmap_drawable_get_bitmap(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.bitmap_drawable_get_bitmap(invocation)
    }

    pub(crate) fn fw_request_layout_traversal(&self) {
        self.runtime.borrow_mut().request_layout_traversal();
    }

    pub(crate) fn fw_add_view_tree_observer_global_layout_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.add_view_tree_observer_global_layout_listener(invocation)
    }

    pub(crate) fn fw_remove_view_tree_observer_global_layout_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.remove_view_tree_observer_global_layout_listener(invocation)
    }

    pub(crate) fn fw_add_view_tree_observer_scroll_changed_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.add_view_tree_observer_scroll_changed_listener(invocation)
    }

    pub(crate) fn fw_remove_view_tree_observer_scroll_changed_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.remove_view_tree_observer_scroll_changed_listener(invocation)
    }

    pub(crate) fn fw_add_view_tree_observer_pre_draw_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.add_view_tree_observer_pre_draw_listener(invocation)
    }

    pub(crate) fn fw_remove_view_tree_observer_pre_draw_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.remove_view_tree_observer_pre_draw_listener(invocation)
    }

    pub(crate) fn fw_add_view_tree_observer_draw_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.add_view_tree_observer_draw_listener(invocation)
    }

    pub(crate) fn fw_remove_view_tree_observer_draw_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.remove_view_tree_observer_draw_listener(invocation)
    }

    pub(crate) fn fw_add_view_tree_observer_window_focus_change_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.add_view_tree_observer_window_focus_change_listener(invocation)
    }

    pub(crate) fn fw_remove_view_tree_observer_window_focus_change_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.remove_view_tree_observer_window_focus_change_listener(invocation)
    }

    pub(crate) fn fw_add_view_tree_observer_touch_mode_change_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.add_view_tree_observer_touch_mode_change_listener(invocation)
    }

    pub(crate) fn fw_remove_view_tree_observer_touch_mode_change_listener(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.remove_view_tree_observer_touch_mode_change_listener(invocation)
    }

    pub(crate) fn fw_set_text_view_text_and_dispatch(
        &self,
        invocation: &DexInvocation,
        depth: usize,
    ) -> Result<()> {
        self.set_text_view_text_and_dispatch(invocation, depth)
    }

    pub(crate) fn fw_set_text_view_text_resource_and_dispatch(
        &self,
        invocation: &DexInvocation,
        depth: usize,
    ) -> Result<()> {
        self.set_text_view_text_resource_and_dispatch(invocation, depth)
    }

    pub(crate) fn fw_read_text_view_text(&self, invocation: &DexInvocation) -> Option<DexValue> {
        self.read_text_view_text(invocation)
    }

    pub(crate) fn fw_text_view_get_paint(&self, invocation: &DexInvocation) -> Option<DexValue> {
        super::text_view_get_paint(invocation)
    }

    pub(crate) fn fw_read_text_view_selection_start(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.read_text_view_selection_start(invocation)
    }

    pub(crate) fn fw_read_text_view_selection_end(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.read_text_view_selection_end(invocation)
    }

    pub(crate) fn fw_write_text_view_selection_from_invocation(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.write_text_view_selection_from_invocation(invocation)
    }

    pub(crate) fn fw_write_text_view_cursor_visible(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.write_text_view_cursor_visible(invocation)
    }

    pub(crate) fn fw_read_text_view_cursor_visible(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        self.read_text_view_cursor_visible(invocation)
    }

    pub(crate) fn fw_write_text_view_width(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_view_int_field_and_request_layout(invocation, &super::text_view_width_field())
    }

    pub(crate) fn fw_write_text_view_text_size(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_text_view_text_size(invocation)
    }

    pub(crate) fn fw_write_text_view_text_color(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_text_view_text_color(invocation)
    }

    pub(crate) fn fw_write_text_view_text_appearance(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        self.write_text_view_text_appearance(invocation)
    }

    pub(crate) fn fw_write_text_view_text_watcher(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_text_view_text_watcher(invocation)
    }

    pub(crate) fn fw_write_view_listener_field(
        &self,
        invocation: &DexInvocation,
        class_descriptor: &str,
        type_descriptor: &str,
        field_name: &str,
    ) -> Option<()> {
        self.write_view_listener_field(invocation, class_descriptor, type_descriptor, field_name)
    }

    pub(crate) fn fw_write_view_visibility(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_view_visibility(invocation)
    }

    pub(crate) fn fw_write_image_view_resource(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_image_view_resource(invocation)
    }

    pub(crate) fn fw_write_image_view_drawable(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_image_view_drawable(invocation)
    }

    pub(crate) fn fw_read_image_view_drawable(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.read_image_view_drawable(invocation)
    }

    pub(crate) fn fw_write_image_view_tint_list(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_image_view_tint_list(invocation)
    }

    pub(crate) fn fw_read_image_view_tint_list(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.read_image_view_tint_list(invocation)
    }

    pub(crate) fn fw_write_image_view_tint_mode(&self, invocation: &DexInvocation) -> Option<()> {
        self.write_image_view_tint_mode(invocation)
    }

    pub(crate) fn fw_read_image_view_tint_mode(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        self.read_image_view_tint_mode(invocation)
    }

    pub(super) fn invoke_registered_framework_method(
        &self,
        method: &DexMethodId,
        invocation: Option<&DexInvocation>,
        depth: usize,
        caller_class: Option<&str>,
    ) -> Result<Option<DexExecutionResult>> {
        if method.name == "getClass" && method.proto.descriptor_is("()Ljava/lang/Class;") {
            let Some(invocation) = invocation else {
                return Ok(None);
            };
            return Ok(
                super::reflection::object_get_class(invocation).map(DexExecutionResult::Value)
            );
        }

        if method.name == "clone"
            && method.proto.descriptor_is("()Ljava/lang/Object;")
            && method.class_descriptor.starts_with('[')
        {
            let Some(invocation) = invocation else {
                return Ok(None);
            };
            return Ok(self
                .clone_array_object(invocation)
                .map(DexExecutionResult::Value));
        }

        let proto = method.proto.descriptor();
        let registry = FrameworkRegistry::global();
        // cite: art interpreter_common.h#DoInvoke, FindMethodToCall
        // Java dispatch is virtual: a framework object reached through a
        // superclass-typed reference still runs its own override.
        let mut dispatched_method = None;
        let mut handler = None;
        if let Some(invocation) = invocation {
            if matches!(
                invocation.kind,
                crate::dex_interpreter::DexInvokeKind::Virtual
                    | crate::dex_interpreter::DexInvokeKind::Interface
            ) {
                if let Some(receiver_descriptor) = invocation
                    .arguments
                    .first()
                    .and_then(value_class_descriptor)
                {
                    if receiver_descriptor != method.class_descriptor {
                        if let Some((declaring, found)) = registry.method_in_class_hierarchy(
                            receiver_descriptor,
                            method.name.as_str(),
                            proto.as_str(),
                        ) {
                            handler = Some(found);
                            dispatched_method = Some(DexMethodId {
                                class_descriptor: declaring.to_owned(),
                                name: method.name.clone(),
                                proto: method.proto.clone(),
                            });
                        }
                    }
                }
            }
        }
        let handler = match handler {
            Some(handler) => Some(handler),
            None => registry.method(
                method.class_descriptor.as_str(),
                method.name.as_str(),
                proto.as_str(),
            ),
        };
        let Some(handler) = handler else {
            return Ok(None);
        };
        let method = dispatched_method.as_ref().unwrap_or(method);
        let mut call = FrameworkCall::new(self, method, invocation, depth, caller_class);
        handler(&mut call)
    }
}
