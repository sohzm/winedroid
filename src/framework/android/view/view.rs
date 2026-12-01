use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base View.java#View, MeasureSpec, AccessibilityDelegate, OnClickListener, OnLongClickListener, OnKeyListener, OnTouchListener, OnDragListener, OnAttachStateChangeListener, OnApplyWindowInsetsListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/View;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Landroid/graphics/drawable/Drawable$Callback;",
            "Landroid/view/KeyEvent$Callback;",
            "Landroid/view/accessibility/AccessibilityEventSource;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base View.java#View
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            // cite: frameworks-base View.java#onFinishInflate, onAttachedToWindow, onDetachedFromWindow
            MethodSpec {
                name: "onFinishInflate",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onAttachedToWindow",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onDetachedFromWindow",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base View.java#performClick
            MethodSpec {
                name: "performClick",
                proto: "()Z",
                handler: perform_click,
            },
            // cite: frameworks-base View.java#measure
            MethodSpec {
                name: "measure",
                proto: "(II)V",
                handler: measure,
            },
            // cite: frameworks-base View.java#transformMatrixToGlobal, transformMatrixToLocal
            MethodSpec {
                name: "transformMatrixToGlobal",
                proto: "(Landroid/graphics/Matrix;)V",
                handler: transform_matrix,
            },
            MethodSpec {
                name: "transformMatrixToLocal",
                proto: "(Landroid/graphics/Matrix;)V",
                handler: transform_matrix,
            },
            // cite: frameworks-base View.java#setTag, getTag
            MethodSpec {
                name: "setTag",
                proto: "(ILjava/lang/Object;)V",
                handler: set_tag_keyed,
            },
            MethodSpec {
                name: "setTag",
                proto: "(Ljava/lang/Object;)V",
                handler: set_tag_default,
            },
            MethodSpec {
                name: "getTag",
                proto: "(I)Ljava/lang/Object;",
                handler: get_tag_keyed,
            },
            MethodSpec {
                name: "getTag",
                proto: "()Ljava/lang/Object;",
                handler: get_tag_default,
            },
            // cite: frameworks-base View.java#getParent
            MethodSpec {
                name: "getParent",
                proto: "()Landroid/view/ViewParent;",
                handler: get_parent,
            },
            // cite: frameworks-base View.java#getDisplay
            MethodSpec {
                name: "getDisplay",
                proto: "()Landroid/view/Display;",
                handler: get_display,
            },
            // cite: frameworks-base View.java#isInEditMode
            MethodSpec {
                name: "isInEditMode",
                proto: "()Z",
                handler: is_in_edit_mode,
            },
            // cite: frameworks-base View.java#getRootView
            MethodSpec {
                name: "getRootView",
                proto: "()Landroid/view/View;",
                handler: get_root_view,
            },
            // cite: frameworks-base View.java#getRootWindowInsets
            MethodSpec {
                name: "getRootWindowInsets",
                proto: "()Landroid/view/WindowInsets;",
                handler: get_root_window_insets,
            },
            // cite: frameworks-base View.java#getWindowInsetsController
            MethodSpec {
                name: "getWindowInsetsController",
                proto: "()Landroid/view/WindowInsetsController;",
                handler: get_window_insets_controller,
            },
            // cite: frameworks-base View.java#findOnBackInvokedDispatcher
            MethodSpec {
                name: "findOnBackInvokedDispatcher",
                proto: "()Landroid/window/OnBackInvokedDispatcher;",
                handler: find_on_back_invoked_dispatcher,
            },
            // cite: frameworks-base View.java#getHandler
            MethodSpec {
                name: "getHandler",
                proto: "()Landroid/os/Handler;",
                handler: get_handler,
            },
            // cite: frameworks-base View.java#getViewTreeObserver
            MethodSpec {
                name: "getViewTreeObserver",
                proto: "()Landroid/view/ViewTreeObserver;",
                handler: get_view_tree_observer,
            },
            // cite: frameworks-base View.java#addOnAttachStateChangeListener, removeOnAttachStateChangeListener
            MethodSpec {
                name: "addOnAttachStateChangeListener",
                proto: "(Landroid/view/View$OnAttachStateChangeListener;)V",
                handler: add_on_attach_state_change_listener,
            },
            MethodSpec {
                name: "removeOnAttachStateChangeListener",
                proto: "(Landroid/view/View$OnAttachStateChangeListener;)V",
                handler: remove_on_attach_state_change_listener,
            },
            // cite: frameworks-base View.java#isAttachedToWindow, isHardwareAccelerated, hasWindowFocus
            MethodSpec {
                name: "isAttachedToWindow",
                proto: "()Z",
                handler: is_attached_to_window,
            },
            MethodSpec {
                name: "isHardwareAccelerated",
                proto: "()Z",
                handler: is_hardware_accelerated,
            },
            MethodSpec {
                name: "hasWindowFocus",
                proto: "()Z",
                handler: has_window_focus,
            },
            // cite: frameworks-base View.java#layout, setLeft, setTop, setRight, setBottom
            MethodSpec {
                name: "layout",
                proto: "(IIII)V",
                handler: layout,
            },
            MethodSpec {
                name: "setLeft",
                proto: "(I)V",
                handler: set_bound,
            },
            MethodSpec {
                name: "setTop",
                proto: "(I)V",
                handler: set_bound,
            },
            MethodSpec {
                name: "setRight",
                proto: "(I)V",
                handler: set_bound,
            },
            MethodSpec {
                name: "setBottom",
                proto: "(I)V",
                handler: set_bound,
            },
            // cite: frameworks-base View.java#setMeasuredDimension, onMeasure, onLayout
            MethodSpec {
                name: "setMeasuredDimension",
                proto: "(II)V",
                handler: set_measured_dimension,
            },
            MethodSpec {
                name: "onMeasure",
                proto: "(II)V",
                handler: on_measure,
            },
            MethodSpec {
                name: "onLayout",
                proto: "(ZIIII)V",
                handler: on_layout,
            },
            // cite: frameworks-base View.java#draw, onDraw, dispatchDraw
            MethodSpec {
                name: "draw",
                proto: "(Landroid/graphics/Canvas;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onDraw",
                proto: "(Landroid/graphics/Canvas;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "dispatchDraw",
                proto: "(Landroid/graphics/Canvas;)V",
                handler: noop_void,
            },
            // cite: frameworks-base View.java#invalidate
            MethodSpec {
                name: "invalidate",
                proto: "()V",
                handler: invalidate,
            },
            // cite: frameworks-base View.java#getMeasuredWidth, getMeasuredHeight
            MethodSpec {
                name: "getMeasuredWidth",
                proto: "()I",
                handler: get_measured_dimension,
            },
            MethodSpec {
                name: "getMeasuredHeight",
                proto: "()I",
                handler: get_measured_dimension,
            },
            // cite: frameworks-base View.java#unscheduleDrawable
            MethodSpec {
                name: "unscheduleDrawable",
                proto: "(Landroid/graphics/drawable/Drawable;)V",
                handler: unschedule_drawable,
            },
            // cite: frameworks-base View.java#getResources
            MethodSpec {
                name: "getResources",
                proto: "()Landroid/content/res/Resources;",
                handler: get_resources,
            },
            // cite: frameworks-base View.java#setForeground, mForegroundInfo
            MethodSpec {
                name: "setForeground",
                proto: "(Landroid/graphics/drawable/Drawable;)V",
                handler: set_foreground,
            },
            // cite: frameworks-base View.java#setBackground, setBackgroundDrawable, setBackgroundColor, setBackgroundResource, getBackground
            MethodSpec {
                name: "setBackground",
                proto: "(Landroid/graphics/drawable/Drawable;)V",
                handler: set_background,
            },
            MethodSpec {
                name: "setBackgroundDrawable",
                proto: "(Landroid/graphics/drawable/Drawable;)V",
                handler: set_background,
            },
            MethodSpec {
                name: "setBackgroundColor",
                proto: "(I)V",
                handler: set_background_color,
            },
            MethodSpec {
                name: "setBackgroundResource",
                proto: "(I)V",
                handler: set_background_resource,
            },
            MethodSpec {
                name: "getBackground",
                proto: "()Landroid/graphics/drawable/Drawable;",
                handler: get_background,
            },
            // cite: frameworks-base View.java#setMinimumWidth, setMinimumHeight
            MethodSpec {
                name: "setMinimumWidth",
                proto: "(I)V",
                handler: set_minimum_width,
            },
            MethodSpec {
                name: "setMinimumHeight",
                proto: "(I)V",
                handler: set_minimum_height,
            },
            // cite: frameworks-base View.java#setBackgroundTintList, getBackgroundTintList, setBackgroundTintMode, getBackgroundTintMode
            MethodSpec {
                name: "setBackgroundTintList",
                proto: "(Landroid/content/res/ColorStateList;)V",
                handler: set_background_tint_list,
            },
            MethodSpec {
                name: "getBackgroundTintList",
                proto: "()Landroid/content/res/ColorStateList;",
                handler: get_background_tint_list,
            },
            MethodSpec {
                name: "setBackgroundTintMode",
                proto: "(Landroid/graphics/PorterDuff$Mode;)V",
                handler: set_background_tint_mode,
            },
            MethodSpec {
                name: "getBackgroundTintMode",
                proto: "()Landroid/graphics/PorterDuff$Mode;",
                handler: get_background_tint_mode,
            },
            // cite: frameworks-base View.java#setOutlineProvider, getOutlineProvider
            MethodSpec {
                name: "setOutlineProvider",
                proto: "(Landroid/view/ViewOutlineProvider;)V",
                handler: set_outline_provider,
            },
            MethodSpec {
                name: "getOutlineProvider",
                proto: "()Landroid/view/ViewOutlineProvider;",
                handler: get_outline_provider,
            },
            // cite: frameworks-base View.java#setContentDescription, getContentDescription, setTooltipText, getTooltipText
            MethodSpec {
                name: "setContentDescription",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: set_content_description,
            },
            MethodSpec {
                name: "getContentDescription",
                proto: "()Ljava/lang/CharSequence;",
                handler: get_content_description,
            },
            MethodSpec {
                name: "setTooltipText",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: set_tooltip_text,
            },
            MethodSpec {
                name: "getTooltipText",
                proto: "()Ljava/lang/CharSequence;",
                handler: get_tooltip_text,
            },
            // cite: frameworks-base View.java#getContext
            MethodSpec {
                name: "getContext",
                proto: "()Landroid/content/Context;",
                handler: get_context,
            },
            // cite: frameworks-base View.java#getWindowToken, getApplicationWindowToken
            MethodSpec {
                name: "getWindowToken",
                proto: "()Landroid/os/IBinder;",
                handler: get_window_token,
            },
            MethodSpec {
                name: "getApplicationWindowToken",
                proto: "()Landroid/os/IBinder;",
                handler: get_window_token,
            },
            // cite: frameworks-base View.java#getAutofillId
            MethodSpec {
                name: "getAutofillId",
                proto: "()Landroid/view/autofill/AutofillId;",
                handler: get_autofill_id,
            },
            // cite: frameworks-base View.java#isLaidOut, isShowingLayoutBounds, isInTouchMode
            MethodSpec {
                name: "isLaidOut",
                proto: "()Z",
                handler: is_laid_out,
            },
            MethodSpec {
                name: "isShowingLayoutBounds",
                proto: "()Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "isInTouchMode",
                proto: "()Z",
                handler: return_zero,
            },
            // cite: frameworks-base View.java#getWidth, getHeight, getLeft, getTop, getRight, getBottom, getScrollX, getScrollY, getMinimumWidth, getMinimumHeight, getLayoutDirection
            MethodSpec {
                name: "getWidth",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getHeight",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getLeft",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getTop",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getRight",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getBottom",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getScrollX",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getScrollY",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getMinimumWidth",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getMinimumHeight",
                proto: "()I",
                handler: get_dimension,
            },
            MethodSpec {
                name: "getLayoutDirection",
                proto: "()I",
                handler: get_dimension,
            },
            // cite: frameworks-base View.java#getLocationOnScreen, getLocationInWindow
            MethodSpec {
                name: "getLocationOnScreen",
                proto: "([I)V",
                handler: get_location_on_screen,
            },
            MethodSpec {
                name: "getLocationInWindow",
                proto: "([I)V",
                handler: get_location_in_window,
            },
            // cite: frameworks-base View.java#getWindowVisibleDisplayFrame
            MethodSpec {
                name: "getWindowVisibleDisplayFrame",
                proto: "(Landroid/graphics/Rect;)V",
                handler: get_window_visible_display_frame,
            },
            // cite: frameworks-base View.java#setPadding, getPaddingLeft, getPaddingTop, getPaddingRight, getPaddingBottom
            MethodSpec {
                name: "setPadding",
                proto: "(IIII)V",
                handler: set_padding,
            },
            MethodSpec {
                name: "getPaddingLeft",
                proto: "()I",
                handler: get_padding,
            },
            MethodSpec {
                name: "getPaddingTop",
                proto: "()I",
                handler: get_padding,
            },
            MethodSpec {
                name: "getPaddingRight",
                proto: "()I",
                handler: get_padding,
            },
            MethodSpec {
                name: "getPaddingBottom",
                proto: "()I",
                handler: get_padding,
            },
            // cite: frameworks-base View.java#setOnApplyWindowInsetsListener, setWindowInsetsAnimationCallback, setViewTranslationCallback
            MethodSpec {
                name: "setOnApplyWindowInsetsListener",
                proto: "(Landroid/view/View$OnApplyWindowInsetsListener;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setWindowInsetsAnimationCallback",
                proto: "(Landroid/view/WindowInsetsAnimation$Callback;)V",
                handler: set_window_insets_animation_callback,
            },
            MethodSpec {
                name: "setViewTranslationCallback",
                proto: "(Landroid/view/translation/ViewTranslationCallback;)V",
                handler: set_view_translation_callback,
            },
            // cite: frameworks-base View.java#setOnClickListener, setOnLongClickListener, setOnKeyListener, setOnTouchListener, setOnDragListener, playSoundEffect, setAccessibilityDelegate
            MethodSpec {
                name: "setOnClickListener",
                proto: "(Landroid/view/View$OnClickListener;)V",
                handler: set_on_click_listener,
            },
            MethodSpec {
                name: "setOnLongClickListener",
                proto: "(Landroid/view/View$OnLongClickListener;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setOnKeyListener",
                proto: "(Landroid/view/View$OnKeyListener;)V",
                handler: set_on_key_listener,
            },
            MethodSpec {
                name: "setOnTouchListener",
                proto: "(Landroid/view/View$OnTouchListener;)V",
                handler: set_on_touch_listener,
            },
            MethodSpec {
                name: "setOnDragListener",
                proto: "(Landroid/view/View$OnDragListener;)V",
                handler: set_on_drag_listener,
            },
            MethodSpec {
                name: "playSoundEffect",
                proto: "(I)V",
                handler: play_sound_effect,
            },
            MethodSpec {
                name: "setAccessibilityDelegate",
                proto: "(Landroid/view/View$AccessibilityDelegate;)V",
                handler: noop_void,
            },
            // cite: frameworks-base View.java#postOnAnimation, post, postDelayed, removeCallbacks
            MethodSpec {
                name: "postOnAnimation",
                proto: "(Ljava/lang/Runnable;)V",
                handler: post_on_animation,
            },
            MethodSpec {
                name: "post",
                proto: "(Ljava/lang/Runnable;)Z",
                handler: post,
            },
            MethodSpec {
                name: "postDelayed",
                proto: "(Ljava/lang/Runnable;J)Z",
                handler: post_delayed,
            },
            MethodSpec {
                name: "removeCallbacks",
                proto: "(Ljava/lang/Runnable;)Z",
                handler: remove_callbacks,
            },
            // cite: frameworks-base View.java#setVisibility, getVisibility, isShown, setSystemUiVisibility, getSystemUiVisibility
            MethodSpec {
                name: "setVisibility",
                proto: "(I)V",
                handler: set_visibility,
            },
            MethodSpec {
                name: "getVisibility",
                proto: "()I",
                handler: get_visibility,
            },
            MethodSpec {
                name: "isShown",
                proto: "()Z",
                handler: is_shown,
            },
            MethodSpec {
                name: "setSystemUiVisibility",
                proto: "(I)V",
                handler: set_system_ui_visibility,
            },
            MethodSpec {
                name: "getSystemUiVisibility",
                proto: "()I",
                handler: get_system_ui_visibility,
            },
            // cite: frameworks-base View.java#setLayoutParams, getLayoutParams
            MethodSpec {
                name: "setLayoutParams",
                proto: "(Landroid/view/ViewGroup$LayoutParams;)V",
                handler: set_layout_params,
            },
            MethodSpec {
                name: "getLayoutParams",
                proto: "()Landroid/view/ViewGroup$LayoutParams;",
                handler: get_layout_params,
            },
            // cite: frameworks-base View.java#setFocusable, getFocusable, setFocusableInTouchMode, isFocusable, isFocusableInTouchMode, setDefaultFocusHighlightEnabled, getDefaultFocusHighlightEnabled, isFocused, hasFocus
            MethodSpec {
                name: "setFocusable",
                proto: "(Z)V",
                handler: set_focusable_bool,
            },
            MethodSpec {
                name: "setFocusable",
                proto: "(I)V",
                handler: set_focusable_mode,
            },
            MethodSpec {
                name: "getFocusable",
                proto: "()I",
                handler: get_focusable,
            },
            MethodSpec {
                name: "setFocusableInTouchMode",
                proto: "(Z)V",
                handler: set_focusable_in_touch_mode,
            },
            MethodSpec {
                name: "isFocusable",
                proto: "()Z",
                handler: is_focus_flag,
            },
            MethodSpec {
                name: "isFocusableInTouchMode",
                proto: "()Z",
                handler: is_focus_flag,
            },
            MethodSpec {
                name: "setDefaultFocusHighlightEnabled",
                proto: "(Z)V",
                handler: set_default_focus_highlight_enabled,
            },
            MethodSpec {
                name: "getDefaultFocusHighlightEnabled",
                proto: "()Z",
                handler: get_default_focus_highlight_enabled,
            },
            MethodSpec {
                name: "isFocused",
                proto: "()Z",
                handler: is_focused,
            },
            MethodSpec {
                name: "hasFocus",
                proto: "()Z",
                handler: is_focused,
            },
            // cite: frameworks-base View.java#setForceDarkAllowed, isForceDarkAllowed, setOverScrollMode, getOverScrollMode, setLayoutDirection, setKeepScreenOn, getKeepScreenOn
            MethodSpec {
                name: "setForceDarkAllowed",
                proto: "(Z)V",
                handler: set_force_dark_allowed,
            },
            MethodSpec {
                name: "isForceDarkAllowed",
                proto: "()Z",
                handler: is_force_dark_allowed,
            },
            MethodSpec {
                name: "setOverScrollMode",
                proto: "(I)V",
                handler: set_over_scroll_mode,
            },
            MethodSpec {
                name: "getOverScrollMode",
                proto: "()I",
                handler: get_over_scroll_mode,
            },
            MethodSpec {
                name: "setLayoutDirection",
                proto: "(I)V",
                handler: set_layout_direction,
            },
            MethodSpec {
                name: "setKeepScreenOn",
                proto: "(Z)V",
                handler: set_keep_screen_on,
            },
            MethodSpec {
                name: "getKeepScreenOn",
                proto: "()Z",
                handler: get_keep_screen_on,
            },
            MethodSpec {
                name: "setRequestedFrameRate",
                proto: "(F)V",
                handler: set_requested_frame_rate,
            },
            // cite: frameworks-base View.java#setAlpha, getAlpha, setElevation, getElevation
            MethodSpec {
                name: "setAlpha",
                proto: "(F)V",
                handler: set_alpha,
            },
            MethodSpec {
                name: "getAlpha",
                proto: "()F",
                handler: get_alpha,
            },
            MethodSpec {
                name: "setElevation",
                proto: "(F)V",
                handler: set_elevation,
            },
            MethodSpec {
                name: "getElevation",
                proto: "()F",
                handler: get_elevation,
            },
            // cite: frameworks-base View.java#setImportantForAccessibility, getImportantForAccessibility, setImportantForAutofill, getImportantForAutofill, setImportantForContentCapture, getImportantForContentCapture, getContentCaptureSession
            MethodSpec {
                name: "setImportantForAccessibility",
                proto: "(I)V",
                handler: set_important_for_accessibility,
            },
            MethodSpec {
                name: "getImportantForAccessibility",
                proto: "()I",
                handler: get_important_for_accessibility,
            },
            MethodSpec {
                name: "setImportantForAutofill",
                proto: "(I)V",
                handler: set_important_for_autofill,
            },
            MethodSpec {
                name: "getImportantForAutofill",
                proto: "()I",
                handler: get_important_for_autofill,
            },
            MethodSpec {
                name: "setImportantForContentCapture",
                proto: "(I)V",
                handler: set_important_for_content_capture,
            },
            MethodSpec {
                name: "getImportantForContentCapture",
                proto: "()I",
                handler: get_important_for_content_capture,
            },
            MethodSpec {
                name: "getContentCaptureSession",
                proto: "()Landroid/view/contentcapture/ContentCaptureSession;",
                handler: return_null,
            },
            // cite: frameworks-base View.java#setWillNotDraw, setEnabled, setClickable, isClickable, setLongClickable, isLongClickable, setScrollContainer, isScrollContainer, setSaveFromParentEnabled, isSaveFromParentEnabled, setSystemGestureExclusionRects
            MethodSpec {
                name: "setWillNotDraw",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setEnabled",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setClickable",
                proto: "(Z)V",
                handler: set_clickable,
            },
            MethodSpec {
                name: "isClickable",
                proto: "()Z",
                handler: is_clickable,
            },
            MethodSpec {
                name: "setLongClickable",
                proto: "(Z)V",
                handler: set_long_clickable,
            },
            MethodSpec {
                name: "isLongClickable",
                proto: "()Z",
                handler: is_long_clickable,
            },
            MethodSpec {
                name: "setScrollContainer",
                proto: "(Z)V",
                handler: set_scroll_container,
            },
            MethodSpec {
                name: "isScrollContainer",
                proto: "()Z",
                handler: is_scroll_container,
            },
            MethodSpec {
                name: "setSaveFromParentEnabled",
                proto: "(Z)V",
                handler: set_save_from_parent_enabled,
            },
            MethodSpec {
                name: "isSaveFromParentEnabled",
                proto: "()Z",
                handler: is_save_from_parent_enabled,
            },
            MethodSpec {
                name: "setSystemGestureExclusionRects",
                proto: "(Ljava/util/List;)V",
                handler: set_system_gesture_exclusion_rects,
            },
            // cite: frameworks-base View.java#requestLayout, requestApplyInsets, forceLayout, isLayoutRequested, awakenScrollBars
            MethodSpec {
                name: "requestLayout",
                proto: "()V",
                handler: request_layout,
            },
            MethodSpec {
                name: "requestApplyInsets",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "forceLayout",
                proto: "()V",
                handler: request_layout,
            },
            MethodSpec {
                name: "isLayoutRequested",
                proto: "()Z",
                handler: is_layout_requested,
            },
            MethodSpec {
                name: "awakenScrollBars",
                proto: "()Z",
                handler: return_zero,
            },
            // cite: frameworks-base View.java#requestFocus, clearFocus, requestRectangleOnScreen, findFocus, performHapticFeedback, saveAttributeDataForStyleable
            MethodSpec {
                name: "requestFocus",
                proto: "()Z",
                handler: request_focus,
            },
            MethodSpec {
                name: "requestFocus",
                proto: "(I)Z",
                handler: request_focus,
            },
            MethodSpec {
                name: "requestFocus",
                proto: "(ILandroid/graphics/Rect;)Z",
                handler: request_focus,
            },
            MethodSpec {
                name: "clearFocus",
                proto: "()V",
                handler: clear_focus,
            },
            MethodSpec {
                name: "requestRectangleOnScreen",
                proto: "(Landroid/graphics/Rect;Z)Z",
                handler: request_rectangle_on_screen_immediate,
            },
            MethodSpec {
                name: "requestRectangleOnScreen",
                proto: "(Landroid/graphics/Rect;)Z",
                handler: request_rectangle_on_screen,
            },
            MethodSpec {
                name: "findFocus",
                proto: "()Landroid/view/View;",
                handler: return_null,
            },
            MethodSpec {
                name: "performHapticFeedback",
                proto: "(I)Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "saveAttributeDataForStyleable",
                proto: "(Landroid/content/Context;[ILandroid/util/AttributeSet;Landroid/content/res/TypedArray;II)V",
                handler: save_attribute_data_for_styleable,
            },
            // cite: frameworks-base View.java#setId, getId, getUniqueDrawingId, getDrawingTime, findViewById, onTouchEvent
            MethodSpec {
                name: "setId",
                proto: "(I)V",
                handler: set_id,
            },
            MethodSpec {
                name: "getId",
                proto: "()I",
                handler: get_id,
            },
            MethodSpec {
                name: "getUniqueDrawingId",
                proto: "()J",
                handler: get_unique_drawing_id,
            },
            MethodSpec {
                name: "getDrawingTime",
                proto: "()J",
                handler: get_drawing_time,
            },
            MethodSpec {
                name: "findViewById",
                proto: "(I)Landroid/view/View;",
                handler: find_view_by_id,
            },
            MethodSpec {
                name: "onTouchEvent",
                proto: "(Landroid/view/MotionEvent;)Z",
                handler: on_touch_event,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/View$MeasureSpec;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base View.java#makeMeasureSpec
            MethodSpec {
                name: "makeMeasureSpec",
                proto: "(II)I",
                handler: measure_spec_make,
            },
            // cite: frameworks-base View.java#getMode, getSize
            MethodSpec {
                name: "getMode",
                proto: "(I)I",
                handler: measure_spec_part,
            },
            MethodSpec {
                name: "getSize",
                proto: "(I)I",
                handler: measure_spec_part,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/View$AccessibilityDelegate;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base View.java#AccessibilityDelegate
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/View$OnClickListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/View$OnLongClickListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/View$OnKeyListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/View$OnTouchListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/View$OnDragListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/View$OnAttachStateChangeListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/View$OnApplyWindowInsetsListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn view_field(type_descriptor: &str, name: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/view/View;".to_owned(),
        type_descriptor: type_descriptor.to_owned(),
        name: name.to_owned(),
    }
}

fn render_node_field(type_descriptor: &str, name: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroid/graphics/RenderNode;".to_owned(),
        type_descriptor: type_descriptor.to_owned(),
        name: name.to_owned(),
    }
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn perform_click(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let handled = call.vm().perform_view_click(invocation, call.depth())?;
    Ok(Some(DexExecutionResult::Int(handled)))
}

fn measure(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .measure_view_with_dispatch(invocation, call.depth() + 1)?
        .map(|()| DexExecutionResult::Void))
}

fn transform_matrix(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_transform_matrix(invocation, call.method().name.as_str())
        .map(|()| DexExecutionResult::Void))
}

