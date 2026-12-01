use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};
use crate::guest_filesystem::PrivateStorageKind;

// cite: frameworks-base Context.java#Context
// cite: frameworks-base ContextWrapper.java#ContextWrapper
// cite: frameworks-base ClipboardManager.java#ClipboardManager
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/ClipboardManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/ClipboardManager;",
        superclass: Some("Landroid/text/ClipboardManager;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/Context;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Context.java#setTheme
            MethodSpec {
                name: "setTheme",
                proto: "(I)V",
                handler: set_theme,
            },
            // cite: frameworks-base Context.java#getTheme
            MethodSpec {
                name: "getTheme",
                proto: "()Landroid/content/res/Resources$Theme;",
                handler: get_theme,
            },
            // cite: frameworks-base Context.java#getApplicationContext
            MethodSpec {
                name: "getApplicationContext",
                proto: "()Landroid/content/Context;",
                handler: get_application_context,
            },
            // cite: frameworks-base Context.java#getCacheDir
            MethodSpec {
                name: "getCacheDir",
                proto: "()Ljava/io/File;",
                handler: get_cache_dir,
            },
            // cite: frameworks-base Context.java#getFilesDir
            MethodSpec {
                name: "getFilesDir",
                proto: "()Ljava/io/File;",
                handler: get_files_dir,
            },
            // cite: frameworks-base Context.java#getExternalFilesDirs
            MethodSpec {
                name: "getExternalFilesDirs",
                proto: "(Ljava/lang/String;)[Ljava/io/File;",
                handler: get_external_files_dirs,
            },
            // cite: frameworks-base Context.java#getDataDir
            MethodSpec {
                name: "getDataDir",
                proto: "()Ljava/io/File;",
                handler: get_data_dir,
            },
            // cite: frameworks-base Context.java#getNoBackupFilesDir
            MethodSpec {
                name: "getNoBackupFilesDir",
                proto: "()Ljava/io/File;",
                handler: get_no_backup_files_dir,
            },
            // cite: frameworks-base Context.java#getCodeCacheDir
            MethodSpec {
                name: "getCodeCacheDir",
                proto: "()Ljava/io/File;",
                handler: get_code_cache_dir,
            },
            // cite: frameworks-base ContextImpl.java#getSharedPreferencesPath
            MethodSpec {
                name: "getSharedPreferencesPath",
                proto: "(Ljava/lang/String;)Ljava/io/File;",
                handler: get_shared_preferences_path,
            },
            // cite: frameworks-base Context.java#createDeviceProtectedStorageContext
            MethodSpec {
                name: "createDeviceProtectedStorageContext",
                proto: "()Landroid/content/Context;",
                handler: create_device_protected_storage_context,
            },
            // cite: frameworks-base Context.java#createCredentialProtectedStorageContext
            MethodSpec {
                name: "createCredentialProtectedStorageContext",
                proto: "()Landroid/content/Context;",
                handler: create_credential_protected_storage_context,
            },
            // cite: frameworks-base Context.java#isDeviceProtectedStorage
            MethodSpec {
                name: "isDeviceProtectedStorage",
                proto: "()Z",
                handler: is_device_protected_storage,
            },
            // cite: frameworks-base Context.java#isCredentialProtectedStorage
            MethodSpec {
                name: "isCredentialProtectedStorage",
                proto: "()Z",
                handler: is_credential_protected_storage,
            },
            // cite: frameworks-base Context.java#getDatabasePath
            MethodSpec {
                name: "getDatabasePath",
                proto: "(Ljava/lang/String;)Ljava/io/File;",
                handler: get_database_path,
            },
            // cite: frameworks-base Context.java#registerComponentCallbacks
            MethodSpec {
                name: "registerComponentCallbacks",
                proto: "(Landroid/content/ComponentCallbacks;)V",
                handler: register_component_callbacks,
            },
            // cite: frameworks-base Context.java#unregisterComponentCallbacks
            MethodSpec {
                name: "unregisterComponentCallbacks",
                proto: "(Landroid/content/ComponentCallbacks;)V",
                handler: unregister_component_callbacks,
            },
            // cite: frameworks-base Context.java#unregisterReceiver
            MethodSpec {
                name: "unregisterReceiver",
                proto: "(Landroid/content/BroadcastReceiver;)V",
                handler: noop_void,
            },
            // cite: frameworks-base Context.java#registerReceiver
            MethodSpec {
                name: "registerReceiver",
                proto: "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;",
                handler: return_null,
            },
            // cite: frameworks-base Context.java#getSharedPreferences
            MethodSpec {
                name: "getSharedPreferences",
                proto: "(Ljava/lang/String;I)Landroid/content/SharedPreferences;",
                handler: get_shared_preferences,
            },
            // cite: frameworks-base Context.java#getString
            MethodSpec {
                name: "getString",
                proto: "(I)Ljava/lang/String;",
                handler: get_string,
            },
            MethodSpec {
                name: "getString",
                proto: "(I[Ljava/lang/Object;)Ljava/lang/String;",
                handler: get_formatted_string,
            },
            // cite: frameworks-base Context.java#getText
            MethodSpec {
                name: "getText",
                proto: "(I)Ljava/lang/CharSequence;",
                handler: get_text,
            },
            // cite: frameworks-base Context.java#getDrawable
            MethodSpec {
                name: "getDrawable",
                proto: "(I)Landroid/graphics/drawable/Drawable;",
                handler: get_drawable,
            },
            // cite: frameworks-base Context.java#getColor
            MethodSpec {
                name: "getColor",
                proto: "(I)I",
                handler: get_color,
            },
            // cite: frameworks-base ContextImpl.java#getMainExecutor
            MethodSpec {
                name: "getMainExecutor",
                proto: "()Ljava/util/concurrent/Executor;",
                handler: get_main_executor,
            },
            // cite: frameworks-base Context.java#getResources
            MethodSpec {
                name: "getResources",
                proto: "()Landroid/content/res/Resources;",
                handler: get_resources,
            },
            // cite: frameworks-base Context.java#getDir
            MethodSpec {
                name: "getDir",
                proto: "(Ljava/lang/String;I)Ljava/io/File;",
                handler: get_dir,
            },
            // cite: frameworks-base Context.java#getAssets
            MethodSpec {
                name: "getAssets",
                proto: "()Landroid/content/res/AssetManager;",
                handler: get_assets,
            },
            // cite: frameworks-base Context.java#getContentResolver
            MethodSpec {
                name: "getContentResolver",
                proto: "()Landroid/content/ContentResolver;",
                handler: get_content_resolver,
            },
            // cite: frameworks-base Context.java#getApplicationInfo
            MethodSpec {
                name: "getApplicationInfo",
                proto: "()Landroid/content/pm/ApplicationInfo;",
                handler: get_application_info,
            },
            // cite: frameworks-base Context.java#getSystemService
            MethodSpec {
                name: "getSystemService",
                proto: "(Ljava/lang/String;)Ljava/lang/Object;",
                handler: get_system_service,
            },
            MethodSpec {
                name: "getSystemService",
                proto: "(Ljava/lang/Class;)Ljava/lang/Object;",
                handler: get_system_service_by_class,
            },
            // cite: frameworks-base Context.java#obtainStyledAttributes
            MethodSpec {
                name: "obtainStyledAttributes",
                proto: "([I)Landroid/content/res/TypedArray;",
                handler: obtain_styled_attributes,
            },
            MethodSpec {
                name: "obtainStyledAttributes",
                proto: "(I[I)Landroid/content/res/TypedArray;",
                handler: obtain_styled_attributes_for_style,
            },
            MethodSpec {
                name: "obtainStyledAttributes",
                proto: "(Landroid/util/AttributeSet;[I)Landroid/content/res/TypedArray;",
                handler: obtain_attribute_set_styled_attributes,
            },
            MethodSpec {
                name: "obtainStyledAttributes",
                proto: "(Landroid/util/AttributeSet;[III)Landroid/content/res/TypedArray;",
                handler: obtain_attribute_set_styled_attributes,
            },
            // cite: frameworks-base Context.java#getPackageName
            MethodSpec {
                name: "getPackageName",
                proto: "()Ljava/lang/String;",
                handler: get_package_name,
            },
            // cite: frameworks-base ContextImpl.java#checkPermission, checkSelfPermission
            MethodSpec {
                name: "checkPermission",
                proto: "(Ljava/lang/String;II)I",
                handler: check_permission,
            },
            // cite: frameworks-base Context.java#getPackageManager
            MethodSpec {
                name: "getPackageManager",
                proto: "()Landroid/content/pm/PackageManager;",
                handler: get_package_manager,
            },
            // cite: frameworks-base ContextImpl.java#getClassLoader
            MethodSpec {
                name: "getClassLoader",
                proto: "()Ljava/lang/ClassLoader;",
                handler: get_class_loader,
            },
            // cite: frameworks-base Context.java#getMainLooper
            MethodSpec {
                name: "getMainLooper",
                proto: "()Landroid/os/Looper;",
                handler: get_main_looper,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/ContextWrapper;",
        superclass: Some("Landroid/content/Context;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ContextWrapper.java#ContextWrapper
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: init_context_wrapper,
            },
            // cite: frameworks-base ContextWrapper.java#getBaseContext
            MethodSpec {
                name: "getBaseContext",
                proto: "()Landroid/content/Context;",
                handler: get_base_context,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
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

fn get_theme(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .vm()
        .context_get_theme(call.invocation())
        .map(DexExecutionResult::Value))
}

fn get_application_context(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().application_value(),
    )))
}

