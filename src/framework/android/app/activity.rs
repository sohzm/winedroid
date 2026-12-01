use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

use super::action_bar::get_action_bar_shared;

// cite: frameworks-base Activity.java#Activity
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/app/Activity;",
    superclass: Some("Landroid/view/ContextThemeWrapper;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base Activity.java#Activity
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base Activity.java#onCreate, onStart, onResume
        MethodSpec {
            name: "onCreate",
            proto: "(Landroid/os/Bundle;)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "onStart",
            proto: "()V",
            handler: noop_void,
        },
        MethodSpec {
            name: "onResume",
            proto: "()V",
            handler: noop_void,
        },
        // cite: frameworks-base Activity.java#onCreateOptionsMenu
        MethodSpec {
            name: "onCreateOptionsMenu",
            proto: "(Landroid/view/Menu;)Z",
            handler: return_one,
        },
        // cite: frameworks-base Activity.java#invalidateOptionsMenu
        MethodSpec {
            name: "invalidateOptionsMenu",
            proto: "()V",
            handler: invalidate_options_menu,
        },
        // cite: frameworks-base Activity.java#getMenuInflater
        MethodSpec {
            name: "getMenuInflater",
            proto: "()Landroid/view/MenuInflater;",
            handler: get_menu_inflater,
        },
        // cite: frameworks-base Activity.java#getActionBar
        MethodSpec {
            name: "getActionBar",
            proto: "()Landroid/app/ActionBar;",
            handler: get_action_bar_shared,
        },
        MethodSpec {
            name: "getSupportActionBar",
            proto: "()Landroidx/appcompat/app/ActionBar;",
            handler: get_action_bar_shared,
        },
        // cite: frameworks-base Activity.java#setTheme
        MethodSpec {
            name: "setTheme",
            proto: "(I)V",
            handler: set_theme,
        },
        // cite: frameworks-base Activity.java#setRequestedOrientation, getRequestedOrientation
        MethodSpec {
            name: "setRequestedOrientation",
            proto: "(I)V",
            handler: set_requested_orientation,
        },
        MethodSpec {
            name: "getRequestedOrientation",
            proto: "()I",
            handler: get_requested_orientation,
        },
        // cite: frameworks-base Activity.java#setShowWhenLocked, setTurnScreenOn
        MethodSpec {
            name: "setShowWhenLocked",
            proto: "(Z)V",
            handler: set_window_bool,
        },
        MethodSpec {
            name: "setTurnScreenOn",
            proto: "(Z)V",
            handler: set_window_bool,
        },
        // cite: frameworks-base Activity.java#registerActivityLifecycleCallbacks
        MethodSpec {
            name: "registerActivityLifecycleCallbacks",
            proto: "(Landroid/app/Application$ActivityLifecycleCallbacks;)V",
            handler: register_lifecycle_callbacks,
        },
        // cite: frameworks-base Activity.java#getFragmentManager
        MethodSpec {
            name: "getFragmentManager",
            proto: "()Landroid/app/FragmentManager;",
            handler: get_fragment_manager,
        },
        // cite: frameworks-base Activity.java#getWindow
        MethodSpec {
            name: "getWindow",
            proto: "()Landroid/view/Window;",
            handler: get_window,
        },
        // cite: frameworks-base Activity.java#runOnUiThread
        MethodSpec {
            name: "runOnUiThread",
            proto: "(Ljava/lang/Runnable;)V",
            handler: run_on_ui_thread,
        },
        // cite: frameworks-base Activity.java#setContentView
        MethodSpec {
            name: "setContentView",
            proto: "(Landroid/view/View;)V",
            handler: set_content_view,
        },
        MethodSpec {
            name: "setContentView",
            proto: "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
            handler: set_content_view,
        },
        MethodSpec {
            name: "setContentView",
            proto: "(I)V",
            handler: set_content_view_res_id,
        },
        // cite: frameworks-base Activity.java#findViewById
        MethodSpec {
            name: "findViewById",
            proto: "(I)Landroid/view/View;",
            handler: find_view_by_id,
        },
        // cite: frameworks-base Activity.java#getLayoutInflater
        MethodSpec {
            name: "getLayoutInflater",
            proto: "()Landroid/view/LayoutInflater;",
            handler: get_layout_inflater,
        },
        // cite: frameworks-base Activity.java#getIntent
        MethodSpec {
            name: "getIntent",
            proto: "()Landroid/content/Intent;",
            handler: get_intent,
        },
        // cite: frameworks-base Activity.java#getApplication
        MethodSpec {
            name: "getApplication",
            proto: "()Landroid/app/Application;",
            handler: get_application,
        },
        // cite: frameworks-base Activity.java#getComponentName
        MethodSpec {
            name: "getComponentName",
            proto: "()Landroid/content/ComponentName;",
            handler: get_component_name,
        },
        // cite: frameworks-base Activity.java#getOnBackInvokedDispatcher
        MethodSpec {
            name: "getOnBackInvokedDispatcher",
            proto: "()Landroid/window/OnBackInvokedDispatcher;",
            handler: get_on_back_invoked_dispatcher,
        },
        // cite: frameworks-base Activity.java#getResources
        MethodSpec {
            name: "getResources",
            proto: "()Landroid/content/res/Resources;",
            handler: get_resources,
        },
        // cite: frameworks-base Activity.java#getTitle
        MethodSpec {
            name: "getTitle",
            proto: "()Ljava/lang/CharSequence;",
            handler: get_title,
        },
        // cite: frameworks-base Activity.java#getLastNonConfigurationInstance
        MethodSpec {
            name: "getLastNonConfigurationInstance",
            proto: "()Ljava/lang/Object;",
            handler: return_null,
        },
        // cite: frameworks-base Activity.java#isFinishing
        MethodSpec {
            name: "isFinishing",
            proto: "()Z",
            handler: return_zero,
        },
    ],
}];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn invalidate_options_menu(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .post_invalidate_options_menu(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_menu_inflater(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.alloc_object("Landroid/view/MenuInflater;"),
    )))
}