fn set_tag_keyed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_tag(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_tag_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_default_view_tag(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_tag_keyed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_tag(invocation)
        .map(DexExecutionResult::Value))
}

fn get_tag_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_default_view_tag(invocation)
        .map(DexExecutionResult::Value))
}

fn get_parent(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let value = call
        .invocation()
        .and_then(|inv| call.vm().read_view_parent(inv))
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(value)))
}

fn get_display(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/view/Display;.bootstrap"),
    ))))
}

fn is_in_edit_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(0)))
}

fn get_root_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_root(invocation)
        .map(DexExecutionResult::Value))
}

fn get_root_window_insets(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_root_window_insets(invocation)
        .map(DexExecutionResult::Value))
}

fn get_window_insets_controller(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let key = call.value_identity_key(&args[0]);
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/view/WindowInsetsController;:view:{key}")),
    ))))
}

fn find_on_back_invoked_dispatcher(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/window/OnBackInvokedDispatcher;.bootstrap"),
    ))))
}

fn get_handler(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_handler(invocation)
        .map(DexExecutionResult::Value))
}

fn get_view_tree_observer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let key = call.value_identity_key(&args[0]);
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/view/ViewTreeObserver;:{key}")),
    ))))
}

fn add_on_attach_state_change_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .add_view_attach_state_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn remove_on_attach_state_change_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .remove_view_attach_state_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn is_attached_to_window(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let value = call
        .invocation()
        .and_then(|inv| call.vm().view_is_attached_to_window(inv))
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(value)))
}