fn get_dir(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .context_get_dir(invocation)
        .map(DexExecutionResult::Value))
}

fn get_assets(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from("Landroid/content/res/AssetManager;:apk"),
    ))))
}

fn get_cache_dir(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_private_directory_file(invocation, "cache")
        .map(DexExecutionResult::Value))
}

fn get_files_dir(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_private_directory_file(invocation, "files")
        .map(DexExecutionResult::Value))
}

fn get_no_backup_files_dir(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_private_directory_file(invocation, "no_backup")
        .map(DexExecutionResult::Value))
}

fn get_code_cache_dir(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_private_directory_file(invocation, "code_cache")
        .map(DexExecutionResult::Value))
}

fn get_external_files_dirs(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_external_files_dirs(invocation)
        .map(DexExecutionResult::Value))
}

fn get_data_dir(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_data_dir_file(invocation)
        .map(DexExecutionResult::Value))
}

fn get_shared_preferences_path(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().context_shared_preferences_path_file(invocation))
}

fn context_receiver<'a>(call: &FrameworkCall<'a>) -> Option<&'a DexValue> {
    let args = call.args()?;
    if args.len() != 1 && args.len() != 2 {
        return None;
    }
    let context = args.first()?;
    call.value_is_object_like(context).then_some(context)
}