fn set_theme(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_set_theme(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_requested_orientation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_write_requested_orientation(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_requested_orientation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_read_requested_orientation(invocation)
        .map(DexExecutionResult::Int))
}

fn set_window_bool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_write_window_bool(invocation, call.method().name.as_str())
        .map(|()| DexExecutionResult::Void))
}

fn register_lifecycle_callbacks(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .register_activity_lifecycle_callback(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_fragment_manager(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/app/FragmentManager;"),
    ))))
}

fn get_window(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_window(invocation)
        .map(DexExecutionResult::Value))
}

fn run_on_ui_thread(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm()
        .activity_run_on_ui_thread(invocation, call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}

fn set_content_view(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .activity_set_content_view(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_content_view_res_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm().record_content_view_argument(invocation, 1);
    Ok(Some(DexExecutionResult::Void))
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

fn get_layout_inflater(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/view/LayoutInflater;.bootstrap"),
    ))))
}

fn get_intent(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/Intent;.bootstrap"),
    ))))
}

fn get_application(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().application_value(),
    )))
}

fn get_component_name(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/ComponentName;.bootstrap"),
    ))))
}

fn get_on_back_invoked_dispatcher(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/window/OnBackInvokedDispatcher;.bootstrap"),
    ))))
}

fn get_resources(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/res/Resources;.bootstrap"),
    ))))
}

fn get_title(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let class_descriptor = call
        .arg(0)
        .and_then(|value| call.value_class_descriptor(value));
    let title = match class_descriptor {
        Some(class_descriptor) => match call.vm().resolve_activity_title(class_descriptor) {
            Ok(title) => title.unwrap_or_default(),
            Err(error) => {
                return Ok(Some(DexExecutionResult::Throw(
                    call.vm().resource_not_found_exception(error),
                )));
            }
        },
        None => String::new(),
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        title,
    )))))
}