fn is_hardware_accelerated(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let value = call
        .invocation()
        .and_then(|inv| call.vm().view_is_hardware_accelerated(inv))
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(value)))
}

fn has_window_focus(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let value = call
        .invocation()
        .and_then(|inv| call.vm().view_has_window_focus(inv))
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(value)))
}

fn layout(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_layout(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_bound(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_bound(invocation, call.method().name.as_str())
        .map(|()| DexExecutionResult::Void))
}

fn set_measured_dimension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_set_measured_dimension(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn on_measure(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_measure(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn on_layout(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_on_layout(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn invalidate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_invalidated(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_measured_dimension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_measured_dimension(invocation, call.method().name.as_str())
        .map(DexExecutionResult::Int))
}

fn unschedule_drawable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_unschedule_drawable(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_resources(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/res/Resources;.bootstrap"),
    ))))
}

fn set_foreground(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !matches!(args[1], DexValue::Null | DexValue::Int(0))
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn set_background(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_background(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_background_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_background_color(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_background_resource(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some(receiver) = args.first() else {
        return Ok(None);
    };
    let Some(DexValue::Int(resource_id)) = args.get(1) else {
        return Ok(None);
    };
    let background = if *resource_id == 0 {
        DexValue::Null
    } else {
        call.vm()
            .drawable_resource_value(u32::from_ne_bytes(resource_id.to_ne_bytes()))
    };
    call.write_field(
        receiver,
        &view_field("Landroid/graphics/drawable/Drawable;", "background"),
        background,
    );
    Ok(Some(DexExecutionResult::Void))
}

fn get_background(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_background(invocation)
        .map(DexExecutionResult::Value))
}

fn set_minimum_width(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field_and_request_layout(invocation, &view_field("I", "minWidth"))
        .map(|()| DexExecutionResult::Void))
}

fn set_minimum_height(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field_and_request_layout(invocation, &view_field("I", "minHeight"))
        .map(|()| DexExecutionResult::Void))
}

fn set_background_tint_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_background_tint_list(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_background_tint_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_background_tint_list(invocation)
        .map(DexExecutionResult::Value))
}

fn set_background_tint_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_background_tint_mode(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_background_tint_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_background_tint_mode(invocation)
        .map(DexExecutionResult::Value))
}

fn set_outline_provider(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_outline_provider(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_outline_provider(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_outline_provider(invocation)
        .map(DexExecutionResult::Value))
}

fn set_content_description(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_content_description(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_content_description(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_content_description(invocation)
        .map(DexExecutionResult::Value))
}

fn set_tooltip_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_tooltip_text(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_tooltip_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_tooltip_text(invocation)
        .map(DexExecutionResult::Value))
}

fn get_context(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().active_context_value(),
    )))
}