fn create_device_protected_storage_context(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(context) = context_receiver(call) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .create_private_storage_context(context, PrivateStorageKind::DeviceProtected)
        .map(DexExecutionResult::Value))
}

fn create_credential_protected_storage_context(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(context) = context_receiver(call) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .create_private_storage_context(context, PrivateStorageKind::CredentialProtected)
        .map(DexExecutionResult::Value))
}

fn is_device_protected_storage(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(context) = context_receiver(call) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_is_private_storage(context, PrivateStorageKind::DeviceProtected)
        .map(DexExecutionResult::Int))
}

fn is_credential_protected_storage(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(context) = context_receiver(call) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_is_private_storage(context, PrivateStorageKind::CredentialProtected)
        .map(DexExecutionResult::Int))
}

fn get_database_path(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().context_database_path_file(invocation))
}

fn register_component_callbacks(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
    {
        return Ok(None);
    }

    let context_key = call.value_identity_key(&args[0]);
    let callback = args[1].clone();
    let callback_key = call.value_identity_key(&callback);
    let mut app = call.app_mut();
    let callbacks = app.component_callbacks.entry(context_key).or_default();

    if !callbacks
        .iter()
        .any(|registered| call.value_identity_key(registered) == callback_key)
    {
        callbacks.push(callback);
    }

    Ok(Some(DexExecutionResult::Void))
}

fn unregister_component_callbacks(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
    {
        return Ok(None);
    }

    let context_key = call.value_identity_key(&args[0]);
    let callback_key = call.value_identity_key(&args[1]);
    let mut app = call.app_mut();
    let Some(callbacks) = app.component_callbacks.get_mut(&context_key) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    callbacks.retain(|callback| call.value_identity_key(callback) != callback_key);
    if callbacks.is_empty() {
        app.component_callbacks.remove(&context_key);
    }

    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base ContextImpl.java#getSharedPreferencesPath, makeFilename
fn get_shared_preferences(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if matches!(
        invocation.arguments.get(1),
        Some(DexValue::String(name)) if name.contains('/')
    ) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IllegalArgumentException;"),
        )));
    }
    Ok(call
        .vm()
        .shared_preferences_reference(invocation)
        .map(DexExecutionResult::Value))
}