fn get_window_token(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let key = call.value_identity_key(&args[0]);
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/os/IBinder;:window-token:{key}")),
    ))))
}

fn get_autofill_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_autofill_id(invocation)
        .map(DexExecutionResult::Value))
}

fn is_laid_out(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let value = call
        .invocation()
        .and_then(|inv| call.vm().read_view_is_laid_out(inv))
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(value)))
}

fn get_dimension(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let value = call
        .invocation()
        .and_then(|inv| {
            call.vm()
                .read_view_dimension(inv, call.method().name.as_str())
        })
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(value)))
}

fn get_location_on_screen(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_location_into_array(invocation, true)
        .map(|()| DexExecutionResult::Void))
}

fn get_location_in_window(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_location_into_array(invocation, false)
        .map(|()| DexExecutionResult::Void))
}

fn get_window_visible_display_frame(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_window_visible_display_frame(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_padding(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_padding(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_padding(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let padding_name = match call.method().name.as_str() {
        "getPaddingLeft" => "paddingLeft",
        "getPaddingTop" => "paddingTop",
        "getPaddingRight" => "paddingRight",
        "getPaddingBottom" => "paddingBottom",
        _ => return Ok(None),
    };
    let value = call
        .arg(0)
        .and_then(|receiver| call.read_field(receiver, &view_field("I", padding_name)))
        .and_then(|value| match value {
            DexValue::Int(value) => Some(value),
            _ => None,
        })
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(value)))
}

fn set_window_insets_animation_callback(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_window_insets_animation_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_view_translation_callback(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_translation_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_on_click_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_click_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_on_key_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_key_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_on_touch_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_touch_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_on_drag_listener(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_drag_listener(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn play_sound_effect(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !matches!(args[1], DexValue::Int(_))
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn post_on_animation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_view_runnable(invocation, Some(0))
        .map(|_| DexExecutionResult::Void))
}

fn post(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_view_runnable(invocation, Some(0))
        .map(DexExecutionResult::Int))
}

fn post_delayed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_view_runnable(invocation, None)
        .map(DexExecutionResult::Int))
}

fn remove_callbacks(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .remove_view_callbacks(invocation)
        .map(DexExecutionResult::Int))
}

fn set_visibility(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_visibility(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_visibility(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_visibility(invocation)
        .map(DexExecutionResult::Int))
}

fn is_shown(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_is_shown(invocation)
        .map(DexExecutionResult::Int))
}

fn set_system_ui_visibility(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_system_ui_visibility(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_system_ui_visibility(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_system_ui_visibility(invocation)
        .map(DexExecutionResult::Int))
}

fn set_layout_params(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_layout_params(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_layout_params(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_layout_params(invocation)
        .map(DexExecutionResult::Value))
}

fn set_focusable_bool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_focusable_bool(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_focusable_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_focusable_mode(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_focusable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_int_field(invocation, &view_field("I", "focusableMode"), 0)
        .map(DexExecutionResult::Int))
}

fn set_focusable_in_touch_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_bool_field(invocation, &view_field("Z", "focusableInTouchMode"))
        .map(|()| DexExecutionResult::Void))
}

fn is_focus_flag(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let field_name = match call.method().name.as_str() {
        "isFocusable" => "focusable",
        "isFocusableInTouchMode" => "focusableInTouchMode",
        _ => return Ok(None),
    };
    Ok(call
        .vm()
        .read_view_bool_field(invocation, &view_field("Z", field_name), 0)
        .map(DexExecutionResult::Int))
}

fn set_default_focus_highlight_enabled(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_bool_field(invocation, &view_field("Z", "defaultFocusHighlightEnabled"))
        .map(|()| DexExecutionResult::Void))
}

fn get_default_focus_highlight_enabled(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_bool_field(
            invocation,
            &view_field("Z", "defaultFocusHighlightEnabled"),
            1,
        )
        .map(DexExecutionResult::Int))
}

fn is_focused(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_bool_field(invocation, &view_field("Z", "focused"), 0)
        .map(DexExecutionResult::Int))
}

fn set_force_dark_allowed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_bool_field(invocation, &view_field("Z", "forceDarkAllowed"))
        .map(|()| DexExecutionResult::Void))
}

fn is_force_dark_allowed(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_bool_field(invocation, &view_field("Z", "forceDarkAllowed"), 1)
        .map(DexExecutionResult::Int))
}

fn set_over_scroll_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field(invocation, &view_field("I", "overScrollMode"))
        .map(|()| DexExecutionResult::Void))
}

fn get_over_scroll_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_int_field(invocation, &view_field("I", "overScrollMode"), 1)
        .map(DexExecutionResult::Int))
}

fn set_layout_direction(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_layout_direction(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_keep_screen_on(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_bool_field(invocation, &view_field("Z", "keepScreenOn"))
        .map(|()| DexExecutionResult::Void))
}

fn get_keep_screen_on(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_bool_field(invocation, &view_field("Z", "keepScreenOn"), 0)
        .map(DexExecutionResult::Int))
}