fn get_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    match call.vm().context_string_resource(invocation) {
        Ok(Some(value)) => Ok(Some(DexExecutionResult::Value(value))),
        Ok(None) => Ok(Some(DexExecutionResult::Throw(
            call.vm()
                .resource_not_found_for_request(invocation, "string"),
        ))),
        Err(error) => Ok(Some(DexExecutionResult::Throw(
            call.vm().resource_not_found_exception(error),
        ))),
    }
}

fn get_formatted_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    match call.vm().context_formatted_string_resource(invocation) {
        Ok(Some(value)) => Ok(Some(DexExecutionResult::Value(value))),
        Ok(None) => Ok(Some(DexExecutionResult::Throw(
            call.vm()
                .resource_not_found_for_request(invocation, "string"),
        ))),
        Err(error) => Ok(Some(DexExecutionResult::Throw(
            call.vm().resource_not_found_exception(error),
        ))),
    }
}

fn get_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    match call.vm().context_string_resource(invocation) {
        Ok(Some(value)) => Ok(Some(DexExecutionResult::Value(value))),
        Ok(None) => Ok(Some(DexExecutionResult::Throw(
            call.vm().resource_not_found_for_request(invocation, "text"),
        ))),
        Err(error) => Ok(Some(DexExecutionResult::Throw(
            call.vm().resource_not_found_exception(error),
        ))),
    }
}

fn get_drawable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(resource_id) = args[1] else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(
        call.vm().drawable_resource_value(resource_id as u32),
    )))
}

fn get_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    match call.vm().resources_get_color(invocation) {
        Ok(Some(result)) => Ok(Some(result)),
        Ok(None) => Ok(None),
        Err(error) => Ok(Some(DexExecutionResult::Throw(
            call.vm().resource_not_found_exception(error),
        ))),
    }
}

fn get_main_executor(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/Executor;.main"),
    ))))
}

fn get_resources(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/res/Resources;.bootstrap"),
    ))))
}

fn get_content_resolver(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/ContentResolver;.bootstrap"),
    ))))
}

fn get_application_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: frameworks-base Context.java#getApplicationInfo
    Ok(call
        .program()
        .context_application_info()
        .map(DexExecutionResult::Value))
}

fn get_system_service(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_system_service_for_name(invocation)
        .map(DexExecutionResult::Value))
}

fn get_system_service_by_class(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_system_service_for_class(invocation)
        .map(DexExecutionResult::Value))
}

fn obtain_styled_attributes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_obtain_styled_attributes(invocation)
        .map(DexExecutionResult::Value))
}

fn obtain_styled_attributes_for_style(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_obtain_styled_attributes_for_style(invocation)
        .map(DexExecutionResult::Value))
}

pub(crate) fn obtain_attribute_set_styled_attributes(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if !matches!(args.len(), 3 | 5) {
        return Ok(None);
    }
    if !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    match &args[1] {
        DexValue::Null | DexValue::Int(0) | DexValue::Object(_) | DexValue::Reference(_) => {}
        _ => return Ok(None),
    }
    if !call.value_is_object_like(&args[2]) {
        return Ok(None);
    }
    if args.len() == 5 {
        if !matches!(args[3], DexValue::Int(_)) || !matches!(args[4], DexValue::Int(_)) {
            return Ok(None);
        }
        return Ok(Some(DexExecutionResult::Value(DexValue::Reference(
            Rc::from(format!(
                "Landroid/content/res/TypedArray;:{}:{}:{}:{}",
                call.value_identity_key(&args[1]),
                call.value_identity_key(&args[2]),
                args[3],
                args[4]
            )),
        ))));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Landroid/content/res/TypedArray;:{}:{}",
            call.value_identity_key(&args[1]),
            call.value_identity_key(&args[2])
        )),
    ))))
}

fn get_package_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        call.vm().bootstrap_process_name(),
    )))))
}

fn check_permission(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_check_permission(invocation)
        .map(DexExecutionResult::Int))
}

fn get_package_manager(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/pm/PackageManager;.bootstrap"),
    ))))
}

fn get_class_loader(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/lang/ClassLoader;.app"),
    ))))
}

fn get_main_looper(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/os/Looper;:main"),
    ))))
}

fn init_context_wrapper(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .initialize_context_wrapper(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_base_context(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .context_wrapper_base_context(invocation)
        .map(DexExecutionResult::Value))
}