fn set_requested_frame_rate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_requested_frame_rate(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_alpha(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_render_node_float_property(
            invocation,
            &view_field("F", "alpha"),
            &render_node_field("F", "alpha"),
            1.0,
        )
        .map(|()| DexExecutionResult::Void))
}

fn get_alpha(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_float_field(invocation, &view_field("F", "alpha"), 1.0)
        .map(|v| DexExecutionResult::Value(DexValue::Float(v))))
}

fn set_elevation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_render_node_float_property(
            invocation,
            &view_field("F", "elevation"),
            &render_node_field("F", "elevation"),
            0.0,
        )
        .map(|()| DexExecutionResult::Void))
}

fn get_elevation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_float_field(invocation, &view_field("F", "elevation"), 0.0)
        .map(|v| DexExecutionResult::Value(DexValue::Float(v))))
}

fn set_important_for_accessibility(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field(invocation, &view_field("I", "importantForAccessibility"))
        .map(|()| DexExecutionResult::Void))
}

fn get_important_for_accessibility(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_int_field(invocation, &view_field("I", "importantForAccessibility"), 0)
        .map(DexExecutionResult::Int))
}

fn set_important_for_autofill(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field(invocation, &view_field("I", "importantForAutofill"))
        .map(|()| DexExecutionResult::Void))
}

fn get_important_for_autofill(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_int_field(invocation, &view_field("I", "importantForAutofill"), 0)
        .map(DexExecutionResult::Int))
}

fn set_important_for_content_capture(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_int_field(invocation, &view_field("I", "importantForContentCapture"))
        .map(|()| DexExecutionResult::Void))
}

fn get_important_for_content_capture(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_int_field(
            invocation,
            &view_field("I", "importantForContentCapture"),
            0,
        )
        .map(DexExecutionResult::Int))
}

fn set_clickable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_bool_field(invocation, &view_field("Z", "clickable"))
        .map(|()| DexExecutionResult::Void))
}

fn is_clickable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_bool_field(invocation, &view_field("Z", "clickable"), 0)
        .map(DexExecutionResult::Int))
}

fn set_long_clickable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_bool_field(invocation, &view_field("Z", "longClickable"))
        .map(|()| DexExecutionResult::Void))
}

fn is_long_clickable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_bool_field(invocation, &view_field("Z", "longClickable"), 0)
        .map(DexExecutionResult::Int))
}

fn set_scroll_container(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_bool_field(invocation, &view_field("Z", "scrollContainer"))
        .map(|()| DexExecutionResult::Void))
}

fn is_scroll_container(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_bool_field(invocation, &view_field("Z", "scrollContainer"), 0)
        .map(DexExecutionResult::Int))
}

fn set_save_from_parent_enabled(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_bool_field(invocation, &view_field("Z", "saveFromParentEnabled"))
        .map(|()| DexExecutionResult::Void))
}

fn is_save_from_parent_enabled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_bool_field(invocation, &view_field("Z", "saveFromParentEnabled"), 1)
        .map(DexExecutionResult::Int))
}

fn set_system_gesture_exclusion_rects(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_system_gesture_exclusion_rects(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn request_layout(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call.vm().write_view_layout_requested(invocation).is_none() {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn is_layout_requested(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_bool_field(invocation, &view_field("Z", "layoutRequested"), 0)
        .map(DexExecutionResult::Int))
}

fn request_focus(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .request_view_focus(invocation)
        .map(DexExecutionResult::Int))
}

fn clear_focus(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .clear_view_focus(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn request_rectangle_on_screen_immediate(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(0)))
}

fn request_rectangle_on_screen(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(0)))
}

fn save_attribute_data_for_styleable(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 7
        || !call.value_is_object_like(&args[0])
        || !matches!(args[5], DexValue::Int(_))
        || !matches!(args[6], DexValue::Int(_))
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn set_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_id(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_id(invocation)
        .map(DexExecutionResult::Int))
}

fn get_unique_drawing_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_unique_drawing_id(invocation)
        .map(|v| DexExecutionResult::Value(DexValue::Long(v))))
}

fn get_drawing_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_view_drawing_time(invocation)
        .map(|v| DexExecutionResult::Value(DexValue::Long(v))))
}

fn find_view_by_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_find_view_by_id(invocation)
        .map(DexExecutionResult::Value))
}

fn on_touch_event(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .view_on_touch_event(invocation)
        .map(DexExecutionResult::Int))
}

fn measure_spec_make(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let (DexValue::Int(size), DexValue::Int(mode)) = (&args[0], &args[1]) else {
        return Ok(None);
    };
    const MODE_MASK: i32 = 0x3 << 30;
    Ok(Some(DexExecutionResult::Int(
        (size & !MODE_MASK) | (mode & MODE_MASK),
    )))
}

fn measure_spec_part(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    let DexValue::Int(spec) = args[0] else {
        return Ok(None);
    };
    const MODE_MASK: i32 = 0x3 << 30;
    let value = match call.method().name.as_str() {
        "getMode" => spec & MODE_MASK,
        "getSize" => spec & !MODE_MASK,
        _ => return Ok(None),
    };
    Ok(Some(DexExecutionResult::Int(value)))
}
