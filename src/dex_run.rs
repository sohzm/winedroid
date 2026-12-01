use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::apk::ApkArchive;
#[cfg(test)]
use crate::binary_xml::{self, XmlEvent};
use crate::config::{DisplaySize, WinedroidConfig};
use crate::dex::{
    self, DexAnnotation, DexAnnotationValue, DexClassDef, DexCodeItem, DexEncodedMethod,
    DexFieldId, DexFile, DexMethodId, DEX_VISIBILITY_RUNTIME,
};
use crate::dex_interpreter::{
    self, DexArrayLength, DexArrayRead, DexArrayWrite, DexCheckCastResult, DexClassAccess,
    DexExecutionResult, DexFieldAccess, DexFieldWrite, DexFilledNewArray, DexFrame,
    DexGeneratedException, DexInstanceOf, DexInvocation, DexInvocationFrame, DexInvocationHandler,
    DexInvocationRegisters, DexInvocationResult, DexInvokeKind, DexNewArray, DexNewInstance,
    DexObjectRef, DexParkedExecution, DexParkedStep, DexPendingResult, DexStaticFieldAccess,
    DexStaticFieldReadResult, DexStaticFieldWrite, DexStaticFieldWriteResult, DexStringAccess,
    DexTypeCheck, DexValue, RegTag,
};
use crate::error::{Result, WinedroidError};
use crate::external_storage::ExternalStoragePolicy;
use crate::input::InputKey;
use crate::manifest;
use crate::resource_table::{self, ResourceFile, ResourceValue};
use crate::trace;

mod android;
mod bootstrap;
mod bootstrap_fields;
mod builtins;
mod collections;
#[cfg(all(feature = "jit", not(target_family = "wasm")))]
mod dex3oat_bridge;
mod fast_builtins;
mod framework_bridge;
mod heap;
mod helpers;
mod host_actions;
mod intrinsics;
mod invocation;
#[cfg(all(feature = "jit", not(target_family = "wasm")))]
mod jit_trampolines;
#[cfg(all(feature = "jit", not(target_family = "wasm")))]
pub(crate) use vm_heap::{
    JitArrayHeader, JitFieldCacheSlot, JitHeapView, JitInvokeCacheSlot, JitObjectHeader,
    ARRAY_KIND_INT, ARRAY_KIND_LONG, ARRAY_KIND_NONE, ARRAY_KIND_OBJECT, DIRECT_INVOKE_MAX_ARGS,
    INVOKE_CACHE_DIRECT, INVOKE_CACHE_EMPTY, INVOKE_CACHE_FAST_BUILTIN, INVOKE_CACHE_NOOP_VOID,
    INVOKE_CACHE_NULL_ASSERT,
};
mod java_big_decimal;
pub(crate) mod java_core;
mod java_io;
mod java_nio;
pub(crate) mod java_primitives;
pub(crate) mod java_text;
mod jni_support;
mod method_filters;
mod missing_support;
mod model;
mod native;
pub(crate) mod reflection;
pub(crate) mod runtime;
mod sqlite;
mod storage;
mod view;
mod vm;
mod vm_heap;

use android::content_res::*;
use android::os::*;
use bootstrap::*;
use bootstrap_fields::*;
use collections::*;
pub(crate) use framework_bridge::{
    fw_value_class_descriptor, fw_value_identity_key, fw_value_is_object_like,
};
use heap::*;
use helpers::*;
use intrinsics::*;
use java_big_decimal::*;
use java_primitives::*;
use java_text::*;
#[cfg(all(feature = "jit", not(target_family = "wasm")))]
use jit_trampolines::*;
use method_filters::*;
pub use model::*;
use reflection::*;
use runtime::*;
use sqlite::{SqliteSessionKey, SqliteTransactionError, SqliteTransactionState};
use view::*;
use vm::*;

const MAX_INVOCATION_DEPTH: usize = 512;
const DEX_ACC_STATIC: u32 = 0x0008;
// cite: art modifiers.h#kAccFinal
const DEX_ACC_FINAL: u32 = 0x0010;
const DEX_ACC_VOLATILE: u32 = 0x0040;
const JAVA_ACC_PUBLIC: u32 = 0x0001;
const JAVA_ACC_PRIVATE: u32 = 0x0002;
#[cfg(test)]
const JAVA_ACC_PROTECTED: u32 = 0x0004;
const JAVA_ACC_FINAL: u32 = 0x0010;
#[cfg(test)]
const JAVA_ACC_TRANSIENT: u32 = 0x0080;
const JAVA_ACC_INTERFACE: u32 = 0x0200;
const JAVA_ACC_ABSTRACT: u32 = 0x0400;
const JAVA_ACC_SYNTHETIC: u32 = 0x1000;
#[cfg(test)]
const ANDROID_CALENDAR_HOUR_OF_DAY: i32 = 11;
#[cfg(test)]
const BOOTSTRAP_HOUR_OF_DAY: i32 = 12;
const BOOTSTRAP_ANDROID_SDK_INT: i32 = 35;
const ANDROID_PERMISSION_GRANTED: i32 = 0;
const ANDROID_PERMISSION_DENIED: i32 = -1;
const BOOTSTRAP_PROCESS_NAME: &str = "winedroid.bootstrap";
const BOOTSTRAP_PROCESS_ID: i32 = 1000;
const BOOTSTRAP_PROCESS_UID: i32 = 10000;
#[cfg(test)]
const BOOTSTRAP_DISPLAY_WIDTH: i32 = 420;
#[cfg(test)]
const BOOTSTRAP_DISPLAY_HEIGHT: i32 = 760;
#[cfg(test)]
const BOOTSTRAP_DISPLAY_DENSITY: f32 = 1.0;
const BOOTSTRAP_DISPLAY_DENSITY_DPI: i32 = 160;
const BOOTSTRAP_FONT_SCALE: f32 = 1.0;
const ANDROID_CONTENT_VIEW_ID: i32 = 16908290;
// cite: frameworks-base screen_toolbar.xml#action_bar
const ANDROID_ACTION_BAR_VIEW_ID: i32 = 0x01ff_0001;
const XML_PULL_START_DOCUMENT: i32 = 0;
const XML_PULL_END_DOCUMENT: i32 = 1;
const XML_PULL_START_TAG: i32 = 2;
const XML_PULL_END_TAG: i32 = 3;
const ANDROID_INTENT_ACTION_VIEW: &str = "android.intent.action.VIEW";
const MAX_UI_THREAD_PUMP_PASSES: usize = 8;
const FRAME_INTERVAL_NANOS: i64 = 16_666_666;

type MethodCacheKey = u64;

fn method_cache_key(dex_file_index: usize, method_index: u32) -> MethodCacheKey {
    ((dex_file_index as u64) << 32) | u64::from(method_index)
}

// cite: art class_linker.cc#FieldTypeOrderFromFirstDescriptorCharacter
fn runtime_field_type_order(type_descriptor: &str) -> u8 {
    match type_descriptor.as_bytes().first() {
        Some(b'L') | Some(b'[') => 0,
        Some(b'J') => 1,
        Some(b'D') => 2,
        Some(b'I') => 3,
        Some(b'F') => 4,
        Some(b'C') => 5,
        Some(b'S') => 6,
        Some(b'Z') => 7,
        Some(b'B') => 8,
        _ => 0,
    }
}

pub fn run_dex_method(apk_path: &Path, class_name: &str, method_name: &str) -> Result<()> {
    let program = DexProgram::load(apk_path)?;
    let class_descriptor = normalize_class_name(class_name);
    let resolved = program.resolve_named_method(&class_descriptor, method_name)?;
    let initial_arguments = program.prepare_entrypoint_initial_arguments(&resolved)?;

    let result =
        program.execute_method(Some(apk_path), &resolved, initial_arguments.as_deref(), 0)?;
    if let DexExecutionResult::Parked(execution) = &result {
        program.discard_parked_execution(execution);
        return Err(WinedroidError::new(format!(
            "DEX entrypoint parked without a guest-thread scheduler\nclass: {class_descriptor}\nmethod: {method_name}"
        )));
    }
    println!("DEX result");
    println!("  {result}");

    Ok(())
}

pub(crate) fn start_activity_on_create_runtime_with_app_data_and_config(
    apk_path: &Path,
    activity_name: &str,
    app_data_dir: Option<&Path>,
    app_device_data_dir: Option<&Path>,
    shared_storage_dir: Option<&Path>,
    config: WinedroidConfig,
) -> Result<DexActivityRuntime> {
    let program = {
        let _span = trace::span("runtime", "load DEX program");
        DexProgram::load_with_app_data_dir_and_config(
            apk_path,
            app_data_dir,
            app_device_data_dir,
            shared_storage_dir,
            config,
        )?
    };
    let class_descriptor = normalize_class_name(activity_name);
    let started = {
        let _span = trace::span("runtime", "run Activity.onCreate lifecycle");
        program.start_activity_on_create(&class_descriptor, 0)?
    };

    Ok(DexActivityRuntime {
        program,
        class_descriptor: started.class_descriptor,
        method_signature: started.method_signature,
        result: started.result,
        last_view_snapshot: std::cell::RefCell::new(None),
    })
}

fn activity_receiver_argument(initial_arguments: &Option<Vec<DexValue>>) -> Result<DexValue> {
    let Some(arguments) = initial_arguments else {
        return Err(WinedroidError::new(
            "Activity onCreate did not receive an Activity receiver argument",
        ));
    };
    let Some(receiver) = arguments.first() else {
        return Err(WinedroidError::new(
            "Activity onCreate argument list is empty",
        ));
    };

    match receiver {
        DexValue::Object(_) | DexValue::Reference(_) => Ok(receiver.clone()),
        DexValue::Uninitialized
        | DexValue::Null
        | DexValue::Int(_)
        | DexValue::Long(_)
        | DexValue::Float(_)
        | DexValue::String(_) => Err(WinedroidError::new(format!(
            "Activity onCreate receiver is not object-backed\nreceiver: {receiver}"
        ))),
    }
}

impl DexActivityRuntime {
    pub fn activity_start(&self) -> DexActivityStart {
        let active = self.program.active_activity_start();

        DexActivityStart {
            class_descriptor: active
                .as_ref()
                .map(|activity| activity.class_descriptor.clone())
                .unwrap_or_else(|| self.class_descriptor.clone()),
            method_signature: active
                .as_ref()
                .map(|activity| activity.method_signature.clone())
                .unwrap_or_else(|| self.method_signature.clone()),
            result: active
                .map(|activity| activity.result)
                .unwrap_or_else(|| self.result.clone()),
            view_snapshot: self.view_snapshot(),
            resources: self.program.resources.clone(),
        }
    }

    pub fn view_snapshot(&self) -> DexViewSnapshot {
        self.program.view_snapshot()
    }

    pub fn click_view_id(&self, view_id: i32) -> Result<i32> {
        self.program.perform_view_click_by_id(view_id, 0)
    }

    pub fn click_preference(&self, preference_key: &str) -> Result<i32> {
        self.program.perform_preference_click(preference_key, 0)
    }

    pub fn click_touch(&self, x: u32, y: u32) -> Result<i32> {
        self.program
            .perform_runtime_view_touch(x as f32, y as f32, 0)
    }

    pub fn touch_hold(&self, x: u32, y: u32, hold_ms: u64) -> Result<i32> {
        self.program
            .perform_runtime_view_touch_hold(x as f32, y as f32, hold_ms, 0)
    }

    pub fn touch_swipe(
        &self,
        start: (u32, u32),
        end: (u32, u32),
        duration_ms: u64,
        steps: Option<u32>,
    ) -> Result<i32> {
        self.program.perform_runtime_view_swipe(
            start.0 as f32,
            start.1 as f32,
            end.0 as f32,
            end.1 as f32,
            duration_ms,
            steps,
            0,
        )
    }

    pub fn focus_view(&self, view_id: i32) -> Result<i32> {
        self.program.focus_view_by_id(view_id)
    }

    pub fn key_input(&self, characters: &str, key: InputKey) -> Result<i32> {
        self.program.handle_key_input(characters, key, 0)
    }

    pub fn click_dialog_button(&self, dialog_index: usize, button_index: usize) -> Result<i32> {
        self.program.click_dialog_button(dialog_index, button_index)
    }

    pub fn click_dialog_item(&self, dialog_index: usize, item_index: usize) -> Result<i32> {
        self.program.click_dialog_item(dialog_index, item_index, 0)
    }

    pub fn take_host_actions(&self) -> Vec<DexHostAction> {
        self.program.take_host_actions()
    }

    pub fn register_view_text(&self, view_id: i32, text: &str) -> Result<()> {
        // cite: frameworks-base TextView.java#TextView_text
        if self.program.view_text(view_id)?.is_some() {
            return Ok(());
        }

        self.program.write_view_text(view_id, text)
    }

    pub fn register_view_visibility(&self, view_id: i32, visibility: i32) -> Result<()> {
        self.program
            .write_view_visibility_value(view_id, visibility)
    }

    pub fn view_text(&self, view_id: i32) -> Result<Option<String>> {
        self.program.view_text(view_id)
    }

    #[cfg_attr(not(target_os = "emscripten"), allow(dead_code))]
    pub fn activity_overlays(&self) -> Vec<DexActivityOverlay> {
        self.program.activity_overlays()
    }

    #[cfg_attr(not(target_os = "emscripten"), allow(dead_code))]
    pub fn dialog_overlays(&self) -> Vec<DexDialogOverlay> {
        self.program.dialog_overlays()
    }

    pub fn dialog_content_layouts(&self) -> Vec<i32> {
        self.program.dialog_content_layouts()
    }

    pub fn preference_snapshot(&self) -> Vec<DexPreferenceSnapshot> {
        self.program.preference_snapshot()
    }

    pub fn dispatch_view_tree_draw_listeners(&self) -> Result<usize> {
        self.program.dispatch_view_tree_draw_listeners(0)
    }

    pub fn pump_ui_thread(&self, width: u32, height: u32) -> Result<DexUiPumpResult> {
        self.pump_ui_thread_with_budget(width, height, MAX_UI_THREAD_PUMP_PASSES, None)
    }

    pub fn pump_ui_thread_with_budget(
        &self,
        width: u32,
        height: u32,
        max_passes: usize,
        max_work_items_per_pass: Option<usize>,
    ) -> Result<DexUiPumpResult> {
        // cite: frameworks-base View.java#updateDisplayListIfDirty
        let before = self.last_view_snapshot.borrow_mut().take();
        let dispatch = self.program.dispatch_pending_main_loop_with_budget(
            width,
            height,
            0,
            max_passes,
            max_work_items_per_pass,
        )?;
        let view_snapshot_changed = if dispatch.dispatched == 0 && before.is_some() {
            *self.last_view_snapshot.borrow_mut() = before;
            false
        } else {
            let after = self.view_snapshot();
            let changed = before.as_ref().map_or(true, |before| before != &after);
            *self.last_view_snapshot.borrow_mut() = Some(after);
            changed
        };
        let runtime = self.program.runtime.borrow();
        let pending_non_frame_work = runtime.has_pending_non_frame_main_work();
        let pending_main_work = runtime.has_pending_main_work();

        Ok(DexUiPumpResult {
            dispatched: dispatch.dispatched,
            view_snapshot_changed,
            pending_non_frame_work,
            pending_main_work,
            work_budget_exhausted: dispatch.work_budget_exhausted,
        })
    }

    pub fn register_declared_on_click_handler(
        &self,
        view_id: i32,
        method_name: &str,
    ) -> Result<()> {
        self.program
            .write_declared_on_click_handler(view_id, method_name)
    }

    pub fn set_frame_interval_nanos(&self, frame_interval_nanos: i64) {
        self.program
            .runtime
            .borrow_mut()
            .set_frame_interval_nanos(frame_interval_nanos);
    }

    pub fn advance_frame_clock(&self, skipped_intervals: i64) {
        self.program
            .runtime
            .borrow_mut()
            .begin_driven_frame(skipped_intervals);
    }

    pub fn finish_driven_frame(&self) {
        self.program.runtime.borrow_mut().finish_driven_frame();
    }

    pub fn wants_frames(&self) -> bool {
        let runtime = self.program.runtime.borrow();
        runtime.has_pending_main_work() || runtime.has_delayed_handler_posts()
    }

    pub fn main_thread_idle(&self) -> bool {
        self.program.runtime.borrow().main_thread_is_idle()
    }

    pub fn next_wake_delay_millis(&self) -> Option<i64> {
        self.program.runtime.borrow().next_wake_delay_millis()
    }
}

#[derive(Clone)]
pub(crate) struct DexCallFrame {
    pub class_descriptor: Rc<str>,
    pub method_name: Rc<str>,
}

thread_local! {
    static DEX_CALL_FRAMES: RefCell<Vec<DexCallFrame>> = const { RefCell::new(Vec::new()) };
}

pub(crate) struct DexCallFrameGuard;

impl Drop for DexCallFrameGuard {
    fn drop(&mut self) {
        DEX_CALL_FRAMES.with(|frames| {
            frames.borrow_mut().pop();
        });
    }
}

fn push_dex_call_frame(class_descriptor: &str, method_name: &str) -> DexCallFrameGuard {
    DEX_CALL_FRAMES.with(|frames| {
        frames.borrow_mut().push(DexCallFrame {
            class_descriptor: Rc::from(class_descriptor),
            method_name: Rc::from(method_name),
        });
    });
    DexCallFrameGuard
}

pub(crate) fn dex_call_frames_snapshot() -> Vec<DexCallFrame> {
    DEX_CALL_FRAMES.with(|frames| frames.borrow().clone())
}

pub(crate) struct DexProgram {
    strict_missing: bool,
    dex_files: Vec<DexFile>,
    package_name: Option<String>,
    target_sdk_version: i32,
    external_storage_policy: ExternalStoragePolicy,
    application_class_descriptor: Option<String>,
    activity_themes: HashMap<String, u32>,
    application_theme: Option<u32>,
    activity_labels: HashMap<String, u32>,
    application_label: Option<u32>,
    apk_path: Option<PathBuf>,
    #[cfg(test)]
    _test_app_data_dir: Option<PathBuf>,
    #[cfg(test)]
    app_device_data_dir: Option<PathBuf>,
    default_private_storage: crate::guest_filesystem::PrivateStorageKind,
    guest_filesystem: Option<crate::guest_filesystem::GuestFilesystem>,
    resources: Option<Vec<u8>>,
    config: WinedroidConfig,
    caches: RefCell<DexRuntimeCaches>,
    runtime: RefCell<DexRuntimeState>,
    object_class_view: Box<std::cell::UnsafeCell<crate::dex_interpreter::ObjectClassView>>,
    sqlite_guest_database_paths:
        RefCell<HashMap<String, crate::guest_filesystem::ResolvedGuestPath>>,
    sqlite_sessions: RefCell<HashMap<SqliteSessionKey, RuntimeSqliteSession>>,
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    jit_cache: RefCell<crate::jit::JitCache>,
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    jit_heap_view: Box<std::cell::UnsafeCell<JitHeapView>>,
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    aot_cache_path: Option<PathBuf>,
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    aot_dex_checksum: u64,
}

#[cfg(all(feature = "jit", not(target_family = "wasm")))]
impl Drop for DexProgram {
    fn drop(&mut self) {
        if let Some(path) = self.aot_cache_path.as_deref() {
            self.jit_cache.borrow_mut().save_aot_cache(
                path,
                self.aot_dex_checksum,
                Self::object_method_abi(),
            );
        }
    }
}

enum RuntimeSqliteConnection {
    #[cfg(not(target_os = "emscripten"))]
    Guest(crate::capability_sqlite::CapabilityConnection),
    #[cfg(target_os = "emscripten")]
    Browser {
        connection: std::mem::ManuallyDrop<rusqlite::Connection>,
        path: BrowserSqlitePath,
    },
    #[cfg(test)]
    Host(rusqlite::Connection),
}

#[cfg(target_os = "emscripten")]
struct BrowserSqlitePath {
    host_path: PathBuf,
    _resolved: crate::guest_filesystem::ResolvedGuestPath,
    parent: crate::capability_fs::Directory,
    leaf: std::ffi::CString,
    parent_identity: crate::capability_fs::FileIdentity,
    database_identity: crate::capability_fs::FileIdentity,
}

impl RuntimeSqliteConnection {
    fn connection(&self) -> &rusqlite::Connection {
        match self {
            #[cfg(not(target_os = "emscripten"))]
            Self::Guest(connection) => connection.connection(),
            #[cfg(target_os = "emscripten")]
            Self::Browser { connection, .. } => connection,
            #[cfg(test)]
            Self::Host(connection) => connection,
        }
    }

    #[cfg(target_os = "emscripten")]
    fn validate_path(&self) -> std::io::Result<()> {
        match self {
            Self::Browser { path, .. } => path.validate(),
            #[cfg(test)]
            Self::Host(_) => Ok(()),
        }
    }

    #[cfg(not(target_os = "emscripten"))]
    fn validate_path(&self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Drop for RuntimeSqliteConnection {
    fn drop(&mut self) {
        #[cfg(target_os = "emscripten")]
        match self {
            Self::Browser { connection, path } => match path.validate() {
                Ok(()) => unsafe { std::mem::ManuallyDrop::drop(connection) },
                Err(error) => {
                    eprintln!("SQLite browser connection retained after capability validation failed\n  error: {error}");
                }
            },
            #[cfg(test)]
            Self::Host(_) => {}
        }
    }
}

struct RuntimeSqliteSession {
    connection: RuntimeSqliteConnection,
    transaction: Option<SqliteTransactionState>,
}

struct MainLoopDispatchResult {
    dispatched: usize,
    work_budget_exhausted: bool,
}

impl DexProgram {
    pub(crate) fn display_size(&self) -> DisplaySize {
        self.config.display_size()
    }

    fn resource_resolution_config(&self) -> resource_table::ResourceResolutionConfig {
        let display_size = self.display_size();
        resource_table::ResourceResolutionConfig::android_with_display(
            BOOTSTRAP_ANDROID_SDK_INT as u16,
            self.config.android_configuration_ui_mode(),
            display_size.width() as u16,
            display_size.height() as u16,
        )
    }

    #[cfg(test)]
    fn new(dex_files: Vec<DexFile>) -> Self {
        Self::with_package_name(dex_files, None)
    }

    #[cfg(test)]
    fn with_package_name(dex_files: Vec<DexFile>, package_name: Option<String>) -> Self {
        Self::with_resource_context(dex_files, package_name, None, None, None, None)
    }

    #[cfg(test)]
    fn with_config(dex_files: Vec<DexFile>, config: WinedroidConfig) -> Self {
        Self::with_resource_context_and_config(dex_files, None, None, None, None, None, config)
    }

    #[cfg(test)]
    fn with_application_class_descriptor(
        dex_files: Vec<DexFile>,
        application_class_descriptor: Option<String>,
    ) -> Self {
        Self::with_resource_context(
            dex_files,
            None,
            application_class_descriptor,
            None,
            None,
            None,
        )
    }

    #[cfg(test)]
    fn with_app_data_dir(dex_files: Vec<DexFile>, app_data_dir: PathBuf) -> Result<Self> {
        let program =
            Self::with_resource_context(dex_files, None, None, None, Some(app_data_dir), None);
        program.load_persisted_shared_preferences()?;

        Ok(program)
    }

    #[cfg(test)]
    fn with_guest_filesystem(
        dex_files: Vec<DexFile>,
        package_name: &str,
        app_data_dir: PathBuf,
        shared_storage_dir: PathBuf,
    ) -> Result<Self> {
        let app_device_data_dir = app_data_dir
            .parent()
            .ok_or_else(|| WinedroidError::new("app data directory has no app parent"))?
            .join("data_de");
        fs::create_dir_all(&app_device_data_dir).map_err(|error| {
            WinedroidError::with_source(
                format!(
                    "failed to create device-protected app data directory `{}`",
                    app_device_data_dir.display()
                ),
                error,
            )
        })?;
        let mut program = Self::with_resource_context(
            dex_files,
            Some(package_name.to_owned()),
            None,
            None,
            Some(app_data_dir.clone()),
            None,
        );
        program.app_device_data_dir = Some(app_device_data_dir.clone());
        program.guest_filesystem = Some(crate::guest_filesystem::GuestFilesystem::new(
            package_name,
            app_data_dir,
            app_device_data_dir,
            shared_storage_dir,
        )?);
        program.load_persisted_shared_preferences()?;

        Ok(program)
    }

    #[cfg(test)]
    fn with_guest_filesystem_and_external_storage_policy(
        dex_files: Vec<DexFile>,
        package_name: &str,
        app_data_dir: PathBuf,
        shared_storage_dir: PathBuf,
        external_storage_policy: ExternalStoragePolicy,
    ) -> Result<Self> {
        let mut program =
            Self::with_guest_filesystem(dex_files, package_name, app_data_dir, shared_storage_dir)?;
        program.external_storage_policy = external_storage_policy;

        Ok(program)
    }

    #[cfg(test)]
    fn with_resource_context(
        dex_files: Vec<DexFile>,
        package_name: Option<String>,
        application_class_descriptor: Option<String>,
        apk_path: Option<PathBuf>,
        _app_data_dir: Option<PathBuf>,
        resources: Option<Vec<u8>>,
    ) -> Self {
        Self::with_resource_context_and_config(
            dex_files,
            package_name,
            application_class_descriptor,
            apk_path,
            _app_data_dir,
            resources,
            WinedroidConfig::default(),
        )
    }

    fn with_resource_context_and_config(
        dex_files: Vec<DexFile>,
        package_name: Option<String>,
        application_class_descriptor: Option<String>,
        apk_path: Option<PathBuf>,
        app_data_dir: Option<PathBuf>,
        resources: Option<Vec<u8>>,
        config: WinedroidConfig,
    ) -> Self {
        #[cfg(all(feature = "jit", not(target_family = "wasm")))]
        let (aot_cache_path, aot_dex_checksum) = if jit_dispatch_enabled()
            && !jit_cgdiff_enabled()
            && std::env::var_os("WD_NO_AOT_CACHE").is_none()
        {
            let checksum = compute_dex_aot_checksum(&dex_files);
            let path = aot_cache_dir(apk_path.as_deref(), app_data_dir.as_deref())
                .map(|dir| dir.join(format!("dex3oat_native_{checksum:016x}.wart")));
            (path, checksum)
        } else {
            (None, 0)
        };
        #[cfg(all(feature = "jit", not(target_family = "wasm")))]
        let mut initial_jit_cache = crate::jit::JitCache::new();
        #[cfg(all(feature = "jit", not(target_family = "wasm")))]
        if let Some(path) = aot_cache_path.as_deref() {
            initial_jit_cache.enable_aot_recording();
            let _span = trace::stat_span("perf", "jit load native aot cache");
            initial_jit_cache.load_aot_cache(path, aot_dex_checksum, Self::object_method_abi());
        }
        let program = Self {
            strict_missing: crate::missing::strict_enabled(),
            dex_files,
            package_name,
            target_sdk_version: BOOTSTRAP_ANDROID_SDK_INT,
            external_storage_policy: ExternalStoragePolicy::restricted(BOOTSTRAP_ANDROID_SDK_INT),
            application_class_descriptor,
            activity_themes: HashMap::new(),
            application_theme: None,
            activity_labels: HashMap::new(),
            application_label: None,
            apk_path,
            #[cfg(test)]
            _test_app_data_dir: app_data_dir,
            #[cfg(test)]
            app_device_data_dir: None,
            default_private_storage:
                crate::guest_filesystem::PrivateStorageKind::CredentialProtected,
            guest_filesystem: None,
            resources,
            config,
            caches: RefCell::new(DexRuntimeCaches::default()),
            #[cfg(all(feature = "jit", not(target_family = "wasm")))]
            jit_cache: RefCell::new(initial_jit_cache),
            #[cfg(all(feature = "jit", not(target_family = "wasm")))]
            jit_heap_view: Box::new(std::cell::UnsafeCell::new(JitHeapView::default())),
            #[cfg(all(feature = "jit", not(target_family = "wasm")))]
            aot_cache_path,
            #[cfg(all(feature = "jit", not(target_family = "wasm")))]
            aot_dex_checksum,
            runtime: RefCell::new(DexRuntimeState::new()),
            object_class_view: Box::new(std::cell::UnsafeCell::new(
                crate::dex_interpreter::ObjectClassView::default(),
            )),
            sqlite_guest_database_paths: RefCell::new(HashMap::new()),
            sqlite_sessions: RefCell::new(HashMap::new()),
        };

        {
            let mut runtime = program.runtime.borrow_mut();
            let class_view = program.object_class_view.get();
            runtime
                .heap
                .instance_fields
                .attach_object_class_view(class_view);
            runtime
                .heap
                .array_entries
                .attach_object_class_view(class_view);
            #[cfg(all(feature = "jit", not(target_family = "wasm")))]
            {
                let view = program.jit_heap_view.get();
                runtime.heap.instance_fields.attach_jit_heap_view(view);
                runtime.heap.array_entries.attach_jit_heap_view(view);
            }
        }
        program.apply_configured_frame_interval();
        program.write_bootstrap_configuration_fields();

        program
    }

    fn apply_configured_frame_interval(&self) {
        if let crate::config::WinedroidFrameRate::Fixed { frames_per_second } =
            self.config.frame_rate()
        {
            let interval_nanos =
                crate::frame_clock::frame_interval_nanos_for_fps(frames_per_second);
            self.runtime
                .borrow_mut()
                .set_frame_interval_nanos(interval_nanos);
        }
    }

    fn load_class(&self, class_descriptor: &str) -> Option<Rc<LoadedClass>> {
        if let Some(cached) = self
            .caches
            .borrow()
            .class_defs
            .get(class_descriptor)
            .cloned()
        {
            return cached;
        }

        // cite: libcore ClassLoader.java#loadClass
        // cite: art class_linker.cc#ClassLinker::FindClassInBaseDexClassLoader
        let class_def = if is_bootstrap_class_descriptor(class_descriptor) {
            None
        } else {
            self.dex_files
                .iter()
                .enumerate()
                .find_map(|(dex_file_index, dex_file)| {
                    dex_file
                        .find_class(class_descriptor)
                        .cloned()
                        .map(|class_def| LoadedClass {
                            dex_file_index,
                            class_def,
                        })
                })
                .map(Rc::new)
        };

        self.caches
            .borrow_mut()
            .class_defs
            .insert(class_descriptor.to_owned(), class_def.clone());

        class_def
    }

    fn code_item(&self, resolved: &ResolvedMethod) -> Result<Rc<CachedCodeItem>> {
        let key = CodeItemKey {
            dex_file_index: resolved.dex_file_index,
            code_offset: resolved.encoded_method.code_offset,
        };

        if let Some(code) = self.caches.borrow().code_items.get(&key).cloned() {
            return Ok(code);
        }

        let code = {
            let _span = trace::stat_span("perf", "dex parse code item");
            Rc::new(CachedCodeItem::new(
                self.dex_files[resolved.dex_file_index]
                    .parse_code_item(resolved.encoded_method.code_offset)
                    .map_err(|error| method_execution_error(resolved, error))?,
            ))
        };

        #[cfg(all(feature = "jit", not(target_family = "wasm")))]
        if let Some((compiled, meta)) = self
            .jit_cache
            .borrow()
            .preloaded_object(key.dex_file_index, key.code_offset)
        {
            *code.jit_obj.borrow_mut() = Some((compiled, meta));
            code.jit_state.set(JIT_STATE_COMPILED_OBJ);
        }

        self.caches
            .borrow_mut()
            .code_items
            .insert(key, Rc::clone(&code));

        Ok(code)
    }

    fn method_intrinsic(&self, resolved: &ResolvedMethod) -> Result<Option<MethodIntrinsic>> {
        let key = method_intrinsic_key(resolved);
        if let Some(intrinsic) = self.caches.borrow().method_intrinsics.get(&key).copied() {
            return Ok(intrinsic);
        }

        let intrinsic = if resolved.encoded_method.code_offset == 0 {
            None
        } else {
            let code = self.code_item(resolved)?;
            detect_method_intrinsic(self, resolved, &code)?
        };

        self.caches
            .borrow_mut()
            .method_intrinsics
            .insert(key, intrinsic);

        Ok(intrinsic)
    }

    fn type_descriptor(&self, dex_file_index: usize, type_index: u32) -> Result<String> {
        Ok(self
            .dex_files
            .get(dex_file_index)
            .ok_or_else(|| WinedroidError::new("dex file index out of range"))?
            .type_descriptor(type_index)?
            .to_owned())
    }

    fn field_id(&self, dex_file_index: usize, field_index: u32) -> Result<Rc<DexFieldId>> {
        if let Some(Some(field)) = self
            .caches
            .borrow()
            .field_ids
            .get(dex_file_index)
            .and_then(|per_dex| per_dex.get(field_index as usize))
        {
            return Ok(Rc::clone(field));
        }

        let field = Rc::new(self.dex_files[dex_file_index].field(field_index)?.clone());
        let mut caches = self.caches.borrow_mut();
        if caches.field_ids.len() <= dex_file_index {
            caches.field_ids.resize(dex_file_index + 1, Vec::new());
        }
        let per_dex = &mut caches.field_ids[dex_file_index];
        if per_dex.len() <= field_index as usize {
            per_dex.resize(field_index as usize + 1, None);
        }
        per_dex[field_index as usize] = Some(Rc::clone(&field));

        Ok(field)
    }

    fn method_id(&self, dex_file_index: usize, method_index: u32) -> Result<Rc<DexMethodId>> {
        if let Some(Some(method)) = self
            .caches
            .borrow()
            .method_ids
            .get(dex_file_index)
            .and_then(|per_dex| per_dex.get(method_index as usize))
        {
            return Ok(Rc::clone(method));
        }

        let method = Rc::new(self.dex_files[dex_file_index].method(method_index)?.clone());
        let mut caches = self.caches.borrow_mut();
        if caches.method_ids.len() <= dex_file_index {
            caches.method_ids.resize(dex_file_index + 1, Vec::new());
        }
        let per_dex = &mut caches.method_ids[dex_file_index];
        if per_dex.len() <= method_index as usize {
            per_dex.resize(method_index as usize + 1, None);
        }
        per_dex[method_index as usize] = Some(Rc::clone(&method));

        Ok(method)
    }

    fn method_proto_descriptor(&self, dex_file_index: usize, method_index: u32) -> Result<Rc<str>> {
        if let Some(Some(descriptor)) = self
            .caches
            .borrow()
            .method_proto_descriptors
            .get(dex_file_index)
            .and_then(|per_dex| per_dex.get(method_index as usize))
        {
            return Ok(Rc::clone(descriptor));
        }
        let method = self.method_id(dex_file_index, method_index)?;
        let descriptor: Rc<str> = Rc::from(method.proto.descriptor());
        let mut caches = self.caches.borrow_mut();
        if caches.method_proto_descriptors.len() <= dex_file_index {
            caches
                .method_proto_descriptors
                .resize(dex_file_index + 1, Vec::new());
        }
        let per_dex = &mut caches.method_proto_descriptors[dex_file_index];
        if per_dex.len() <= method_index as usize {
            per_dex.resize(method_index as usize + 1, None);
        }
        per_dex[method_index as usize] = Some(Rc::clone(&descriptor));
        Ok(descriptor)
    }

    fn field_inline_cache(&self, dex_file_index: usize, field_index: u32) -> Option<(u32, u16)> {
        self.caches
            .borrow()
            .field_inline_caches
            .get(dex_file_index)
            .and_then(|per_dex| per_dex.get(field_index as usize).copied().flatten())
    }

    fn store_field_inline_cache(
        &self,
        dex_file_index: usize,
        field_index: u32,
        cache: Option<(u32, u16)>,
    ) {
        let mut caches = self.caches.borrow_mut();
        if caches.field_inline_caches.len() <= dex_file_index {
            caches
                .field_inline_caches
                .resize(dex_file_index + 1, Vec::new());
        }
        let per_dex = &mut caches.field_inline_caches[dex_file_index];
        if per_dex.len() <= field_index as usize {
            per_dex.resize(field_index as usize + 1, None);
        }
        per_dex[field_index as usize] = cache;
    }

    fn read_stored_instance_field_ic(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
        signature: &str,
    ) -> Option<DexValue> {
        let DexValue::Object(object_ref) = object else {
            return self.read_stored_instance_field_by_signature(object, signature);
        };
        let mut cache = self.field_inline_cache(dex_file_index, field_index);
        let before = cache;
        let value = self
            .runtime
            .borrow()
            .heap
            .instance_fields
            .object_field_cached(object_ref.id, signature, &mut cache);
        if cache != before {
            self.store_field_inline_cache(dex_file_index, field_index, cache);
        }
        value
    }

    fn read_stored_instance_field_resolved(
        &self,
        resolved: &ResolvedInstanceField,
        object: &DexValue,
    ) -> Result<Option<DexValue>> {
        let DexValue::Object(object_ref) = object else {
            return Ok(self.read_stored_instance_field_by_signature(object, &resolved.signature));
        };
        let Some(class_descriptor) = self
            .runtime
            .borrow()
            .heap
            .instance_fields
            .object_class_rc(object_ref.id)
        else {
            return Ok(None);
        };
        self.ensure_instance_class_layout(&class_descriptor)?;
        let Some(slot) = self.resolved_slot_for_class(resolved, &class_descriptor) else {
            return Ok(self
                .runtime
                .borrow()
                .heap
                .instance_fields
                .object_field(object_ref.id, &resolved.signature));
        };
        Ok(self
            .runtime
            .borrow()
            .heap
            .instance_fields
            .object_field_slot(object_ref.id, slot))
    }

    fn write_stored_instance_field_ic(
        &self,
        dex_file_index: usize,
        field_index: u32,
        object: &DexValue,
        signature: &str,
        value: DexValue,
    ) -> bool {
        let DexValue::Object(object_ref) = object else {
            return self.write_stored_instance_field_by_signature(object, signature, value);
        };
        let mut cache = self.field_inline_cache(dex_file_index, field_index);
        let before = cache;
        self.runtime
            .borrow_mut()
            .heap
            .instance_fields
            .set_object_field_cached(object_ref.id, signature, value, &mut cache);
        if cache != before {
            self.store_field_inline_cache(dex_file_index, field_index, cache);
        }
        true
    }

    fn write_stored_instance_field_resolved(
        &self,
        resolved: &ResolvedInstanceField,
        object: &DexValue,
        value: DexValue,
    ) -> Result<bool> {
        let DexValue::Object(object_ref) = object else {
            return Ok(self.write_stored_instance_field_by_signature(
                object,
                &resolved.signature,
                value,
            ));
        };
        let Some(class_descriptor) = self
            .runtime
            .borrow()
            .heap
            .instance_fields
            .object_class_rc(object_ref.id)
        else {
            return Ok(false);
        };
        self.ensure_instance_class_layout(&class_descriptor)?;
        let Some(slot) = self.resolved_slot_for_class(resolved, &class_descriptor) else {
            let mut cache = None;
            self.runtime
                .borrow_mut()
                .heap
                .instance_fields
                .set_object_field_cached(object_ref.id, &resolved.signature, value, &mut cache);
            return Ok(true);
        };
        Ok(self
            .runtime
            .borrow_mut()
            .heap
            .instance_fields
            .set_object_field_slot(object_ref.id, slot, value))
    }

    fn resolved_slot_for_class(
        &self,
        resolved: &ResolvedInstanceField,
        class_descriptor: &str,
    ) -> Option<u16> {
        if class_descriptor == resolved.declaring_class {
            return Some(resolved.slot);
        }
        self.runtime
            .borrow()
            .heap
            .instance_fields
            .class_field_slot(class_descriptor, &resolved.signature)
            .map(|(_layout, slot)| slot)
    }

    fn field_id_and_signature(
        &self,
        dex_file_index: usize,
        field_index: u32,
    ) -> Result<(Rc<DexFieldId>, Rc<str>)> {
        if let Some(Some(signature)) = self
            .caches
            .borrow()
            .field_signatures_by_index
            .get(dex_file_index)
            .and_then(|per_dex| per_dex.get(field_index as usize))
        {
            let field = self.field_id(dex_file_index, field_index)?;
            return Ok((field, Rc::clone(signature)));
        }

        let field = self.field_id(dex_file_index, field_index)?;
        let signature = self.field_signature(&field);
        let mut caches = self.caches.borrow_mut();
        if caches.field_signatures_by_index.len() <= dex_file_index {
            caches
                .field_signatures_by_index
                .resize(dex_file_index + 1, Vec::new());
        }
        let per_dex = &mut caches.field_signatures_by_index[dex_file_index];
        if per_dex.len() <= field_index as usize {
            per_dex.resize(field_index as usize + 1, None);
        }
        per_dex[field_index as usize] = Some(Rc::clone(&signature));

        Ok((field, signature))
    }

    fn field_signature_by_index(&self, dex_file_index: usize, field_index: u32) -> Result<Rc<str>> {
        if let Some(Some(signature)) = self
            .caches
            .borrow()
            .field_signatures_by_index
            .get(dex_file_index)
            .and_then(|per_dex| per_dex.get(field_index as usize))
        {
            return Ok(Rc::clone(signature));
        }

        let field = self.field_id(dex_file_index, field_index)?;
        let signature = self.field_signature(&field);
        let mut caches = self.caches.borrow_mut();
        if caches.field_signatures_by_index.len() <= dex_file_index {
            caches
                .field_signatures_by_index
                .resize(dex_file_index + 1, Vec::new());
        }
        let per_dex = &mut caches.field_signatures_by_index[dex_file_index];
        if per_dex.len() <= field_index as usize {
            per_dex.resize(field_index as usize + 1, None);
        }
        per_dex[field_index as usize] = Some(Rc::clone(&signature));

        Ok(signature)
    }

    fn field_signature(&self, field: &DexFieldId) -> Rc<str> {
        if let Some(signature) = self.caches.borrow().field_signatures.get(field) {
            return Rc::clone(signature);
        }

        let signature: Rc<str> = match framework_field_declaring_class(field) {
            Some(declaring_class) => Rc::from(format!(
                "{}.{}:{}",
                declaring_class, field.name, field.type_descriptor
            )),
            None => Rc::from(field.display_signature()),
        };
        self.caches
            .borrow_mut()
            .field_signatures
            .insert(field.clone(), Rc::clone(&signature));

        signature
    }

    fn resolved_instance_field(
        &self,
        dex_file_index: usize,
        field_index: u32,
    ) -> Result<Option<Rc<ResolvedInstanceField>>> {
        if let Some(Some(resolved)) = self
            .caches
            .borrow()
            .resolved_instance_fields
            .get(dex_file_index)
            .and_then(|per_dex| per_dex.get(field_index as usize))
        {
            return Ok(Some(Rc::clone(resolved)));
        }

        let (field, signature) = self.field_id_and_signature(dex_file_index, field_index)?;
        self.ensure_instance_class_layout(&field.class_descriptor)?;
        let Some((_layout, slot)) = self
            .runtime
            .borrow()
            .heap
            .instance_fields
            .class_field_slot(&field.class_descriptor, &signature)
        else {
            return Ok(None);
        };
        let access_flags = self.instance_field_access_flags(&field).unwrap_or(0);
        let resolved = Rc::new(ResolvedInstanceField {
            declaring_class: field.class_descriptor.clone(),
            type_descriptor: field.type_descriptor.clone(),
            access_flags,
            is_volatile: access_flags & DEX_ACC_VOLATILE != 0,
            slot,
            default_value: default_field_value(&field),
            field,
            signature,
        });
        self.store_resolved_instance_field(dex_file_index, field_index, &resolved);
        Ok(Some(resolved))
    }

    fn store_resolved_instance_field(
        &self,
        dex_file_index: usize,
        field_index: u32,
        resolved: &Rc<ResolvedInstanceField>,
    ) {
        let mut caches = self.caches.borrow_mut();
        if caches.resolved_instance_fields.len() <= dex_file_index {
            caches
                .resolved_instance_fields
                .resize(dex_file_index + 1, Vec::new());
        }
        let per_dex = &mut caches.resolved_instance_fields[dex_file_index];
        if per_dex.len() <= field_index as usize {
            per_dex.resize(field_index as usize + 1, None);
        }
        per_dex[field_index as usize] = Some(Rc::clone(resolved));
    }

    fn resolved_static_field(
        &self,
        dex_file_index: usize,
        field_index: u32,
    ) -> Result<Option<Rc<ResolvedStaticField>>> {
        if let Some(Some(resolved)) = self
            .caches
            .borrow()
            .resolved_static_fields
            .get(dex_file_index)
            .and_then(|per_dex| per_dex.get(field_index as usize))
        {
            return Ok(Some(Rc::clone(resolved)));
        }

        let (field, signature) = self.field_id_and_signature(dex_file_index, field_index)?;
        self.ensure_static_class_layout(&field.class_descriptor)?;
        let Some(slot) = self
            .runtime
            .borrow()
            .heap
            .static_fields
            .class_field_slot(&field.class_descriptor, &signature)
        else {
            return Ok(None);
        };
        let access_flags = self.static_field_access_flags(&field).unwrap_or(0);
        let resolved = Rc::new(ResolvedStaticField {
            declaring_class: field.class_descriptor.clone(),
            type_descriptor: field.type_descriptor.clone(),
            access_flags,
            is_volatile: access_flags & DEX_ACC_VOLATILE != 0,
            slot,
            default_value: default_field_value(&field),
            field,
            signature,
        });
        self.store_resolved_static_field(dex_file_index, field_index, &resolved);
        Ok(Some(resolved))
    }

    fn store_resolved_static_field(
        &self,
        dex_file_index: usize,
        field_index: u32,
        resolved: &Rc<ResolvedStaticField>,
    ) {
        let mut caches = self.caches.borrow_mut();
        if caches.resolved_static_fields.len() <= dex_file_index {
            caches
                .resolved_static_fields
                .resize(dex_file_index + 1, Vec::new());
        }
        let per_dex = &mut caches.resolved_static_fields[dex_file_index];
        if per_dex.len() <= field_index as usize {
            per_dex.resize(field_index as usize + 1, None);
        }
        per_dex[field_index as usize] = Some(Rc::clone(resolved));
    }

    fn ensure_instance_class_layout(&self, class_descriptor: &str) -> Result<()> {
        if self
            .runtime
            .borrow()
            .heap
            .instance_fields
            .class_layout_defined(class_descriptor)
        {
            return Ok(());
        }

        let mut signatures = Vec::new();
        let mut visited = HashSet::new();
        self.collect_instance_layout_signatures(class_descriptor, &mut visited, &mut signatures)?;
        let mut runtime = self.runtime.borrow_mut();
        if !runtime
            .heap
            .instance_fields
            .class_layout_defined(class_descriptor)
        {
            runtime
                .heap
                .instance_fields
                .define_class_layout(class_descriptor, &signatures);
        }
        Ok(())
    }

    fn collect_instance_layout_signatures(
        &self,
        class_descriptor: &str,
        visited: &mut HashSet<String>,
        signatures: &mut Vec<Rc<str>>,
    ) -> Result<()> {
        if !visited.insert(class_descriptor.to_owned()) {
            return Ok(());
        }
        let Some(loaded_class) = self.load_class(class_descriptor) else {
            return Ok(());
        };
        if let Some(superclass) = loaded_class.class_def.superclass_descriptor.as_deref() {
            self.collect_instance_layout_signatures(superclass, visited, signatures)?;
        }
        for encoded_field in &loaded_class.class_def.instance_fields {
            let field = self.field_id(loaded_class.dex_file_index, encoded_field.field_index)?;
            signatures.push(self.field_signature(&field));
        }
        Ok(())
    }

    fn instance_field_access_flags(&self, field: &DexFieldId) -> Option<u32> {
        let loaded_class = self.load_class(&field.class_descriptor)?;
        for encoded_field in &loaded_class.class_def.instance_fields {
            let Ok(candidate) =
                self.field_id(loaded_class.dex_file_index, encoded_field.field_index)
            else {
                continue;
            };
            if candidate.as_ref() == field {
                return Some(encoded_field.access_flags);
            }
        }
        None
    }

    fn read_stored_static_field_resolved(
        &self,
        resolved: &ResolvedStaticField,
    ) -> Option<DexValue> {
        self.runtime
            .borrow()
            .heap
            .static_fields
            .get_slot(&resolved.declaring_class, resolved.slot)
            .cloned()
    }

    fn write_stored_static_field_resolved(
        &self,
        resolved: &ResolvedStaticField,
        value: DexValue,
    ) -> bool {
        self.runtime.borrow_mut().heap.static_fields.set_slot(
            &resolved.declaring_class,
            resolved.slot,
            value,
        )
    }

    fn ensure_static_class_layout(&self, class_descriptor: &str) -> Result<()> {
        if self
            .runtime
            .borrow()
            .heap
            .static_fields
            .class_layout_defined(class_descriptor)
        {
            return Ok(());
        }

        let Some(loaded_class) = self.load_class(class_descriptor) else {
            return Ok(());
        };
        let mut ordered = Vec::new();
        for (index, encoded_field) in loaded_class.class_def.static_fields.iter().enumerate() {
            let field = self.field_id(loaded_class.dex_file_index, encoded_field.field_index)?;
            let signature = self.field_signature(&field);
            ordered.push((
                runtime_field_type_order(&field.type_descriptor),
                index,
                signature,
            ));
        }
        ordered.sort_by(|left, right| left.0.cmp(&right.0).then(left.1.cmp(&right.1)));
        let signatures = ordered
            .into_iter()
            .map(|(_order, _index, signature)| signature)
            .collect::<Vec<_>>();
        let mut runtime = self.runtime.borrow_mut();
        if !runtime
            .heap
            .static_fields
            .class_layout_defined(class_descriptor)
        {
            runtime
                .heap
                .static_fields
                .define_class_layout(class_descriptor, &signatures);
        }
        Ok(())
    }

    fn static_field_access_flags(&self, field: &DexFieldId) -> Option<u32> {
        let loaded_class = self.load_class(&field.class_descriptor)?;
        for encoded_field in &loaded_class.class_def.static_fields {
            let Ok(candidate) =
                self.field_id(loaded_class.dex_file_index, encoded_field.field_index)
            else {
                continue;
            };
            if candidate.as_ref() == field {
                return Some(encoded_field.access_flags);
            }
        }
        None
    }

    fn string_value(&self, dex_file_index: usize, string_index: u32) -> Result<String> {
        let key = StringIdKey {
            dex_file_index,
            string_index,
        };

        if let Some(value) = self.caches.borrow().strings.get(&key).cloned() {
            return Ok(value);
        }

        let value = self.dex_files[dex_file_index]
            .string(string_index)?
            .to_owned();
        self.caches.borrow_mut().strings.insert(key, value.clone());

        Ok(value)
    }

    fn type_descriptor_value(&self, dex_file_index: usize, type_index: u32) -> Result<String> {
        let key = TypeIdKey {
            dex_file_index,
            type_index,
        };

        if let Some(value) = self.caches.borrow().type_descriptors.get(&key).cloned() {
            return Ok(value);
        }

        let value = self.dex_files[dex_file_index]
            .type_descriptor(type_index)?
            .to_owned();
        self.caches
            .borrow_mut()
            .type_descriptors
            .insert(key, value.clone());

        Ok(value)
    }

    // cite: frameworks-base Resources.java#getIdentifier
    pub(crate) fn resource_identifier(&self, name: &str, def_type: &str, def_package: &str) -> i32 {
        let (package, rest) = name
            .split_once(':')
            .map_or((def_package, name), |(package, rest)| (package, rest));
        let (type_name, entry_name) = rest.split_once('/').unwrap_or((def_type, rest));
        if type_name.is_empty() || entry_name.is_empty() {
            return 0;
        }

        if package == "android" {
            // cite: frameworks-base public-final.xml#content, title, home
            return match (type_name, entry_name) {
                ("id", "content") => ANDROID_CONTENT_VIEW_ID,
                ("id", "title") => 0x0102_0016,
                ("id", "home") => 0x0102_002c,
                ("id", "action_bar") => ANDROID_ACTION_BAR_VIEW_ID,
                _ => 0,
            };
        }

        let Some(resources) = self.resources.as_ref() else {
            return 0;
        };
        resource_table::find_resource_id(resources, type_name, entry_name)
            .ok()
            .flatten()
            .and_then(|id| i32::try_from(id).ok())
            .unwrap_or(0)
    }

    fn resolve_resource_value(&self, resource_id: u32) -> Result<Option<ResourceValue>> {
        if let Some(cached) = self
            .caches
            .borrow()
            .resource_values
            .get(&resource_id)
            .cloned()
        {
            return Ok(cached);
        }

        let Some(resources) = self.resources.as_ref() else {
            return Ok(None);
        };
        let config = self.resource_resolution_config();
        let value =
            resource_table::resolve_resource_value_for_config(resources, resource_id, config)?;
        self.caches
            .borrow_mut()
            .resource_values
            .insert(resource_id, value.clone());

        Ok(value)
    }

    fn resolve_resource_file(&self, resource_id: u32) -> Result<Option<ResourceFile>> {
        if let Some(cached) = self
            .caches
            .borrow()
            .resource_files
            .get(&resource_id)
            .cloned()
        {
            return Ok(cached);
        }

        let Some(resources) = self.resources.as_ref() else {
            return Ok(None);
        };
        let file = resource_table::resolve_resource_file_for_config(
            resources,
            resource_id,
            self.resource_resolution_config(),
        )?;
        self.caches
            .borrow_mut()
            .resource_files
            .insert(resource_id, file.clone());

        Ok(file)
    }

    fn load(apk_path: &Path) -> Result<Self> {
        Self::load_with_app_data_dir(apk_path, None)
    }

    fn load_with_app_data_dir(apk_path: &Path, app_data_dir: Option<&Path>) -> Result<Self> {
        Self::load_with_app_data_dir_and_config(
            apk_path,
            app_data_dir,
            None,
            None,
            WinedroidConfig::default(),
        )
    }

    fn load_with_app_data_dir_and_config(
        apk_path: &Path,
        app_data_dir: Option<&Path>,
        app_device_data_dir: Option<&Path>,
        shared_storage_dir: Option<&Path>,
        config: WinedroidConfig,
    ) -> Result<Self> {
        #[cfg(not(all(feature = "jit", not(target_family = "wasm"))))]
        if let Some(flag) = requested_compiled_runtime_flag() {
            return Err(WinedroidError::new(format!(
                "compiled DEX execution requested by `{flag}`, but this build is interpreter-only\nunset `{flag}` or use a native build with the `jit` feature"
            )));
        }
        let manifest_context = {
            let _span = trace::span("runtime", "load manifest context");
            load_apk_manifest_context(apk_path)?
        };
        crate::native_runtime::set_apk_path(apk_path);
        let dex_files = {
            let _span = trace::span("runtime", "load full DEX files");
            load_dex_files(apk_path)?
        };
        trace::event("runtime", format!("loaded {} DEX files", dex_files.len()));
        let resources = {
            let _span = trace::span("runtime", "load resources.arsc");
            load_apk_resources(apk_path)?
        };
        let mut program = Self::with_resource_context_and_config(
            dex_files,
            manifest_context.package_name.clone(),
            manifest_context.application_class_descriptor.clone(),
            Some(apk_path.to_path_buf()),
            app_data_dir.map(Path::to_path_buf),
            resources,
            config,
        );
        #[cfg(test)]
        {
            program.app_device_data_dir = app_device_data_dir.map(Path::to_path_buf);
        }
        program.apply_apk_manifest_context(manifest_context);
        crate::permissions::grant_declared_permissions(&mut program.external_storage_policy);
        program.guest_filesystem = match (
            program.package_name.as_deref(),
            app_data_dir,
            app_device_data_dir,
            shared_storage_dir,
        ) {
            (
                Some(package_name),
                Some(app_data_dir),
                Some(app_device_data_dir),
                Some(shared_storage_dir),
            ) => Some(crate::guest_filesystem::GuestFilesystem::new(
                package_name,
                app_data_dir,
                app_device_data_dir,
                shared_storage_dir,
            )?),
            _ => None,
        };
        {
            let _span = trace::span("runtime", "load persisted shared preferences");
            program.load_persisted_shared_preferences()?;
        }

        Ok(program)
    }

    fn apply_apk_manifest_context(&mut self, context: ApkManifestContext) {
        self.package_name = context.package_name;
        self.application_class_descriptor = context.application_class_descriptor;
        self.activity_themes = context.activity_themes;
        self.application_theme = context.application_theme;
        self.activity_labels = context.activity_labels;
        self.application_label = context.application_label;
        self.target_sdk_version = context.target_sdk_version;
        self.default_private_storage = context.default_private_storage;
        self.external_storage_policy = ExternalStoragePolicy::for_fresh_install(
            context.min_sdk_version,
            context.target_sdk_version,
            context.request_legacy_external_storage,
            context.requested_permissions,
        );
    }

    // cite: art interpreter.cc#Execute
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[inline]
    fn try_jit_execute(
        &self,
        resolved: &ResolvedMethod,
        code: &CachedCodeItem,
        initial_arguments: Option<&[DexValue]>,
        depth: usize,
    ) -> Option<Result<DexExecutionResult>> {
        if !jit_dispatch_enabled() {
            return None;
        }
        match code.jit_state.get() {
            JIT_STATE_UNSUPPORTED => None,
            JIT_STATE_WARMING => {
                let count = code.jit_count.get() + 1;
                code.jit_count.set(count);
                if count < crate::jit::hot_method_threshold() {
                    return None;
                }
                self.compile_and_execute_values(resolved, code, initial_arguments, depth)
            }
            JIT_STATE_COMPILING => {
                if self.jit_cache.borrow().has_ready() {
                    self.drain_background_jit_completions();
                    if code.jit_state.get() == JIT_STATE_COMPILED_OBJ {
                        return self.execute_compiled_object_values(
                            resolved,
                            code,
                            initial_arguments,
                            depth,
                        );
                    }
                }
                None
            }
            JIT_STATE_COMPILED_OBJ => {
                self.execute_compiled_object_values(resolved, code, initial_arguments, depth)
            }
            JIT_STATE_COMPILED_INT => self
                .execute_compiled_integer_values(code, initial_arguments)
                .map(Ok),
            _ => None,
        }
    }

    // cite: art quick_exception_handler.cc#DeoptimizeStackVisitor
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn code_for_inlined_method(
        &self,
        dex_file_index: usize,
        method_index: u32,
        declaring_class_descriptor: &str,
    ) -> Result<Rc<CachedCodeItem>> {
        let mut id = self
            .method_id(dex_file_index, method_index)?
            .as_ref()
            .clone();
        id.class_descriptor = declaring_class_descriptor.to_owned();
        let resolved = self
            .resolve_exact_method(&id)?
            .ok_or_else(|| WinedroidError::new("inlined callee unresolved on deopt"))?;
        self.code_item(&resolved)
    }

    // cite: art interpreter.cc#Execute
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn exec_to_invocation(result: DexExecutionResult) -> DexInvocationResult {
        match result {
            DexExecutionResult::Void => DexInvocationResult::Void,
            DexExecutionResult::Int(value) => {
                DexInvocationResult::RawValue(DexPendingResult::from_value(DexValue::Int(value)))
            }
            DexExecutionResult::Value(value) => {
                DexInvocationResult::RawValue(DexPendingResult::from_value(value))
            }
            DexExecutionResult::Throw(value) => DexInvocationResult::Throw(value),
            DexExecutionResult::Parked(execution) => DexInvocationResult::Parked(execution),
        }
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn frame_window(
        flat: &DexFrame,
        frame: &crate::dex3oat::deopt::ResumePoint,
    ) -> Result<Vec<DexValue>> {
        let base = frame.reg_base as usize;
        flat.read_values_window(base, frame.reg_count as usize)
    }

    // cite: art quick_exception_handler.cc#DeoptimizeStackVisitor
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn resume_deopt_stack(
        &self,
        stack: &[crate::dex3oat::deopt::ResumePoint],
        dex_file_index: usize,
        top_code: &DexCodeItem,
        flat: &DexFrame,
        innermost_result: Option<DexInvocationResult>,
        handler: &mut DexRunInvocationHandler,
    ) -> Result<DexExecutionResult> {
        let saved_class_descriptor = handler.current_class_descriptor.clone();
        let result = (|| {
            let inner_idx = stack
                .len()
                .checked_sub(1)
                .ok_or_else(|| WinedroidError::new("empty deopt stack"))?;
            let mut codes: Vec<Option<Rc<CachedCodeItem>>> = Vec::with_capacity(stack.len());
            let mut class_descriptors: Vec<Rc<str>> = Vec::with_capacity(stack.len());
            for (idx, frame) in stack.iter().enumerate() {
                let class_descriptor = match frame.declaring_class_descriptor.as_ref() {
                    Some(descriptor) => Rc::clone(descriptor),
                    None if idx == 0 => saved_class_descriptor.clone().ok_or_else(|| {
                        WinedroidError::new("outer deopt frame has no declaring class metadata")
                    })?,
                    None => {
                        return Err(WinedroidError::new(
                            "inlined deopt frame has no declaring class metadata",
                        ))
                    }
                };
                codes.push(if idx == 0 {
                    None
                } else {
                    Some(self.code_for_inlined_method(
                        dex_file_index,
                        frame.method_index,
                        &class_descriptor,
                    )?)
                });
                class_descriptors.push(class_descriptor);
            }
            let code_at = |idx: usize| -> &DexCodeItem {
                codes[idx]
                    .as_deref()
                    .map_or(top_code, |cached| &cached.code)
            };

            let inner = &stack[inner_idx];
            handler.current_class_descriptor = Some(Rc::clone(&class_descriptors[inner_idx]));
            let mut result = match innermost_result {
                Some(invocation_result) => dex_interpreter::complete_invocation_from_pc(
                    code_at(inner_idx),
                    dex_file_index,
                    Self::frame_window(flat, inner)?,
                    inner.dex_pc,
                    invocation_result,
                    handler,
                )?,
                None => dex_interpreter::interpret_code_from_pc(
                    code_at(inner_idx),
                    dex_file_index,
                    Self::frame_window(flat, inner)?,
                    inner.dex_pc,
                    handler,
                )?,
            };
            for idx in (0..inner_idx).rev() {
                handler.current_class_descriptor = Some(Rc::clone(&class_descriptors[idx]));
                result = dex_interpreter::complete_invocation_from_pc(
                    code_at(idx),
                    dex_file_index,
                    Self::frame_window(flat, &stack[idx])?,
                    stack[idx].dex_pc,
                    Self::exec_to_invocation(result),
                    handler,
                )?;
            }
            Ok(result)
        })();
        handler.current_class_descriptor = saved_class_descriptor;
        result
    }

    // cite: art interpreter.cc#Execute
    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[inline(always)]
    fn try_jit_execute_from_frame(
        &self,
        resolved: &ResolvedMethod,
        code: &CachedCodeItem,
        invocation: &DexInvocationFrame<'_>,
        depth: usize,
    ) -> Option<Result<DexExecutionResult>> {
        match code.jit_state.get() {
            JIT_STATE_UNSUPPORTED => None,
            JIT_STATE_WARMING => {
                let count = code.jit_count.get() + 1;
                code.jit_count.set(count);
                if count < crate::jit::hot_method_threshold() {
                    return None;
                }
                self.compile_and_execute_from_frame(resolved, code, invocation, depth)
            }
            JIT_STATE_COMPILING => {
                if self.jit_cache.borrow().has_ready() {
                    self.drain_background_jit_completions();
                    if code.jit_state.get() == JIT_STATE_COMPILED_OBJ {
                        return self
                            .execute_compiled_object_from_frame(resolved, code, invocation, depth);
                    }
                }
                None
            }
            JIT_STATE_COMPILED_OBJ => {
                self.execute_compiled_object_from_frame(resolved, code, invocation, depth)
            }
            JIT_STATE_COMPILED_INT => self
                .execute_compiled_integer_from_frame(code, invocation)
                .map(Ok),
            _ => None,
        }
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[cold]
    #[inline(never)]
    fn drain_background_jit_completions(&self) {
        let ready = self
            .jit_cache
            .borrow_mut()
            .drain_ready(Self::object_method_abi());
        if ready.is_empty() {
            return;
        }
        let caches = self.caches.borrow();
        for ((dex_file_index, code_offset), result) in ready {
            let key = CodeItemKey {
                dex_file_index,
                code_offset,
            };
            let Some(code) = caches.code_items.get(&key) else {
                continue;
            };
            match result {
                Some((compiled, meta)) => {
                    *code.jit_obj.borrow_mut() = Some((compiled, meta));
                    code.jit_state.set(JIT_STATE_COMPILED_OBJ);
                }
                None => {
                    code.jit_state.set(JIT_STATE_UNSUPPORTED);
                }
            }
        }
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn build_object_ops_for_code(
        &self,
        resolved: &ResolvedMethod,
        code: &DexCodeItem,
    ) -> Option<(Vec<crate::jit::ObjectOp>, crate::jit::CompiledMeta)> {
        let dex3oat = if jit_dex3oat_graph_enabled() {
            dex3oat_bridge::Dex3oatBridge::new(self, resolved.dex_file_index)
                .object_ops_graph(resolved, code)
        } else if jit_dex3oat_jit_enabled() {
            dex3oat_bridge::Dex3oatBridge::new(self, resolved.dex_file_index)
                .object_ops(resolved, code)
        } else {
            None
        };
        dex3oat.or_else(|| crate::jit::decode_object_subset_with_meta(&code.instructions))
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn submit_object_for_code(&self, resolved: &ResolvedMethod, code: &DexCodeItem) -> bool {
        let first_param_reg = code.registers_size.saturating_sub(code.ins_size);
        let Some((ops, meta)) = self.build_object_ops_for_code(resolved, code) else {
            return false;
        };
        self.jit_cache.borrow_mut().submit_object_ops_async(
            resolved.dex_file_index,
            resolved.encoded_method.code_offset,
            first_param_reg,
            ops,
            meta,
        )
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[cold]
    #[inline(never)]
    fn compile_and_execute_from_frame(
        &self,
        resolved: &ResolvedMethod,
        code: &CachedCodeItem,
        invocation: &DexInvocationFrame<'_>,
        depth: usize,
    ) -> Option<Result<DexExecutionResult>> {
        if self.jit_cache.borrow().has_ready() {
            self.drain_background_jit_completions();
        }
        let all_int_args = invocation.argument_count() == code.ins_size as usize
            && (0..usize::from(code.ins_size))
                .all(|index| invocation.read_int_argument(index).is_some());
        if all_int_args {
            if let Some(compiled) = self.jit_cache.borrow_mut().compile_integer_now(
                resolved.dex_file_index,
                resolved.encoded_method.code_offset,
                &code.instructions,
                code.registers_size,
            ) {
                code.jit_int.set(Some(compiled));
                code.jit_state.set(JIT_STATE_COMPILED_INT);
                return self
                    .execute_compiled_integer_from_frame(code, invocation)
                    .map(Ok);
            }
        }
        if jit_sync_enabled() || jit_cgdiff_enabled() {
            if let Some((compiled, meta)) = self.compile_object_for_code(resolved, code) {
                *code.jit_obj.borrow_mut() = Some((compiled, meta));
                code.jit_state.set(JIT_STATE_COMPILED_OBJ);
                return self.execute_compiled_object_from_frame(resolved, code, invocation, depth);
            }
            code.jit_state.set(JIT_STATE_UNSUPPORTED);
            return None;
        }
        if self.submit_object_for_code(resolved, code) {
            code.jit_state.set(JIT_STATE_COMPILING);
        } else {
            code.jit_state.set(JIT_STATE_UNSUPPORTED);
        }
        None
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[cold]
    #[inline(never)]
    fn compile_and_execute_values(
        &self,
        resolved: &ResolvedMethod,
        code: &CachedCodeItem,
        initial_arguments: Option<&[DexValue]>,
        depth: usize,
    ) -> Option<Result<DexExecutionResult>> {
        if self.jit_cache.borrow().has_ready() {
            self.drain_background_jit_completions();
        }
        let all_int_args = match initial_arguments {
            Some(arguments) => {
                arguments.len() == code.ins_size as usize
                    && arguments
                        .iter()
                        .all(|value| matches!(value, DexValue::Int(_)))
            }
            None => code.ins_size == 0,
        };
        if all_int_args {
            if let Some(compiled) = self.jit_cache.borrow_mut().compile_integer_now(
                resolved.dex_file_index,
                resolved.encoded_method.code_offset,
                &code.instructions,
                code.registers_size,
            ) {
                code.jit_int.set(Some(compiled));
                code.jit_state.set(JIT_STATE_COMPILED_INT);
                return self
                    .execute_compiled_integer_values(code, initial_arguments)
                    .map(Ok);
            }
        }
        if crate::trace::enabled("dex3oat") {
            dex3oat_bridge::probe_coverage(self, resolved, code, initial_arguments);
        }
        if jit_sync_enabled() || jit_cgdiff_enabled() {
            if let Some((compiled, meta)) = self.compile_object_for_code(resolved, code) {
                *code.jit_obj.borrow_mut() = Some((compiled, meta));
                code.jit_state.set(JIT_STATE_COMPILED_OBJ);
                return self.execute_compiled_object_values(
                    resolved,
                    code,
                    initial_arguments,
                    depth,
                );
            }
            code.jit_state.set(JIT_STATE_UNSUPPORTED);
            return None;
        }
        if self.submit_object_for_code(resolved, code) {
            code.jit_state.set(JIT_STATE_COMPILING);
        } else {
            code.jit_state.set(JIT_STATE_UNSUPPORTED);
        }
        None
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn execute_compiled_integer_from_frame(
        &self,
        code: &CachedCodeItem,
        invocation: &DexInvocationFrame<'_>,
    ) -> Option<DexExecutionResult> {
        let compiled = code.jit_int.get()?;
        if invocation.argument_count() != code.ins_size as usize {
            return None;
        }
        let register_count = code.registers_size;
        let first_parameter = register_count.checked_sub(code.ins_size)?;
        let mut stack_regs = [0i32; 32];
        let mut heap_regs = Vec::new();
        let registers: &mut [i32] = if usize::from(register_count) <= stack_regs.len() {
            &mut stack_regs[..usize::from(register_count)]
        } else {
            heap_regs.resize(usize::from(register_count), 0);
            &mut heap_regs
        };
        for index in 0..usize::from(code.ins_size) {
            registers[usize::from(first_parameter) + index] =
                invocation.read_int_argument(index)?;
        }
        Some(DexExecutionResult::Int(compiled.call(registers)))
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn execute_compiled_integer_values(
        &self,
        code: &CachedCodeItem,
        initial_arguments: Option<&[DexValue]>,
    ) -> Option<DexExecutionResult> {
        let compiled = code.jit_int.get()?;
        let register_count = code.registers_size;
        let mut registers = vec![0i32; register_count as usize];
        if let Some(arguments) = initial_arguments {
            if arguments.len() != code.ins_size as usize {
                return None;
            }
            let first_parameter = register_count.checked_sub(code.ins_size)?;
            for (index, value) in arguments.iter().enumerate() {
                let DexValue::Int(int_value) = value else {
                    return None;
                };
                registers[first_parameter as usize + index] = *int_value;
            }
        } else if code.ins_size != 0 {
            return None;
        }
        Some(DexExecutionResult::Int(compiled.call(&registers)))
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn object_method_abi() -> crate::jit::ObjectMethodAbi {
        crate::jit::ObjectMethodAbi {
            get_int: jit_rt_get_int,
            set_int: jit_rt_set_int,
            get_long: jit_rt_get_long,
            set_long: jit_rt_set_long,
            get_float_bits: jit_rt_get_float_bits,
            set_float_bits: jit_rt_set_float_bits,
            iget_int: jit_rt_iget_int,
            aget: jit_rt_aget,
            aget_wide: jit_rt_aget_wide,
            move_reg: jit_rt_move,
            iget_object: jit_rt_iget_object,
            iget_long: jit_rt_iget_long,
            array_length: jit_rt_array_length,
            aput: jit_rt_aput,
            check_cast: jit_rt_check_cast,
            iput_field: jit_rt_iput_field,
            sget_int: jit_rt_sget_int,
            sget_object: jit_rt_sget_object,
            sget_long: jit_rt_sget_long,
            invoke: jit_rt_invoke,
            move_result: jit_rt_move_result,
            return_int: jit_rt_return_int,
            return_void: jit_rt_return_void,
            return_object: jit_rt_return_object,
            new_instance: jit_rt_new_instance,
            new_array: jit_rt_new_array,
            const_string: jit_rt_const_string,
            const_class: jit_rt_const_class,
            instance_of: jit_rt_instance_of,
            bail: jit_rt_bail,
            direct_finish: jit_rt_direct_finish,
            take_direct_return: jit_rt_take_direct_return,
        }
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn compile_object_for_code(
        &self,
        resolved: &ResolvedMethod,
        code: &DexCodeItem,
    ) -> Option<(crate::jit::CompiledObjectFn, Rc<crate::jit::CompiledMeta>)> {
        let abi = Self::object_method_abi();
        let first_param_reg = code.registers_size.saturating_sub(code.ins_size);
        let (ops, meta) = self.build_object_ops_for_code(resolved, code)?;
        self.jit_cache.borrow_mut().compile_object_ops_now(
            resolved.dex_file_index,
            resolved.encoded_method.code_offset,
            first_param_reg,
            abi,
            ops,
            meta,
        )
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn execute_compiled_object_from_frame(
        &self,
        resolved: &ResolvedMethod,
        code: &CachedCodeItem,
        invocation: &DexInvocationFrame<'_>,
        depth: usize,
    ) -> Option<Result<DexExecutionResult>> {
        if invocation.argument_count() != code.ins_size as usize {
            return None;
        }
        let (compiled, meta) = code
            .jit_obj
            .borrow()
            .as_ref()
            .map(|(c, m)| (*c, Rc::clone(m)))?;
        let register_count = meta.register_count.max(code.registers_size);
        let frame = match DexFrame::new_zeroed_from_invocation(code, invocation, register_count) {
            Ok(frame) => frame,
            Err(error) => return Some(Err(error)),
        };
        self.run_compiled_object_frame(resolved, code, frame, compiled, meta, depth, None)
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    fn execute_compiled_object_values(
        &self,
        resolved: &ResolvedMethod,
        code: &CachedCodeItem,
        initial_arguments: Option<&[DexValue]>,
        depth: usize,
    ) -> Option<Result<DexExecutionResult>> {
        match initial_arguments {
            Some(arguments) => {
                if arguments.len() != code.ins_size as usize {
                    return None;
                }
            }
            None => {
                if code.ins_size != 0 {
                    return None;
                }
            }
        }

        let (compiled, meta) = code
            .jit_obj
            .borrow()
            .as_ref()
            .map(|(c, m)| (*c, Rc::clone(m)))?;

        let cgdiff_expected = if jit_cgdiff_enabled() {
            let bridge = dex3oat_bridge::Dex3oatBridge::new(self, resolved.dex_file_index);
            match bridge.object_ops(resolved, code) {
                Some((ops, _))
                    if ops.iter().all(|op| {
                        !matches!(
                            op,
                            crate::jit::ObjectOp::Invoke { .. }
                                | crate::jit::ObjectOp::IputField { .. }
                                | crate::jit::ObjectOp::IputInt { .. }
                                | crate::jit::ObjectOp::ArraySet { .. }
                                | crate::jit::ObjectOp::ArraySetInt { .. }
                                | crate::jit::ObjectOp::ArraySetLong { .. }
                                | crate::jit::ObjectOp::ArraySetObject { .. }
                        )
                    }) =>
                {
                    let mut cg_handler = DexRunInvocationHandler {
                        program: self,
                        current_dex_file_index: resolved.dex_file_index,
                        current_class_descriptor: Some(Rc::from(
                            resolved.class_descriptor.as_str(),
                        )),
                        depth,
                    };
                    dex_interpreter::interpret_code_with_initial_arguments_in_context(
                        code,
                        initial_arguments,
                        &mut cg_handler,
                        depth,
                    )
                    .ok()
                }
                _ => None,
            }
        } else {
            None
        };

        let register_count = meta.register_count.max(code.registers_size);
        let mut frame = DexFrame::new_zeroed(register_count);
        if let Some(arguments) = initial_arguments {
            let Some(first_parameter) = code.registers_size.checked_sub(code.ins_size) else {
                return Some(Err(WinedroidError::new(format!(
                    "DEX code item has {} input register(s) but only {} total register(s)",
                    code.ins_size, code.registers_size
                ))));
            };
            for (index, value) in arguments.iter().enumerate() {
                let register = first_parameter + index as u16;
                if let Err(error) = frame.set_register_from_value(register, value) {
                    return Some(Err(error));
                }
            }
        }

        self.run_compiled_object_frame(
            resolved,
            code,
            frame,
            compiled,
            meta,
            depth,
            cgdiff_expected,
        )
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[allow(clippy::too_many_arguments)]
    fn run_compiled_object_frame(
        &self,
        resolved: &ResolvedMethod,
        code: &DexCodeItem,
        mut frame: DexFrame,
        compiled: crate::jit::CompiledObjectFn,
        meta: Rc<crate::jit::CompiledMeta>,
        depth: usize,
        cgdiff_expected: Option<DexExecutionResult>,
    ) -> Option<Result<DexExecutionResult>> {
        let mut handler = DexRunInvocationHandler {
            program: self,
            current_dex_file_index: resolved.dex_file_index,
            current_class_descriptor: Some(Rc::from(resolved.class_descriptor.as_str())),
            depth,
        };
        let heap_ptr = self.jit_heap_view_ptr();
        let field_caches_ptr = meta.field_caches_ptr();
        let invoke_caches_ptr = meta.invoke_caches_ptr();
        let (tags_ptr, words_ptr) = frame.raw_parts_mut();
        let mut env = JitObjectEnv {
            invoked: 0,
            is_direct: 0,
            direct_depth: 0,
            _pad: 0,
            frame: &mut frame,
            handler: &mut handler,
            invokes: &meta.invokes,
            invoke_caches: &meta.invoke_caches,
            invoke_targets: &meta.invoke_targets,
            field_caches: &meta.field_caches,
            outcome: None,
            last_result: None,
            resume_pc: None,
            stop_result: None,
            stop_pc: 0,
            hard_error: None,
            direct_boxed_return: None,
            direct_stop_result: None,
        };
        let status = unsafe {
            compiled.call_direct(
                &mut env as *mut JitObjectEnv as *mut std::ffi::c_void,
                tags_ptr,
                words_ptr,
                heap_ptr,
                field_caches_ptr,
                invoke_caches_ptr,
            )
        };
        let JitObjectEnv {
            outcome,
            resume_pc,
            stop_result,
            stop_pc,
            hard_error,
            invoked,
            ..
        } = env;
        self.finish_compiled_object_frame(
            resolved,
            code,
            &frame,
            &meta,
            &mut handler,
            status,
            outcome,
            resume_pc,
            stop_result,
            stop_pc,
            hard_error,
            invoked != 0,
            cgdiff_expected,
        )
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[inline]
    fn jit_heap_view_ptr(&self) -> *const JitHeapView {
        self.jit_heap_view.get() as *const JitHeapView
    }

    #[cfg(all(feature = "jit", not(target_family = "wasm")))]
    #[allow(clippy::too_many_arguments)]
    fn finish_compiled_object_frame(
        &self,
        resolved: &ResolvedMethod,
        code: &DexCodeItem,
        frame: &DexFrame,
        meta: &crate::jit::CompiledMeta,
        handler: &mut DexRunInvocationHandler<'_>,
        status: i32,
        outcome: Option<DexExecutionResult>,
        resume_pc: Option<u32>,
        stop_result: Option<DexInvocationResult>,
        stop_pc: u32,
        hard_error: Option<WinedroidError>,
        invoked: bool,
        cgdiff_expected: Option<DexExecutionResult>,
    ) -> Option<Result<DexExecutionResult>> {
        if let Some(error) = hard_error {
            return Some(Err(error));
        }
        let fast_outcome = if status == crate::jit::JIT_STATUS_RETURN_VOID {
            Some(DexExecutionResult::Void)
        } else if (status >> 16) == crate::jit::JIT_STATUS_RETURN_PRIM_TAG {
            frame.read_return_primitive((status & 0xffff) as u16)
        } else if (status >> 16) == crate::jit::JIT_STATUS_RETURN_OBJ_TAG {
            let value = frame
                .read_value((status & 0xffff) as u16)
                .unwrap_or(DexValue::Null);
            Some(DexExecutionResult::Value(value))
        } else {
            None
        };
        if let Some(actual) = fast_outcome {
            if let Some(expected) = &cgdiff_expected {
                if expected != &actual {
                    trace::event(
                        "cgdiff",
                        format!(
                            "MISMATCH {} expected={expected:?} got={actual:?}",
                            resolved.method.display_signature()
                        ),
                    );
                }
            }
            return Some(Ok(actual));
        }
        match status {
            0 => {
                if let (Some(expected), Some(actual)) = (&cgdiff_expected, &outcome) {
                    if expected != actual {
                        trace::event(
                            "cgdiff",
                            format!(
                                "MISMATCH {} expected={expected:?} got={actual:?}",
                                resolved.method.display_signature()
                            ),
                        );
                    }
                }
                outcome.map(Ok)
            }
            1 => {
                let resume_pc = resume_pc?;
                if resume_pc == 0 && !invoked {
                    return None;
                }
                trace::count("jit", "object method interpreter resumes", 1);
                match meta.deopt.get(&resume_pc).filter(|s| s.len() > 1) {
                    Some(stack) => Some(self.resume_deopt_stack(
                        stack,
                        resolved.dex_file_index,
                        code,
                        frame,
                        None,
                        handler,
                    )),
                    None => {
                        let pc = meta
                            .deopt
                            .get(&resume_pc)
                            .and_then(|s| s.first())
                            .map(|r| r.dex_pc)
                            .unwrap_or(resume_pc as usize);
                        let registers =
                            match frame.read_values_window(0, code.registers_size as usize) {
                                Ok(registers) => registers,
                                Err(error) => return Some(Err(error)),
                            };
                        Some(dex_interpreter::interpret_code_from_pc(
                            code,
                            resolved.dex_file_index,
                            registers,
                            pc,
                            handler,
                        ))
                    }
                }
            }
            3 => match stop_result {
                Some(DexInvocationResult::Parked(mut execution)) => {
                    match meta.deopt.get(&stop_pc).filter(|s| s.len() > 1) {
                        Some(stack) => {
                            for idx in (0..stack.len()).rev() {
                                let frame_class_descriptor =
                                    match stack[idx].declaring_class_descriptor.as_deref() {
                                        Some(descriptor) => descriptor.to_owned(),
                                        None if idx == 0 => resolved.class_descriptor.clone(),
                                        None => return Some(Err(WinedroidError::new(
                                            "parked deopt frame has no declaring class metadata",
                                        ))),
                                    };
                                let resolved_code = if idx == 0 {
                                    None
                                } else {
                                    match self.code_for_inlined_method(
                                        resolved.dex_file_index,
                                        stack[idx].method_index,
                                        &frame_class_descriptor,
                                    ) {
                                        Ok(code) => Some(code),
                                        Err(error) => return Some(Err(error)),
                                    }
                                };
                                let frame_code: &DexCodeItem =
                                    resolved_code.as_deref().map_or(code, |cached| &cached.code);
                                dex_interpreter::park_caller_from_registers(
                                    &mut execution,
                                    resolved.dex_file_index,
                                    Some(&frame_class_descriptor),
                                    frame_code,
                                    match Self::frame_window(frame, &stack[idx]) {
                                        Ok(registers) => registers,
                                        Err(error) => return Some(Err(error)),
                                    },
                                    stack[idx].dex_pc,
                                );
                            }
                        }
                        None => {
                            let pc = meta
                                .deopt
                                .get(&stop_pc)
                                .and_then(|s| s.first())
                                .map(|r| r.dex_pc)
                                .unwrap_or(stop_pc as usize);
                            let registers =
                                match frame.read_values_window(0, code.registers_size as usize) {
                                    Ok(registers) => registers,
                                    Err(error) => return Some(Err(error)),
                                };
                            dex_interpreter::park_caller_from_registers(
                                &mut execution,
                                resolved.dex_file_index,
                                Some(&resolved.class_descriptor),
                                code,
                                registers,
                                pc,
                            );
                        }
                    }
                    Some(Ok(DexExecutionResult::Parked(execution)))
                }
                Some(other) => {
                    trace::count("jit", "object method invoke stops", 1);
                    match meta.deopt.get(&stop_pc).filter(|s| s.len() > 1) {
                        Some(stack) => Some(self.resume_deopt_stack(
                            stack,
                            resolved.dex_file_index,
                            code,
                            frame,
                            Some(other),
                            handler,
                        )),
                        None => {
                            let pc = meta
                                .deopt
                                .get(&stop_pc)
                                .and_then(|s| s.first())
                                .map(|r| r.dex_pc)
                                .unwrap_or(stop_pc as usize);
                            let registers =
                                match frame.read_values_window(0, code.registers_size as usize) {
                                    Ok(registers) => registers,
                                    Err(error) => return Some(Err(error)),
                                };
                            Some(dex_interpreter::complete_invocation_from_pc(
                                code,
                                resolved.dex_file_index,
                                registers,
                                pc,
                                other,
                                handler,
                            ))
                        }
                    }
                }
                None => Some(Err(WinedroidError::new(
                    "JIT invoke stop without a stop result",
                ))),
            },
            _ => {
                if invoked {
                    return Some(Err(WinedroidError::new(format!(
                        "JIT compiled method returned unknown status {status} after an invoke"
                    ))));
                }
                None
            }
        }
    }

    #[inline]
    fn enter_object_class_scope(&self) -> crate::dex_interpreter::ObjectClassScope {
        crate::dex_interpreter::ObjectClassScope::enter(self.object_class_view.get())
    }

    fn execute_method(
        &self,
        apk_path: Option<&Path>,
        resolved: &ResolvedMethod,
        initial_arguments: Option<&[DexValue]>,
        depth: usize,
    ) -> Result<DexExecutionResult> {
        let _object_class_scope = self.enter_object_class_scope();
        let method_started_at = trace::enabled("perf").then(Instant::now);
        let _method_stat = trace::stat_span("perf", "dex execute_method wall");
        trace::count("perf", "dex execute_method calls", 1);
        record_method_count_histogram(resolved);
        if depth > MAX_INVOCATION_DEPTH {
            return Err(WinedroidError::new(format!(
                "DEX invocation depth exceeded {MAX_INVOCATION_DEPTH}"
            )));
        }

        if resolved.encoded_method.code_offset == 0 {
            if let Some(result) = self.invoke_native_method(resolved, initial_arguments) {
                trace_method_result(depth, resolved, &result);
                return Ok(result);
            }
            if let Some(result) = self.invoke_builtin_method(&resolved.method, None) {
                trace_method_result(depth, resolved, &result);
                return Ok(result);
            }

            return self.missing_code_method(&resolved.method);
        }

        let _call_frame_guard =
            push_dex_call_frame(&resolved.class_descriptor, &resolved.method.name);
        let code = self.code_item(resolved)?;

        if let Some(apk_path) = apk_path {
            print_dex_run_summary(apk_path, resolved, &code);
        }

        let mut invocation_handler = DexRunInvocationHandler {
            program: self,
            current_dex_file_index: resolved.dex_file_index,
            current_class_descriptor: Some(Rc::from(resolved.class_descriptor.as_str())),
            depth,
        };

        let entrypoint_arguments = if initial_arguments.is_none() && depth == 0 {
            self.entrypoint_initial_arguments(resolved, &code)
        } else {
            None
        };
        let effective_initial_arguments = initial_arguments.or(entrypoint_arguments.as_deref());

        #[cfg(all(feature = "jit", not(target_family = "wasm")))]
        if let Some(result) =
            self.try_jit_execute(resolved, &code, effective_initial_arguments, depth)
        {
            let result = result.map_err(|error| method_execution_error(resolved, error));
            if let Ok(result) = &result {
                trace_method_result(depth, resolved, result);
            }
            return result;
        }

        let _method_time_scope =
            method_wall_histogram_enabled().then(|| MethodTimeScope::enter(resolved));
        let result = {
            let _span = trace::stat_span("perf", "dex interpret code");
            dex_interpreter::interpret_code_with_initial_arguments_in_context(
                &code,
                effective_initial_arguments,
                &mut invocation_handler,
                resolved.dex_file_index,
            )
            .map_err(|error| method_execution_error(resolved, error))
        };
        let elapsed = method_started_at.map(|started| started.elapsed());
        if let Some(elapsed) = elapsed {
            if elapsed >= Duration::from_millis(100) {
                trace::event(
                    "perf",
                    format!(
                        "slow interpreted method class={} method={} depth={} took {:.2}ms",
                        resolved.class_descriptor,
                        resolved.method.display_signature(),
                        depth,
                        elapsed.as_secs_f64() * 1000.0
                    ),
                );
            }
        }

        if let Ok(result) = &result {
            trace_method_result(depth, resolved, result);
        }

        result
    }

    fn execute_method_from_invocation_frame(
        &self,
        resolved: &ResolvedMethod,
        invocation: &DexInvocationFrame<'_>,
        depth: usize,
    ) -> Result<DexExecutionResult> {
        if !method_execution_observers_enabled() {
            return self.execute_method_from_invocation_frame_plain(resolved, invocation, depth);
        }

        let method_started_at = trace::enabled("perf").then(Instant::now);
        let _method_stat = trace::stat_span("perf", "dex execute_method wall");
        trace::count("perf", "dex execute_method calls", 1);
        record_method_count_histogram(resolved);
        let _method_time_scope =
            method_wall_histogram_enabled().then(|| MethodTimeScope::enter(resolved));
        let result = self.execute_method_from_invocation_frame_plain(resolved, invocation, depth);
        let elapsed = method_started_at.map(|started| started.elapsed());
        if let Some(elapsed) = elapsed {
            if elapsed >= Duration::from_millis(100) {
                trace::event(
                    "perf",
                    format!(
                        "slow interpreted method class={} method={} depth={} took {:.2}ms",
                        resolved.class_descriptor,
                        resolved.method.display_signature(),
                        depth,
                        elapsed.as_secs_f64() * 1000.0
                    ),
                );
            }
        }

        if let Ok(result) = &result {
            trace_method_result(depth, resolved, result);
        }

        result
    }

    fn execute_method_from_invocation_frame_plain(
        &self,
        resolved: &ResolvedMethod,
        invocation: &DexInvocationFrame<'_>,
        depth: usize,
    ) -> Result<DexExecutionResult> {
        if depth > MAX_INVOCATION_DEPTH {
            return Err(WinedroidError::new(format!(
                "DEX invocation depth exceeded {MAX_INVOCATION_DEPTH}"
            )));
        }
        if resolved.encoded_method.code_offset == 0 {
            return self.missing_code_method(&resolved.method);
        }

        let _call_frame_guard =
            push_dex_call_frame(&resolved.class_descriptor, &resolved.method.name);
        let code = self.code_item(resolved)?;
        #[cfg(all(feature = "jit", not(target_family = "wasm")))]
        if jit_dispatch_enabled() {
            if let Some(result) =
                self.try_jit_execute_from_frame(resolved, &code, invocation, depth)
            {
                return result.map_err(|error| method_execution_error(resolved, error));
            }
        }
        let frame = dex_interpreter::frame_from_invocation_arguments(&code, invocation)?;
        let mut invocation_handler = DexRunInvocationHandler {
            program: self,
            current_dex_file_index: resolved.dex_file_index,
            current_class_descriptor: Some(Rc::from(resolved.class_descriptor.as_str())),
            depth,
        };
        dex_interpreter::interpret_code_with_frame_in_context(
            &code,
            frame,
            &mut invocation_handler,
            resolved.dex_file_index,
        )
        .map_err(|error| method_execution_error(resolved, error))
    }

    pub(crate) fn bootstrap_process_name(&self) -> String {
        self.package_name
            .clone()
            .unwrap_or_else(|| BOOTSTRAP_PROCESS_NAME.to_owned())
    }

    pub(crate) fn application_value(&self) -> DexValue {
        if let Some(application) = self
            .runtime
            .borrow()
            .framework
            .app
            .application_instance
            .clone()
        {
            return application;
        }

        let descriptor = self
            .application_class_descriptor
            .as_deref()
            .unwrap_or("Landroid/app/Application;");

        DexValue::Reference(std::rc::Rc::from(format!("{descriptor}.bootstrap")))
    }

    pub(crate) fn active_context_value(&self) -> DexValue {
        if let Some(activity) = self.active_activity_receiver() {
            return activity;
        }

        if let Some(application) = self
            .runtime
            .borrow()
            .framework
            .app
            .application_instance
            .clone()
        {
            return application;
        }

        DexValue::Reference(std::rc::Rc::from("Landroid/content/Context;.bootstrap"))
    }

    fn ensure_application_initialized(&self, depth: usize) -> Result<()> {
        if self
            .runtime
            .borrow()
            .framework
            .app
            .application_instance
            .is_some()
        {
            return Ok(());
        }

        let Some(class_descriptor) = self.application_class_descriptor.clone() else {
            return Ok(());
        };

        let application = self.allocate_object(class_descriptor.clone());
        self.runtime.borrow_mut().framework.app.application_instance = Some(application.clone());

        self.execute_optional_void_method(
            &class_descriptor,
            "<init>",
            &[application.clone()],
            depth + 1,
        )?;
        self.execute_optional_void_method(&class_descriptor, "onCreate", &[application], depth + 1)
    }

    fn execute_optional_void_method(
        &self,
        class_descriptor: &str,
        method_name: &str,
        arguments: &[DexValue],
        depth: usize,
    ) -> Result<()> {
        let method = DexMethodId {
            class_descriptor: class_descriptor.to_owned(),
            name: method_name.to_owned(),
            proto: crate::dex::DexProto {
                shorty: "V".to_owned(),
                return_type: "V".to_owned(),
                parameters: Vec::new(),
            },
        };
        let Some(resolved) = self.resolve_exact_method(&method)? else {
            return Ok(());
        };
        let result = self.execute_method(None, &resolved, Some(arguments), depth)?;

        match &result {
            DexExecutionResult::Void => return Ok(()),
            DexExecutionResult::Parked(execution) => {
                self.discard_parked_execution(execution);
            }
            DexExecutionResult::Int(_)
            | DexExecutionResult::Value(_)
            | DexExecutionResult::Throw(_) => {}
        }

        Err(WinedroidError::new(format!(
            "Application method returned a value\nclass: {class_descriptor}\nmethod: {}\nresult: {result}",
            resolved.method.display_signature()
        )))
    }

    fn dispatch_pending_main_loop(&self, width: u32, height: u32, depth: usize) -> Result<usize> {
        Ok(self
            .dispatch_pending_main_loop_with_budget(
                width,
                height,
                depth,
                MAX_UI_THREAD_PUMP_PASSES,
                None,
            )?
            .dispatched)
    }

    fn dispatch_pending_main_loop_with_budget(
        &self,
        width: u32,
        height: u32,
        depth: usize,
        max_passes: usize,
        max_work_items_per_pass: Option<usize>,
    ) -> Result<MainLoopDispatchResult> {
        // cite: frameworks-base ActivityThread.java#main
        self.with_current_guest_thread(main_guest_thread_reference(), || {
            self.dispatch_pending_main_loop_as_main_thread(
                width,
                height,
                depth,
                max_passes,
                max_work_items_per_pass,
            )
        })
    }

    fn dispatch_pending_main_loop_as_main_thread(
        &self,
        width: u32,
        height: u32,
        depth: usize,
        max_passes: usize,
        max_work_items_per_pass: Option<usize>,
    ) -> Result<MainLoopDispatchResult> {
        let mut dispatched = 0usize;
        let mut dispatched_frame_batch = false;
        let mut work_budget_exhausted = false;

        for pass in 0..max_passes {
            let engine_events = self.pump_web_engine_events(depth + 1)?;
            let surface_frames = self.pump_native_surface_frames();
            let platform_callbacks = crate::native_runtime::with_active_program(self, || {
                let polled = crate::native_runtime::pump_current_looper(1);
                let drained = crate::native_runtime::drain_pending_java_calls(self);
                polled + drained
            });
            let vsync_ticks = if crate::native_runtime::choreographer_pending() {
                crate::native_runtime::pump_choreographer(
                    crate::native_runtime::choreographer::monotonic_nanos(),
                )
            } else {
                0
            };
            dispatched += engine_events + surface_frames + platform_callbacks + vsync_ticks;
            let work = self
                .runtime
                .borrow_mut()
                .take_main_thread_work_with_limit(!dispatched_frame_batch, max_work_items_per_pass);
            let work_items = work.tasks.len()
                + work.handler_posts.len()
                + work.choreographer_callbacks.len()
                + work.frame_callbacks.len()
                + work.thread_resumes.len();
            let has_frame_callbacks =
                !work.choreographer_callbacks.is_empty() || !work.frame_callbacks.is_empty();
            let traversal_pending = self.runtime.borrow().has_dispatchable_traversal_request();

            if work.tasks.is_empty()
                && work.handler_posts.is_empty()
                && work.choreographer_callbacks.is_empty()
                && work.frame_callbacks.is_empty()
                && work.thread_resumes.is_empty()
                && !traversal_pending
            {
                if engine_events > 0
                    || surface_frames > 0
                    || platform_callbacks > 0
                    || vsync_ticks > 0
                {
                    continue;
                }
                let frame_interval_millis_ceil = self.runtime.borrow().frame_interval_millis_ceil();
                let advanced_to_timed_event = self
                    .runtime
                    .borrow_mut()
                    .advance_main_thread_uptime_to_next_timed_event(frame_interval_millis_ceil);
                if advanced_to_timed_event {
                    self.runtime.borrow_mut().resume_expired_parked_threads();
                    trace::event(
                        "runtime",
                        format!("main loop pass {pass} advanced uptime to the next timed event"),
                    );
                    continue;
                }

                trace::event(
                    "runtime",
                    format!("main loop pass {pass} stopped with no pending main-thread work"),
                );
                break;
            }

            trace::event(
                "runtime",
                format!(
                    "main loop pass {pass} tasks={} handler_posts={} frame_callbacks={} thread_resumes={} traversal_pending={}",
                    work.tasks.len(),
                    work.handler_posts.len(),
                    work.choreographer_callbacks.len() + work.frame_callbacks.len(),
                    work.thread_resumes.len(),
                    traversal_pending
                ),
            );

            for task in work.tasks {
                trace::event(
                    "runtime",
                    format!("main loop pass {pass} dispatch task {task:?}"),
                );
                {
                    let _span = trace::span("runtime", "dispatch main-thread task");
                    self.dispatch_main_thread_task(task, depth + 1)?;
                }
                dispatched += 1;
            }

            for post in work.handler_posts {
                trace::event(
                    "runtime",
                    format!(
                        "main loop pass {pass} dispatch Handler.post handler={} runnable={} delay_ms={} due_time_ms={}",
                        post.handler_key, post.runnable, post.delay_millis, post.due_time_millis
                    ),
                );
                {
                    let _span = trace::span("runtime", "dispatch Handler.post callback");
                    self.dispatch_runnable(&post.runnable, "Handler.post", depth + 1)?;
                }
                dispatched += 1;
            }

            if has_frame_callbacks {
                let frame_time_nanos = {
                    let mut runtime = self.runtime.borrow_mut();
                    let frame_time_nanos = runtime.take_frame_time_nanos();
                    runtime.advance_main_thread_uptime_to_frame(frame_time_nanos);
                    frame_time_nanos
                };
                for callback in work.choreographer_callbacks {
                    trace::event(
                        "runtime",
                        format!(
                            "main loop pass {pass} dispatch Choreographer callback type={} action={} frame_time_nanos={frame_time_nanos}",
                            callback.callback_type, callback.action
                        ),
                    );
                    {
                        let method_metric_start = crate::method_metrics::start_timing();
                        let _span =
                            trace::span("runtime", "dispatch Choreographer runnable callback");
                        let result = self.dispatch_runnable(
                            &callback.action,
                            "Choreographer callback",
                            depth + 1,
                        );
                        crate::method_metrics::record_render_callback_elapsed(method_metric_start);
                        result?;
                    }
                    dispatched += 1;
                }
                for callback in work.frame_callbacks {
                    trace::event(
                        "runtime",
                        format!(
                            "main loop pass {pass} dispatch frame callback {callback} frame_time_nanos={frame_time_nanos}"
                        ),
                    );
                    {
                        let method_metric_start = crate::method_metrics::start_timing();
                        let _span = trace::span("runtime", "dispatch Choreographer frame callback");
                        let result =
                            self.dispatch_frame_callback(&callback, frame_time_nanos, depth + 1);
                        crate::method_metrics::record_render_callback_elapsed(method_metric_start);
                        result?;
                    }
                    dispatched += 1;
                }
            }
            if has_frame_callbacks {
                dispatched_frame_batch = true;
            }

            for resume in work.thread_resumes {
                trace::event(
                    "runtime",
                    format!(
                        "main loop pass {pass} resume parked thread {}",
                        resume.thread
                    ),
                );
                {
                    let _span = trace::span("runtime", "resume parked Java thread");
                    self.resume_parked_thread(resume.thread, resume.execution, depth + 1)?;
                }
                dispatched += 1;
            }

            if self.runtime.borrow().has_dispatchable_traversal_request() {
                trace::event(
                    "runtime",
                    format!("main loop pass {pass} dispatch ViewRoot traversal"),
                );
                // cite: frameworks-base ViewRootImpl.java#performTraversals
                let cancel_draw = {
                    let _span = trace::span("runtime", "dispatch ViewTreeObserver pre-draw");
                    self.dispatch_view_tree_pre_draw_listeners(depth + 1)?
                };
                if cancel_draw {
                    trace::event(
                        "runtime",
                        format!(
                            "main loop pass {pass} traversal draw canceled by pre-draw listener"
                        ),
                    );
                }
                let render_metric_start = crate::render_metrics::start_timing();
                let frames = {
                    let _span = trace::span("runtime", "dispatch ViewRoot traversal");
                    self.dispatch_runtime_view_frames(width, height, depth + 1)?
                };
                crate::render_metrics::record_traversal_elapsed(render_metric_start);
                dispatched += frames;
                if frames > 0 {
                    let listeners = {
                        let _span =
                            trace::span("runtime", "dispatch ViewTreeObserver global layout");
                        self.dispatch_view_tree_global_layout_listeners(depth + 1)?
                    };
                    dispatched += listeners;
                }
                if cancel_draw {
                    self.runtime.borrow_mut().request_draw_traversal();
                }
            }

            trace::event(
                "runtime",
                format!("main loop pass {pass} callbacks complete for {width}x{height} surface"),
            );

            if let Some(max_work_items) = max_work_items_per_pass {
                if work_items >= max_work_items && self.runtime.borrow().has_pending_main_work() {
                    work_budget_exhausted = true;
                }
            }
        }

        Ok(MainLoopDispatchResult {
            dispatched,
            work_budget_exhausted,
        })
    }

    fn dispatch_main_thread_task(&self, task: MainThreadTask, depth: usize) -> Result<()> {
        match task {
            MainThreadTask::LaunchActivity { class_descriptor } => {
                self.dispatch_activity_launch(&class_descriptor, depth)?;
            }
            MainThreadTask::InvalidateOptionsMenu { activity } => {
                let Some(class_descriptor) = value_class_descriptor(&activity).map(str::to_owned)
                else {
                    return Err(WinedroidError::new(format!(
                        "invalidateOptionsMenu requires an object-backed activity\nactivity: {activity}"
                    )));
                };
                self.capture_options_menu(&class_descriptor, &activity, depth)?;
            }
            MainThreadTask::StartThread { thread } => {
                self.run_started_thread(&thread, depth)?;
            }
        }

        Ok(())
    }

    // cite: libcore Thread.java#start, run
    fn run_started_thread(&self, thread: &DexValue, depth: usize) -> Result<()> {
        self.with_current_guest_thread(thread.clone(), || {
            self.run_started_thread_as_current(thread, depth)
        })
    }

    fn run_started_thread_as_current(&self, thread: &DexValue, depth: usize) -> Result<()> {
        let Some(class_descriptor) = value_class_descriptor(thread).map(str::to_owned) else {
            return Err(WinedroidError::new(format!(
                "Thread.start requires an object-backed Thread receiver\nreceiver: {thread}"
            )));
        };
        let run_method = DexMethodId {
            class_descriptor: class_descriptor.clone(),
            name: "run".to_owned(),
            proto: dex::DexProto {
                shorty: "V".to_owned(),
                return_type: "V".to_owned(),
                parameters: Vec::new(),
            },
        };

        if let Some(resolved) =
            self.resolve_exact_method_in_class_hierarchy(&class_descriptor, &run_method)?
        {
            let result =
                self.execute_method(None, &resolved, Some(&[thread.clone()]), depth + 1)?;
            return self.finish_started_thread(thread, result, &class_descriptor);
        }

        if let Some(target) = self.thread_target(thread) {
            if target != DexValue::Null {
                let Some(target_descriptor) = value_class_descriptor(&target).map(str::to_owned)
                else {
                    return Err(WinedroidError::new(format!(
                        "Thread.start target requires an object-backed Runnable\ntarget: {target}"
                    )));
                };
                let target_run_method = DexMethodId {
                    class_descriptor: target_descriptor.clone(),
                    name: "run".to_owned(),
                    proto: dex::DexProto {
                        shorty: "V".to_owned(),
                        return_type: "V".to_owned(),
                        parameters: Vec::new(),
                    },
                };
                let Some(resolved) = self.resolve_exact_method_in_class_hierarchy(
                    &target_descriptor,
                    &target_run_method,
                )?
                else {
                    return Err(WinedroidError::new(format!(
                        "Thread.start target Runnable.run() was not found\nrunnable class: {target_descriptor}"
                    )));
                };
                let result = self.execute_method(None, &resolved, Some(&[target]), depth + 1)?;
                return self.finish_started_thread(thread, result, &target_descriptor);
            }
        }

        Ok(())
    }

    fn finish_started_thread(
        &self,
        thread: &DexValue,
        result: DexExecutionResult,
        class_descriptor: &str,
    ) -> Result<()> {
        match result {
            DexExecutionResult::Void => Ok(()),
            DexExecutionResult::Parked(execution) => {
                let cleanup_execution = execution.clone();
                if self
                    .runtime
                    .borrow_mut()
                    .store_parked_thread(thread, execution)
                    .is_some()
                {
                    return Ok(());
                }
                self.discard_parked_execution(&cleanup_execution);
                Err(WinedroidError::new(format!(
                    "Thread.start could not store parked thread\nthread: {thread}"
                )))
            }
            DexExecutionResult::Int(_)
            | DexExecutionResult::Value(_)
            | DexExecutionResult::Throw(_) => Err(WinedroidError::new(format!(
                "Thread run() did not complete normally\nclass: {class_descriptor}"
            ))),
        }
    }

    fn dispatch_runnable(&self, runnable: &DexValue, context: &str, depth: usize) -> Result<()> {
        // cite: libcore FutureTask.java#run
        if value_class_descriptor(runnable) == Some("Ljava/util/concurrent/FutureTask;") {
            return self.future_task_run(runnable, depth);
        }

        self.dispatch_object_void_method(
            runnable,
            "run",
            dex::DexProto {
                shorty: "V".to_owned(),
                return_type: "V".to_owned(),
                parameters: Vec::new(),
            },
            Vec::new(),
            context,
            depth,
        )
    }

    // cite: libcore FutureTask.java#run
    fn future_task_run(&self, receiver: &DexValue, depth: usize) -> Result<()> {
        self.with_current_guest_thread(background_pool_thread_reference(), || {
            self.future_task_run_as_current(receiver, depth)
        })
    }

    fn future_task_run_as_current(&self, receiver: &DexValue, depth: usize) -> Result<()> {
        if self.read_stored_instance_field(receiver, &future_task_done_field())
            == Some(DexValue::Int(1))
        {
            return Ok(());
        }

        if let Some(callable) =
            self.read_stored_instance_field(receiver, &future_task_callable_field())
        {
            if callable != DexValue::Null {
                return self.future_task_run_callable(receiver, &callable, depth);
            }
        }
        if let Some(runnable) =
            self.read_stored_instance_field(receiver, &future_task_runnable_field())
        {
            if runnable != DexValue::Null {
                return self.future_task_run_runnable(receiver, &runnable, depth);
            }
        }

        Err(WinedroidError::new(
            "FutureTask.run has neither a callable nor a runnable",
        ))
    }

    // cite: libcore FutureTask.java#run
    fn future_task_run_callable(
        &self,
        receiver: &DexValue,
        callable: &DexValue,
        depth: usize,
    ) -> Result<()> {
        let Some(class_descriptor) = value_class_descriptor(callable).map(str::to_owned) else {
            return Err(WinedroidError::new(
                "FutureTask.run requires an object-backed Callable",
            ));
        };
        let call_method = DexMethodId {
            class_descriptor: class_descriptor.clone(),
            name: "call".to_owned(),
            proto: dex::DexProto {
                shorty: "L".to_owned(),
                return_type: "Ljava/lang/Object;".to_owned(),
                parameters: Vec::new(),
            },
        };
        let Some(resolved) =
            self.resolve_exact_method_in_class_hierarchy(&class_descriptor, &call_method)?
        else {
            return Err(WinedroidError::new(format!(
                "FutureTask.run Callable.call() was not found\ncallable class: {class_descriptor}"
            )));
        };

        let result = self.execute_method(None, &resolved, Some(&[callable.clone()]), depth + 1)?;
        self.future_task_store_result(receiver, result)
    }

    // cite: libcore Executors.java#callable, RunnableAdapter
    fn future_task_run_runnable(
        &self,
        receiver: &DexValue,
        runnable: &DexValue,
        depth: usize,
    ) -> Result<()> {
        self.dispatch_runnable(runnable, "FutureTask.run", depth)?;

        let fixed_result = self
            .read_stored_instance_field(receiver, &future_task_runnable_result_field())
            .unwrap_or(DexValue::Null);
        self.write_stored_instance_field(receiver, &future_task_outcome_field(), fixed_result);
        self.write_stored_instance_field(receiver, &future_task_done_field(), DexValue::Int(1));

        Ok(())
    }

    // cite: libcore FutureTask.java#set, setException
    fn future_task_store_result(
        &self,
        receiver: &DexValue,
        result: DexExecutionResult,
    ) -> Result<()> {
        match result {
            DexExecutionResult::Value(value) => {
                self.write_stored_instance_field(receiver, &future_task_outcome_field(), value);
            }
            DexExecutionResult::Int(value) => {
                self.write_stored_instance_field(
                    receiver,
                    &future_task_outcome_field(),
                    DexValue::Int(value),
                );
            }
            DexExecutionResult::Void => {
                self.write_stored_instance_field(
                    receiver,
                    &future_task_outcome_field(),
                    DexValue::Null,
                );
            }
            DexExecutionResult::Throw(exception) => {
                self.write_stored_instance_field(
                    receiver,
                    &future_task_exception_field(),
                    exception,
                );
            }
            DexExecutionResult::Parked(execution) => {
                self.discard_parked_execution(&execution);
                return Err(WinedroidError::new(
                    "FutureTask.run Callable.call() did not complete normally",
                ));
            }
        }
        self.write_stored_instance_field(receiver, &future_task_done_field(), DexValue::Int(1));

        Ok(())
    }

    // cite: libcore FutureTask.java#get, report
    pub(crate) fn future_task_get(
        &self,
        invocation: &DexInvocation,
        depth: usize,
    ) -> Result<DexExecutionResult> {
        let Some(receiver) = invocation.arguments.first().cloned() else {
            return Err(WinedroidError::new("FutureTask.get requires a receiver"));
        };

        let already_done = self.read_stored_instance_field(&receiver, &future_task_done_field())
            == Some(DexValue::Int(1));
        if !already_done {
            self.future_task_run(&receiver, depth)?;
        }

        let cancelled = self.read_stored_instance_field(&receiver, &future_task_cancelled_field())
            == Some(DexValue::Int(1));
        if cancelled {
            let exception =
                self.allocate_object("Ljava/util/concurrent/CancellationException;".to_owned());
            return Ok(DexExecutionResult::Throw(exception));
        }

        if let Some(cause) =
            self.read_stored_instance_field(&receiver, &future_task_exception_field())
        {
            if cause != DexValue::Null {
                let exception =
                    self.allocate_object("Ljava/util/concurrent/ExecutionException;".to_owned());
                self.write_stored_instance_field(&exception, &future_task_get_cause_field(), cause);
                return Ok(DexExecutionResult::Throw(exception));
            }
        }

        let outcome = self
            .read_stored_instance_field(&receiver, &future_task_outcome_field())
            .unwrap_or(DexValue::Null);
        Ok(DexExecutionResult::Value(outcome))
    }

    fn dispatch_frame_callback(
        &self,
        callback: &DexValue,
        frame_time_nanos: i64,
        depth: usize,
    ) -> Result<()> {
        self.dispatch_object_void_method(
            callback,
            "doFrame",
            dex::DexProto {
                shorty: "VJ".to_owned(),
                return_type: "V".to_owned(),
                parameters: vec!["J".to_owned()],
            },
            vec![
                DexValue::Long(frame_time_nanos),
                DexValue::Long(frame_time_nanos),
            ],
            "Choreographer.FrameCallback",
            depth,
        )
    }

    fn resume_parked_thread(
        &self,
        thread: DexValue,
        execution: DexParkedExecution,
        depth: usize,
    ) -> Result<()> {
        self.with_current_guest_thread(thread.clone(), || {
            self.resume_parked_thread_as_current(thread, execution, depth)
        })
    }

    fn current_guest_thread_is_main(&self) -> bool {
        self.runtime.borrow().vm.current_guest_thread == main_guest_thread_reference()
    }

    fn with_current_guest_thread<T>(&self, thread: DexValue, operation: impl FnOnce() -> T) -> T {
        let previous_thread = {
            let mut runtime = self.runtime.borrow_mut();
            std::mem::replace(&mut runtime.vm.current_guest_thread, thread)
        };
        let result = operation();
        self.runtime.borrow_mut().vm.current_guest_thread = previous_thread;
        result
    }

    fn resume_parked_thread_as_current(
        &self,
        thread: DexValue,
        mut execution: DexParkedExecution,
        depth: usize,
    ) -> Result<()> {
        let _object_class_scope = self.enter_object_class_scope();
        let mut invocation_result = DexInvocationResult::Void;

        while let Some(step) = execution.pop_next_step() {
            let step_result = match step {
                DexParkedStep::Frame(frame) => {
                    let resume_result =
                        std::mem::replace(&mut invocation_result, DexInvocationResult::Void);
                    let current_class_descriptor = frame.current_class_descriptor().map(Rc::from);
                    let mut invocation_handler = DexRunInvocationHandler {
                        program: self,
                        current_dex_file_index: frame.dex_file_index(),
                        current_class_descriptor,
                        depth,
                    };
                    dex_interpreter::resume_parked_frame(
                        frame,
                        resume_result,
                        &mut invocation_handler,
                    )
                    .map_err(|error| {
                        WinedroidError::new(format!(
                            "while resuming parked Java thread\nthread: {thread}\n{error}"
                        ))
                    })
                    .map(Some)
                }
                DexParkedStep::ReplaceVoidWithValue(value) => {
                    let replacement_result =
                        std::mem::replace(&mut invocation_result, DexInvocationResult::Void);
                    match replacement_result {
                        DexInvocationResult::Void => {
                            invocation_result = DexInvocationResult::Value(value);
                            Ok(None)
                        }
                        DexInvocationResult::Throw(exception) => {
                            invocation_result = DexInvocationResult::Throw(exception);
                            Ok(None)
                        }
                        DexInvocationResult::Value(_)
                        | DexInvocationResult::RawValue(_)
                        | DexInvocationResult::Parked(_) => Err(WinedroidError::new(
                            "parked result replacement received a non-void result",
                        )),
                    }
                }
                DexParkedStep::RuntimeAction(action_id) => {
                    let action_result =
                        std::mem::replace(&mut invocation_result, DexInvocationResult::Void);
                    let action = self
                        .runtime
                        .borrow_mut()
                        .take_parked_runtime_action(action_id)
                        .ok_or_else(|| {
                            WinedroidError::new(format!(
                                "parked runtime action is missing\naction: {action_id}"
                            ))
                        });
                    match action {
                        Ok(action) => self
                            .resume_parked_runtime_action(&action, action_result, depth)
                            .map(Some),
                        Err(error) => Err(error),
                    }
                }
            };
            let result = match step_result {
                Ok(Some(result)) => result,
                Ok(None) => continue,
                Err(error) => {
                    self.runtime
                        .borrow_mut()
                        .discard_parked_runtime_actions(&execution);
                    return Err(error);
                }
            };

            invocation_result = match result {
                DexExecutionResult::Void => DexInvocationResult::Void,
                DexExecutionResult::Int(value) => DexInvocationResult::RawValue(
                    DexPendingResult::from_value(DexValue::Int(value)),
                ),
                DexExecutionResult::Value(value) => {
                    DexInvocationResult::RawValue(DexPendingResult::from_value(value))
                }
                DexExecutionResult::Throw(exception) => DexInvocationResult::Throw(exception),
                DexExecutionResult::Parked(mut resumed_execution) => {
                    resumed_execution.append_remaining_steps(execution);
                    let cleanup_execution = resumed_execution.clone();
                    if self
                        .runtime
                        .borrow_mut()
                        .store_parked_thread(&thread, resumed_execution)
                        .is_none()
                    {
                        self.runtime
                            .borrow_mut()
                            .discard_parked_runtime_actions(&cleanup_execution);
                        return Err(WinedroidError::new(format!(
                            "parked Java thread could not be stored\nthread: {thread}"
                        )));
                    }
                    return Ok(());
                }
            };
        }

        match invocation_result {
            DexInvocationResult::Throw(exception) => Err(WinedroidError::new(format!(
                "parked Java thread threw while resuming\nthread: {thread}\nexception: {exception}"
            ))),
            DexInvocationResult::Void
            | DexInvocationResult::Value(_)
            | DexInvocationResult::RawValue(_) => Ok(()),
            DexInvocationResult::Parked(_) => unreachable!(),
        }
    }

    fn resume_parked_runtime_action(
        &self,
        action: &ParkedRuntimeAction,
        invocation_result: DexInvocationResult,
        depth: usize,
    ) -> Result<DexExecutionResult> {
        if let DexInvocationResult::Throw(exception) = invocation_result {
            match action {
                ParkedRuntimeAction::ContinueClassInitialization(continuation) => {
                    self.abort_class_initialization(&continuation.class_descriptor);
                }
                ParkedRuntimeAction::FinishClassInitialization(class_descriptor) => {
                    self.abort_class_initialization(class_descriptor);
                }
                ParkedRuntimeAction::InvokeExactVoid { .. }
                | ParkedRuntimeAction::InvokeBuiltinVoid { .. } => {}
            }
            return Ok(DexExecutionResult::Throw(exception));
        }
        if !matches!(invocation_result, DexInvocationResult::Void) {
            self.abort_parked_runtime_action(action);
            return Err(WinedroidError::new(
                "parked runtime action received a non-void result",
            ));
        }

        let result = (|| {
            match action {
                ParkedRuntimeAction::ContinueClassInitialization(continuation) => {
                    match self.resume_class_initialization(continuation.clone(), depth + 1)? {
                        ClassInitializationResult::Complete => Ok(DexExecutionResult::Void),
                        ClassInitializationResult::Throw(exception) => {
                            Ok(DexExecutionResult::Throw(exception))
                        }
                        ClassInitializationResult::Parked(execution) => {
                            Ok(DexExecutionResult::Parked(execution))
                        }
                    }
                }
                ParkedRuntimeAction::FinishClassInitialization(class_descriptor) => {
                    // cite: art class_linker.cc#ClassLinker::InitializeClass
                    self.finish_class_initialization(class_descriptor);
                    Ok(DexExecutionResult::Void)
                }
                ParkedRuntimeAction::InvokeExactVoid { method, arguments } => {
                    let resolved = self.resolve_exact_method(method)?.ok_or_else(|| {
                        WinedroidError::new(format!(
                            "parked exact invocation target is missing\nmethod: {}",
                            method.display_signature()
                        ))
                    })?;
                    self.execute_method(None, &resolved, Some(arguments), depth + 1)
                }
                ParkedRuntimeAction::InvokeBuiltinVoid { method, invocation } => self
                    .invoke_builtin_method(method, Some(invocation))
                    .ok_or_else(|| {
                        WinedroidError::new(format!(
                            "parked builtin invocation target is missing\nmethod: {}",
                            method.display_signature()
                        ))
                    }),
            }
        })();
        if result.is_err() {
            self.abort_parked_runtime_action(action);
        }
        result
    }

    fn abort_parked_runtime_action(&self, action: &ParkedRuntimeAction) {
        match action {
            ParkedRuntimeAction::ContinueClassInitialization(continuation) => {
                self.abort_class_initialization(&continuation.class_descriptor);
            }
            ParkedRuntimeAction::FinishClassInitialization(class_descriptor) => {
                self.abort_class_initialization(class_descriptor);
            }
            ParkedRuntimeAction::InvokeExactVoid { .. }
            | ParkedRuntimeAction::InvokeBuiltinVoid { .. } => {}
        }
    }

    fn dispatch_object_void_method(
        &self,
        receiver: &DexValue,
        method_name: &str,
        proto: dex::DexProto,
        mut arguments: Vec<DexValue>,
        context: &str,
        depth: usize,
    ) -> Result<()> {
        let Some(class_descriptor) = value_class_descriptor(receiver) else {
            return Err(WinedroidError::new(format!(
                "{context} requires an object-backed callback\nargument: {receiver}"
            )));
        };

        let method = DexMethodId {
            class_descriptor: class_descriptor.to_owned(),
            name: method_name.to_owned(),
            proto,
        };
        let Some(resolved) =
            self.resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
        else {
            return Err(WinedroidError::new(format!(
                "{context} callback method was not found\ncallback class: {class_descriptor}\nmethod: {method_name}{}\nnext missing primitive: Android UI thread callback dispatch",
                method.proto.descriptor()
            )));
        };

        let mut initial_arguments = Vec::with_capacity(arguments.len() + 1);
        initial_arguments.push(receiver.clone());
        initial_arguments.append(&mut arguments);

        let result = self.execute_method(None, &resolved, Some(&initial_arguments), depth + 1)?;
        match result {
            DexExecutionResult::Void => Ok(()),
            DexExecutionResult::Throw(exception) => Err(WinedroidError::new(format!(
                "{context} callback `{method_name}` threw uncaught {}",
                self.describe_uncaught_throw(&exception)
            ))),
            DexExecutionResult::Int(_) | DexExecutionResult::Value(_) => Err(WinedroidError::new(
                format!("{context} callback `{method_name}` did not complete normally"),
            )),
            DexExecutionResult::Parked(execution) => {
                self.discard_parked_execution(&execution);
                Err(WinedroidError::new(format!(
                    "{context} callback `{method_name}` did not complete normally"
                )))
            }
        }
    }

    fn dispatch_object_value_method(
        &self,
        receiver: &DexValue,
        method_name: &str,
        proto: dex::DexProto,
        arguments: Vec<DexValue>,
        context: &str,
        depth: usize,
    ) -> Result<DexValue> {
        let Some(class_descriptor) = value_class_descriptor(receiver) else {
            return Err(WinedroidError::new(format!(
                "{context} requires an object-backed receiver\nargument: {receiver}"
            )));
        };
        let method = DexMethodId {
            class_descriptor: class_descriptor.to_owned(),
            name: method_name.to_owned(),
            proto,
        };
        let Some(resolved) =
            self.resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
        else {
            return Err(WinedroidError::new(format!(
                "{context} method was not found\nclass: {class_descriptor}\nmethod: {method_name}{}\nnext missing primitive: adapter method dispatch",
                method.proto.descriptor()
            )));
        };

        let mut initial_arguments = Vec::with_capacity(arguments.len() + 1);
        initial_arguments.push(receiver.clone());
        initial_arguments.extend(arguments);

        match self.execute_method(None, &resolved, Some(&initial_arguments), depth + 1)? {
            DexExecutionResult::Value(value) => Ok(value),
            DexExecutionResult::Int(value) => Ok(DexValue::Int(value)),
            DexExecutionResult::Void => Ok(DexValue::Null),
            DexExecutionResult::Throw(exception) => Err(WinedroidError::new(format!(
                "{context} method `{method_name}` threw uncaught {}",
                self.describe_uncaught_throw(&exception)
            ))),
            DexExecutionResult::Parked(execution) => {
                self.discard_parked_execution(&execution);
                Err(WinedroidError::new(format!(
                    "{context} method `{method_name}` did not complete normally"
                )))
            }
        }
    }

    fn dispatch_optional_object_void_method(
        &self,
        receiver: &DexValue,
        method_name: &str,
        proto: dex::DexProto,
        arguments: Vec<DexValue>,
        depth: usize,
    ) -> Result<()> {
        let Some(class_descriptor) = value_class_descriptor(receiver) else {
            return Ok(());
        };
        let method = DexMethodId {
            class_descriptor: class_descriptor.to_owned(),
            name: method_name.to_owned(),
            proto,
        };
        let Some(resolved) =
            self.resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
        else {
            return Ok(());
        };
        let mut initial_arguments = Vec::with_capacity(arguments.len() + 1);
        initial_arguments.push(receiver.clone());
        initial_arguments.extend(arguments);
        match self.execute_method(None, &resolved, Some(&initial_arguments), depth + 1)? {
            DexExecutionResult::Void => Ok(()),
            DexExecutionResult::Parked(execution) => {
                self.discard_parked_execution(&execution);
                Err(WinedroidError::new(format!(
                    "optional callback `{method_name}` parked without a guest-thread scheduler"
                )))
            }
            result => Err(WinedroidError::new(format!(
                "optional callback `{method_name}` did not complete normally\nresult: {result}"
            ))),
        }
    }

    fn describe_uncaught_throw(&self, exception: &DexValue) -> String {
        let class_descriptor = value_class_descriptor(exception).unwrap_or("unknown class");
        let field = DexFieldId {
            class_descriptor: "Ljava/lang/Throwable;".to_owned(),
            type_descriptor: "Ljava/lang/String;".to_owned(),
            name: "detailMessage".to_owned(),
        };
        match self.read_stored_instance_field(exception, &field) {
            Some(DexValue::String(message)) => format!("{class_descriptor}: {message}"),
            _ => class_descriptor.to_owned(),
        }
    }

    fn new_sax_attributes(&self, attributes: &[crate::binary_xml::XmlAttribute]) -> DexValue {
        let id = {
            let mut runtime = self.runtime.borrow_mut();
            let id = runtime.heap.next_object_id;
            runtime.heap.next_object_id += 1;
            id
        };
        let reference =
            DexValue::Reference(std::rc::Rc::from(format!("Lorg/xml/sax/Attributes;:{id}")));
        let entries = attributes
            .iter()
            .map(|attribute| (attribute.name.clone(), attribute.value.as_text()))
            .collect();
        self.runtime
            .borrow_mut()
            .framework
            .io_net
            .sax_attributes
            .insert(map_identity_key(&reference), entries);
        reference
    }

    pub(crate) fn sax_parse(&self, invocation: &DexInvocation, depth: usize) -> Result<()> {
        let stream = invocation
            .arguments
            .first()
            .ok_or_else(|| WinedroidError::new("Xml.parse requires an InputStream argument"))?;
        let handler = invocation
            .arguments
            .get(2)
            .ok_or_else(|| WinedroidError::new("Xml.parse requires a ContentHandler argument"))?
            .clone();

        let stream_key = map_identity_key(stream);
        let bytes = self
            .runtime
            .borrow()
            .framework
            .io_net
            .input_stream_values
            .get(&stream_key)
            .map(|stream| stream.bytes[stream.position.min(stream.bytes.len())..].to_vec())
            .ok_or_else(|| WinedroidError::new("Xml.parse stream has no readable bytes"))?;
        let events = crate::binary_xml::parse_plain_xml(&bytes)?;

        let string_param = || "Ljava/lang/String;".to_owned();
        let void = |parameters: Vec<String>| dex::DexProto {
            shorty: format!("V{}", "L".repeat(parameters.len())),
            return_type: "V".to_owned(),
            parameters,
        };

        self.dispatch_optional_object_void_method(
            &handler,
            "startDocument",
            void(Vec::new()),
            Vec::new(),
            depth,
        )?;

        for event in &events {
            match event {
                crate::binary_xml::XmlEvent::Start(element) => {
                    let attributes = self.new_sax_attributes(&element.attributes);
                    self.dispatch_optional_object_void_method(
                        &handler,
                        "startElement",
                        void(vec![
                            string_param(),
                            string_param(),
                            string_param(),
                            "Lorg/xml/sax/Attributes;".to_owned(),
                        ]),
                        vec![
                            DexValue::String(std::rc::Rc::from(String::new())),
                            DexValue::String(std::rc::Rc::from(
                                crate::binary_xml::local_name(&element.name).to_owned(),
                            )),
                            DexValue::String(std::rc::Rc::from(element.name.clone())),
                            attributes,
                        ],
                        depth,
                    )?;
                }
                crate::binary_xml::XmlEvent::End(element) => {
                    self.dispatch_optional_object_void_method(
                        &handler,
                        "endElement",
                        void(vec![string_param(), string_param(), string_param()]),
                        vec![
                            DexValue::String(std::rc::Rc::from(String::new())),
                            DexValue::String(std::rc::Rc::from(
                                crate::binary_xml::local_name(&element.name).to_owned(),
                            )),
                            DexValue::String(std::rc::Rc::from(element.name.clone())),
                        ],
                        depth,
                    )?;
                }
            }
        }

        self.dispatch_optional_object_void_method(
            &handler,
            "endDocument",
            void(Vec::new()),
            Vec::new(),
            depth,
        )
    }

    fn resolve_named_method(
        &self,
        class_descriptor: &str,
        method_name: &str,
    ) -> Result<ResolvedMethod> {
        let _span = trace::stat_span("perf", "dex resolve named method");
        let key = NamedMethodLookupKey {
            class_descriptor: class_descriptor.to_owned(),
            name: method_name.to_owned(),
        };

        let cached = self.caches.borrow().named_methods.get(&key).cloned();
        let mut matches = if let Some(cached) = cached {
            cached.clone()
        } else {
            let mut matches = Vec::new();

            if let Some(loaded_class) = self.load_class(class_descriptor) {
                collect_method_matches(
                    self,
                    &loaded_class,
                    &loaded_class.class_def.direct_methods,
                    method_name,
                    &mut matches,
                )?;
                collect_method_matches(
                    self,
                    &loaded_class,
                    &loaded_class.class_def.virtual_methods,
                    method_name,
                    &mut matches,
                )?;
            }

            self.caches
                .borrow_mut()
                .named_methods
                .insert(key, matches.clone());

            matches
        };

        if matches.is_empty() {
            return Err(WinedroidError::new(format!(
                "DEX method `{method_name}` was not found in class `{class_descriptor}`"
            )));
        }

        if matches.len() > 1 {
            return Err(WinedroidError::new(format!(
                "DEX method `{method_name}` is ambiguous in class `{class_descriptor}`\nmatching prototypes: {}",
                matching_prototypes_display(&matches)
            )));
        }

        Ok(matches.remove(0))
    }

    // cite: art class_linker.cc#FindVirtualMethod
    fn resolve_named_method_in_hierarchy(
        &self,
        class_descriptor: &str,
        method_name: &str,
    ) -> Result<ResolvedMethod> {
        let mut current_descriptor = Some(class_descriptor.to_owned());
        let mut visited_descriptors = Vec::new();

        while let Some(descriptor) = current_descriptor {
            if visited_descriptors.contains(&descriptor) {
                break;
            }
            visited_descriptors.push(descriptor.clone());

            let key = NamedMethodLookupKey {
                class_descriptor: descriptor.clone(),
                name: method_name.to_owned(),
            };
            let cached = self.caches.borrow().named_methods.get(&key).cloned();
            let mut matches = if let Some(cached) = cached {
                cached
            } else {
                let mut matches = Vec::new();
                if let Some(loaded_class) = self.load_class(&descriptor) {
                    collect_method_matches(
                        self,
                        &loaded_class,
                        &loaded_class.class_def.direct_methods,
                        method_name,
                        &mut matches,
                    )?;
                    collect_method_matches(
                        self,
                        &loaded_class,
                        &loaded_class.class_def.virtual_methods,
                        method_name,
                        &mut matches,
                    )?;
                }
                self.caches
                    .borrow_mut()
                    .named_methods
                    .insert(key, matches.clone());
                matches
            };

            if matches.len() > 1 {
                return Err(WinedroidError::new(format!(
                    "DEX method `{method_name}` is ambiguous in class `{descriptor}`\nmatching prototypes: {}",
                    matching_prototypes_display(&matches)
                )));
            }
            if let Some(resolved) = matches.pop() {
                return Ok(resolved);
            }

            current_descriptor = self.superclass_descriptor(&descriptor);
        }

        Err(WinedroidError::new(format!(
            "DEX method `{method_name}` was not found in class hierarchy of `{class_descriptor}`"
        )))
    }

    fn resolve_exact_method(&self, method: &DexMethodId) -> Result<Option<Rc<ResolvedMethod>>> {
        let _span = trace::stat_span("perf", "dex resolve exact method");
        let key = MethodLookupKey::from_method(method);
        if let Some(cached) = self.caches.borrow().exact_methods.get(&key).cloned() {
            return Ok(cached);
        }

        let mut matches = Vec::new();
        let proto_descriptor = method.proto.descriptor();

        if let Some(loaded_class) = self.load_class(&method.class_descriptor) {
            collect_exact_method_matches(
                self,
                &loaded_class,
                &loaded_class.class_def.direct_methods,
                method,
                &proto_descriptor,
                &mut matches,
            )?;
            collect_exact_method_matches(
                self,
                &loaded_class,
                &loaded_class.class_def.virtual_methods,
                method,
                &proto_descriptor,
                &mut matches,
            )?;
        }

        if matches.len() > 1 {
            return Err(WinedroidError::new(format!(
                "DEX method reference is ambiguous\nmethod: {}.{}",
                method.class_descriptor,
                method.display_signature()
            )));
        }

        let resolved = matches.pop().map(Rc::new);
        self.caches
            .borrow_mut()
            .exact_methods
            .insert(key, resolved.clone());

        Ok(resolved)
    }

    fn resolve_exact_method_in_class_hierarchy(
        &self,
        class_descriptor: &str,
        method: &DexMethodId,
    ) -> Result<Option<Rc<ResolvedMethod>>> {
        let _span = trace::stat_span("perf", "dex resolve class hierarchy method");
        let key = HierarchyMethodLookupKey::from_method(class_descriptor, method);
        if let Some(cached) = self
            .caches
            .borrow()
            .class_hierarchy_methods
            .get(&key)
            .cloned()
        {
            return Ok(cached);
        }

        let mut current_descriptor = Some(class_descriptor.to_owned());
        let mut visited_descriptors = Vec::new();
        let mut resolved = None;

        while let Some(descriptor) = current_descriptor {
            if visited_descriptors.contains(&descriptor) {
                break;
            }
            visited_descriptors.push(descriptor.clone());

            let mut current_method = method.clone();
            current_method.class_descriptor = descriptor.clone();
            if let Some(method) = self.resolve_exact_method(&current_method)? {
                resolved = Some(method);
                break;
            }

            current_descriptor = self.superclass_descriptor(&descriptor);
        }

        self.caches
            .borrow_mut()
            .class_hierarchy_methods
            .insert(key, resolved.clone());

        Ok(resolved)
    }

    fn resolve_interface_method_in_class_hierarchy(
        &self,
        class_descriptor: &str,
        method: &DexMethodId,
    ) -> Result<Option<Rc<ResolvedMethod>>> {
        let _span = trace::stat_span("perf", "dex resolve interface hierarchy method");
        let key = HierarchyMethodLookupKey::from_method(class_descriptor, method);
        if let Some(cached) = self
            .caches
            .borrow()
            .interface_hierarchy_methods
            .get(&key)
            .cloned()
        {
            return Ok(cached);
        }

        let mut current_descriptor = Some(class_descriptor.to_owned());
        let mut visited_classes = Vec::new();
        let mut visited_interfaces = Vec::new();
        let mut resolved = None;

        while let Some(descriptor) = current_descriptor {
            if visited_classes.contains(&descriptor) {
                break;
            }
            visited_classes.push(descriptor.clone());

            for interface_descriptor in self.class_interface_descriptors(&descriptor) {
                if let Some(method) = self.resolve_interface_default_method(
                    &interface_descriptor,
                    method,
                    &mut visited_interfaces,
                )? {
                    resolved = Some(method);
                    break;
                }
            }
            if resolved.is_some() {
                break;
            }

            current_descriptor = self.superclass_descriptor(&descriptor);
        }

        self.caches
            .borrow_mut()
            .interface_hierarchy_methods
            .insert(key, resolved.clone());

        Ok(resolved)
    }

    fn resolve_interface_default_method(
        &self,
        interface_descriptor: &str,
        method: &DexMethodId,
        visited_interfaces: &mut Vec<String>,
    ) -> Result<Option<Rc<ResolvedMethod>>> {
        let _span = trace::stat_span("perf", "dex resolve interface default method");
        if visited_interfaces.contains(&interface_descriptor.to_owned()) {
            return Ok(None);
        }
        visited_interfaces.push(interface_descriptor.to_owned());

        let mut interface_method = method.clone();
        interface_method.class_descriptor = interface_descriptor.to_owned();
        if let Some(resolved) = self.resolve_exact_method(&interface_method)? {
            if resolved.encoded_method.code_offset != 0 {
                return Ok(Some(resolved));
            }
        }

        for parent_interface in self.class_interface_descriptors(interface_descriptor) {
            if let Some(resolved) = self.resolve_interface_default_method(
                &parent_interface,
                method,
                visited_interfaces,
            )? {
                return Ok(Some(resolved));
            }
        }

        Ok(None)
    }

    pub(super) fn is_activity_class(&self, class_descriptor: &str) -> bool {
        let mut current = Some(class_descriptor.to_owned());
        let mut depth = 0;
        while let Some(descriptor) = current {
            if descriptor == "Landroid/app/Activity;" {
                return true;
            }
            depth += 1;
            if depth > 32 {
                return false;
            }
            current = self.superclass_descriptor(&descriptor);
        }
        false
    }

    fn superclass_descriptor(&self, class_descriptor: &str) -> Option<String> {
        if let Some(cached) = self
            .caches
            .borrow()
            .superclass_descriptors
            .get(class_descriptor)
            .cloned()
        {
            return cached;
        }

        let superclass = self
            .load_class(class_descriptor)
            .and_then(|loaded_class| loaded_class.class_def.superclass_descriptor.clone())
            .or_else(|| bootstrap_superclass_descriptor(class_descriptor).map(str::to_owned));

        self.caches
            .borrow_mut()
            .superclass_descriptors
            .insert(class_descriptor.to_owned(), superclass.clone());

        superclass
    }

    fn prepare_entrypoint_initial_arguments(
        &self,
        resolved: &ResolvedMethod,
    ) -> Result<Option<Vec<DexValue>>> {
        if resolved.encoded_method.access_flags & DEX_ACC_STATIC != 0
            || resolved.method.name == "<init>"
            || resolved.encoded_method.code_offset == 0
        {
            return Ok(None);
        }

        let code = self.code_item(resolved)?;
        let receiver = self.allocate_object(resolved.class_descriptor.clone());

        self.initialize_entrypoint_receiver(resolved, receiver.clone())?;

        self.entrypoint_initial_arguments_with_receiver(resolved, &code, Some(receiver))
            .map(Some)
            .ok_or_else(|| {
                WinedroidError::new(format!(
                    "DEX entrypoint argument preparation failed\nclass: {}\nmethod: {}",
                    resolved.class_descriptor,
                    resolved.method.display_signature()
                ))
            })
    }

    fn initialize_entrypoint_receiver(
        &self,
        resolved: &ResolvedMethod,
        receiver: DexValue,
    ) -> Result<()> {
        let constructor_method = DexMethodId {
            class_descriptor: resolved.class_descriptor.clone(),
            name: "<init>".to_owned(),
            proto: crate::dex::DexProto {
                shorty: "V".to_owned(),
                return_type: "V".to_owned(),
                parameters: Vec::new(),
            },
        };
        let Some(constructor) = self.resolve_exact_method(&constructor_method)? else {
            return Ok(());
        };
        let result = self.execute_method(None, &constructor, Some(&[receiver]), 0)?;

        match &result {
            DexExecutionResult::Void => Ok(()),
            DexExecutionResult::Int(_)
            | DexExecutionResult::Value(_)
            | DexExecutionResult::Throw(_) => Err(WinedroidError::new(format!(
                "DEX entrypoint constructor did not complete normally\nclass: {}\nmethod: {}\nresult: {result}",
                resolved.class_descriptor,
                constructor.method.display_signature()
            ))),
            DexExecutionResult::Parked(execution) => {
                self.discard_parked_execution(&execution);
                Err(WinedroidError::new(format!(
                    "DEX entrypoint constructor did not complete normally\nclass: {}\nmethod: {}",
                    resolved.class_descriptor,
                    constructor.method.display_signature()
                )))
            }
        }
    }

    fn entrypoint_initial_arguments(
        &self,
        resolved: &ResolvedMethod,
        code: &DexCodeItem,
    ) -> Option<Vec<DexValue>> {
        self.entrypoint_initial_arguments_with_receiver(resolved, code, None)
    }

    fn entrypoint_initial_arguments_with_receiver(
        &self,
        resolved: &ResolvedMethod,
        code: &DexCodeItem,
        receiver: Option<DexValue>,
    ) -> Option<Vec<DexValue>> {
        let mut arguments = Vec::new();

        if resolved.encoded_method.access_flags & DEX_ACC_STATIC == 0 {
            arguments.push(
                receiver.unwrap_or_else(|| self.allocate_object(resolved.class_descriptor.clone())),
            );
        }

        for parameter in &resolved.method.proto.parameters {
            push_default_entrypoint_argument(&mut arguments, parameter)?;
        }

        if arguments.len() != code.ins_size as usize {
            return None;
        }

        Some(arguments)
    }

    pub(crate) fn initialize_intent_for_class(&self, invocation: &DexInvocation) -> Option<()> {
        if invocation.arguments.len() != 3 {
            return None;
        }

        match &invocation.arguments[0] {
            DexValue::Object(_) | DexValue::Reference(_) => {}
            DexValue::Uninitialized
            | DexValue::Null
            | DexValue::Int(_)
            | DexValue::Long(_)
            | DexValue::Float(_)
            | DexValue::String(_) => return None,
        }
        match &invocation.arguments[1] {
            DexValue::Object(_) | DexValue::Reference(_) => {}
            DexValue::Uninitialized
            | DexValue::Null
            | DexValue::Int(_)
            | DexValue::Long(_)
            | DexValue::Float(_)
            | DexValue::String(_) => return None,
        }

        class_reference_descriptor_from_value(&invocation.arguments[2])?;
        self.write_stored_instance_field(
            &invocation.arguments[0],
            &intent_target_class_field(),
            invocation.arguments[2].clone(),
        )
        .then_some(())
    }

    pub(crate) fn initialize_intent_for_action(&self, invocation: &DexInvocation) -> Option<()> {
        if invocation.arguments.len() != 2 {
            return None;
        }

        instance_field_owner_key(&invocation.arguments[0])?;
        let DexValue::String(action) = &invocation.arguments[1] else {
            return None;
        };

        self.set_intent_action_value(&invocation.arguments[0], action)
    }

    pub(crate) fn initialize_intent_for_action_and_uri(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        if invocation.arguments.len() != 3 {
            return None;
        }

        let DexValue::String(action) = &invocation.arguments[1] else {
            return None;
        };

        self.set_intent_action_value(&invocation.arguments[0], action)?;
        self.set_intent_data_value(&invocation.arguments[0], &invocation.arguments[2])
    }

    fn set_intent_action_value(&self, intent: &DexValue, action: &str) -> Option<()> {
        instance_field_owner_key(intent)?;

        self.write_stored_instance_field(
            intent,
            &intent_action_field(),
            DexValue::String(std::rc::Rc::from(action.to_owned())),
        )
        .then_some(())
    }

    pub(crate) fn set_intent_data(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }

        self.set_intent_data_value(&invocation.arguments[0], &invocation.arguments[1])?;
        Some(invocation.arguments[0].clone())
    }

    // cite: frameworks-base Intent.java#setDataAndType
    pub(crate) fn set_intent_data_and_type(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 3 {
            return None;
        }

        self.set_intent_data_value(&invocation.arguments[0], &invocation.arguments[1])?;
        let mime_type = match &invocation.arguments[2] {
            DexValue::String(_) | DexValue::Null => invocation.arguments[2].clone(),
            DexValue::Int(0) => DexValue::Null,
            DexValue::Uninitialized
            | DexValue::Int(_)
            | DexValue::Long(_)
            | DexValue::Float(_)
            | DexValue::Object(_)
            | DexValue::Reference(_) => return None,
        };
        self.write_stored_instance_field(
            &invocation.arguments[0],
            &DexFieldId {
                class_descriptor: "Landroid/content/Intent;".to_owned(),
                type_descriptor: "Ljava/lang/String;".to_owned(),
                name: "mType".to_owned(),
            },
            mime_type,
        );

        Some(invocation.arguments[0].clone())
    }

    fn set_intent_data_value(&self, intent: &DexValue, data: &DexValue) -> Option<()> {
        instance_field_owner_key(intent)?;

        match data {
            DexValue::Object(_) | DexValue::Reference(_) => self
                .write_stored_instance_field(intent, &intent_data_uri_field(), data.clone())
                .then_some(()),
            DexValue::Null => {
                self.remove_stored_instance_field(intent, &intent_data_uri_field());
                Some(())
            }
            DexValue::Uninitialized
            | DexValue::Int(_)
            | DexValue::Long(_)
            | DexValue::Float(_)
            | DexValue::String(_) => None,
        }
    }

    pub(crate) fn intent_data(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 1 {
            return None;
        }

        instance_field_owner_key(&invocation.arguments[0])?;

        Some(
            self.read_stored_instance_field(&invocation.arguments[0], &intent_data_uri_field())
                .unwrap_or(DexValue::Null),
        )
    }

    // cite: frameworks-base Intent.java#setAction
    pub(crate) fn set_intent_action(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }

        let value = match &invocation.arguments[1] {
            DexValue::String(_) => invocation.arguments[1].clone(),
            DexValue::Null | DexValue::Int(0) => DexValue::Null,
            DexValue::Uninitialized
            | DexValue::Int(_)
            | DexValue::Long(_)
            | DexValue::Float(_)
            | DexValue::Object(_)
            | DexValue::Reference(_) => return None,
        };

        self.write_stored_instance_field(&invocation.arguments[0], &intent_action_field(), value)
            .then_some(invocation.arguments[0].clone())
    }

    pub(crate) fn intent_action(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 1 {
            return None;
        }

        instance_field_owner_key(&invocation.arguments[0])?;

        Some(
            self.read_stored_instance_field(&invocation.arguments[0], &intent_action_field())
                .unwrap_or(DexValue::Null),
        )
    }

    pub(crate) fn parse_uri(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 1 {
            return None;
        }

        let DexValue::String(uri_string) = &invocation.arguments[0] else {
            return None;
        };

        let uri = self.allocate_object("Landroid/net/Uri;".to_owned());
        self.write_stored_instance_field(
            &uri,
            &uri_string_field(),
            DexValue::String(uri_string.clone()),
        )
        .then_some(uri)
    }

    fn uri_text(&self, value: &DexValue) -> Option<String> {
        match self.read_stored_instance_field(value, &uri_string_field())? {
            DexValue::String(text) => Some(text.to_string()),
            _ => None,
        }
    }

    // cite: frameworks-base Uri.java#getScheme, getQuery, getFragment, getHost, getPath
    fn uri_component(&self, invocation: &DexInvocation, component: &str) -> Option<DexValue> {
        let text = self.uri_text(invocation.arguments.first()?)?;
        let (without_fragment, fragment) = match text.split_once('#') {
            Some((rest, fragment)) => (rest, Some(fragment)),
            None => (text.as_str(), None),
        };
        let (without_query, query) = match without_fragment.split_once('?') {
            Some((rest, query)) => (rest, Some(query)),
            None => (without_fragment, None),
        };
        let (scheme, after_scheme) = match without_query.split_once(':') {
            Some((scheme, rest)) => (Some(scheme), rest),
            None => (None, without_query),
        };
        let (authority, path) = if let Some(rest) = after_scheme.strip_prefix("//") {
            match rest.find('/') {
                Some(index) => (Some(&rest[..index]), &rest[index..]),
                None => (Some(rest), ""),
            }
        } else {
            (None, after_scheme)
        };

        let value = match component {
            "scheme" => scheme.map(str::to_owned),
            "query" => query.map(str::to_owned),
            "fragment" => fragment.map(str::to_owned),
            "authority" | "host" => authority.map(str::to_owned),
            "path" => Some(path.to_owned()),
            "lastPathSegment" => path
                .split('/')
                .filter(|segment| !segment.is_empty())
                .next_back()
                .map(str::to_owned),
            _ => return None,
        };

        Some(match value {
            Some(text) => DexValue::String(std::rc::Rc::from(text)),
            None => DexValue::Null,
        })
    }

    // cite: frameworks-base Uri.java#getPathSegments
    fn uri_path_segments(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let DexValue::String(path) = self.uri_component(invocation, "path")? else {
            return Some(self.allocate_tracked_list(Vec::new()));
        };
        let segments: Vec<DexValue> = path
            .split('/')
            .filter(|segment| !segment.is_empty())
            .map(|segment| DexValue::String(std::rc::Rc::from(segment.to_owned())))
            .collect();

        Some(self.allocate_tracked_list(segments))
    }

    fn allocate_tracked_list(&self, values: Vec<DexValue>) -> DexValue {
        let list = self.allocate_object("Ljava/util/ArrayList;".to_owned());
        self.runtime
            .borrow_mut()
            .framework
            .collections
            .list_entries
            .insert(map_identity_key(&list), values);

        list
    }

    // cite: frameworks-base Uri.java#getQueryParameterNames, getQueryParameters
    fn uri_query_pairs(&self, invocation: &DexInvocation) -> Option<Vec<(String, String)>> {
        let query = match self.uri_component(invocation, "query")? {
            DexValue::String(query) => query,
            _ => return Some(Vec::new()),
        };

        Some(
            query
                .split('&')
                .filter(|pair| !pair.is_empty())
                .map(|pair| match pair.split_once('=') {
                    Some((name, value)) => (name.to_owned(), value.to_owned()),
                    None => (pair.to_owned(), String::new()),
                })
                .collect(),
        )
    }

    fn uri_to_string(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 1 {
            return None;
        }

        let value =
            self.read_stored_instance_field(&invocation.arguments[0], &uri_string_field())?;

        match value {
            DexValue::String(_) => Some(value),
            DexValue::Uninitialized
            | DexValue::Null
            | DexValue::Int(_)
            | DexValue::Long(_)
            | DexValue::Float(_)
            | DexValue::Object(_)
            | DexValue::Reference(_) => None,
        }
    }

    fn start_activity_target_class(&self, invocation: &DexInvocation) -> Option<String> {
        if invocation.arguments.len() < 2 {
            return None;
        }

        let target_class = self
            .read_stored_instance_field(&invocation.arguments[1], &intent_target_class_field())?;
        class_reference_descriptor_from_value(&target_class).map(ToOwned::to_owned)
    }

    fn start_activity_from_intent(&self, invocation: &DexInvocation, depth: usize) -> Result<()> {
        if let Some(target) = self.start_activity_target_class(invocation) {
            self.start_activity_on_create(&target, depth + 1)?;
            return Ok(());
        }

        self.enqueue_host_action_for_implicit_intent(invocation)
    }

    fn enqueue_host_action_for_implicit_intent(&self, invocation: &DexInvocation) -> Result<()> {
        let Some(intent) = invocation.arguments.get(1) else {
            return Err(WinedroidError::new(
                "Context.startActivity expected an Intent argument",
            ));
        };
        let Some(DexValue::String(action)) =
            self.read_stored_instance_field(intent, &intent_action_field())
        else {
            return Err(WinedroidError::new(
                "Context.startActivity only supports explicit class Intents or ACTION_VIEW web Intents right now\nnext missing primitive: Android implicit Intent activity resolution",
            ));
        };

        if action != std::rc::Rc::from(ANDROID_INTENT_ACTION_VIEW) {
            return Err(WinedroidError::new(format!(
                "Context.startActivity implicit Intent action is not implemented\naction: {action}\nnext missing primitive: Android implicit Intent activity resolution"
            )));
        }

        let Some(uri) = self.read_stored_instance_field(intent, &intent_data_uri_field()) else {
            return Err(WinedroidError::new(
                "ACTION_VIEW Intent is missing a data Uri\nnext missing primitive: Android implicit Intent activity resolution",
            ));
        };
        let Some(DexValue::String(url)) =
            self.read_stored_instance_field(&uri, &uri_string_field())
        else {
            return Err(WinedroidError::new(
                "ACTION_VIEW Intent data Uri has no parsed string\nnext missing primitive: Android Uri runtime storage",
            ));
        };

        if !is_host_browser_url(&url) {
            return Err(WinedroidError::new(format!(
                "ACTION_VIEW Intent data is not a web URL\nurl: {url}\nnext missing primitive: Android non-browser ACTION_VIEW handling"
            )));
        }

        self.enqueue_host_action(DexHostAction::OpenBrowser {
            url: url.to_string(),
        });
        Ok(())
    }

    pub(crate) fn add_intent_filter_action(&self, invocation: &DexInvocation) -> Option<()> {
        if invocation.arguments.len() != 2 {
            return None;
        }

        let filter_key = map_identity_key(&invocation.arguments[0]);
        let DexValue::String(action) = &invocation.arguments[1] else {
            return None;
        };

        self.runtime
            .borrow_mut()
            .framework
            .app
            .intent_filter_actions
            .entry(filter_key)
            .or_default()
            .push(action.clone().to_string());

        Some(())
    }

    pub(crate) fn intent_filter_action_count(&self, invocation: &DexInvocation) -> Option<i32> {
        if invocation.arguments.len() != 1 {
            return None;
        }

        let filter_key = map_identity_key(&invocation.arguments[0]);
        let count = self
            .runtime
            .borrow()
            .framework
            .app
            .intent_filter_actions
            .get(&filter_key)
            .map(Vec::len)
            .unwrap_or(0);

        i32::try_from(count).ok()
    }

    pub(crate) fn recycler_view_set_adapter(&self, invocation: &DexInvocation) -> Option<()> {
        if invocation.arguments.len() != 2 {
            return None;
        }

        let field = DexFieldId {
            class_descriptor: "Landroidx/recyclerview/widget/RecyclerView;".to_owned(),
            type_descriptor: "Landroidx/recyclerview/widget/RecyclerView$Adapter;".to_owned(),
            name: "mAdapter".to_owned(),
        };

        self.write_stored_instance_field(
            &invocation.arguments[0],
            &field,
            invocation.arguments[1].clone(),
        )
        .then_some(())
    }

    pub(crate) fn tab_layout_new_tab(&self) -> DexValue {
        let mut runtime = self.runtime.borrow_mut();
        let id = runtime.heap.next_object_id;
        runtime.heap.next_object_id += 1;

        DexValue::Reference(std::rc::Rc::from(format!(
            "Lcom/google/android/material/tabs/TabLayout$Tab;:{id}"
        )))
    }
}

struct DexRunInvocationHandler<'a> {
    program: &'a DexProgram,
    current_dex_file_index: usize,
    current_class_descriptor: Option<Rc<str>>,
    depth: usize,
}

impl DexRunInvocationHandler<'_> {
    fn materialize_adapter_view(&self, adapter_view: &DexValue, adapter: &DexValue) -> Result<()> {
        let proto = |return_type: &str, parameters: &[&str]| {
            let shorty: String = std::iter::once(type_shorty(return_type))
                .chain(parameters.iter().map(|parameter| type_shorty(parameter)))
                .collect();
            dex::DexProto {
                shorty,
                return_type: return_type.to_owned(),
                parameters: parameters
                    .iter()
                    .map(|parameter| (*parameter).to_owned())
                    .collect(),
            }
        };

        let count = match self.program.dispatch_object_value_method(
            adapter,
            "getCount",
            proto("I", &[]),
            Vec::new(),
            "AdapterView row count",
            self.depth,
        )? {
            DexValue::Int(count) => count.max(0),
            _ => 0,
        };

        self.program.clear_view_group_children(adapter_view);
        let adapter_view_id = self.program.view_id_from_value(adapter_view);
        if let Some(adapter_view_id) = adapter_view_id {
            self.program.clear_adapter_item_clicks(adapter_view_id);
        }
        let mut captured_rows = Vec::new();
        let mut item_layout_id = None;
        for position in 0..count {
            let view = self.program.dispatch_object_value_method(
                adapter,
                "getView",
                proto(
                    "Landroid/view/View;",
                    &["I", "Landroid/view/View;", "Landroid/view/ViewGroup;"],
                ),
                vec![
                    DexValue::Int(position),
                    DexValue::Null,
                    adapter_view.clone(),
                ],
                "AdapterView row view",
                self.depth,
            )?;
            if dex_value_is_object_like(&view) {
                if let Some(layout_id) = self.program.row_view_layout_id(&view) {
                    item_layout_id.get_or_insert(layout_id);
                    let mut row = self.program.capture_adapter_row(&view, layout_id)?;
                    if let Some(adapter_view_id) = adapter_view_id {
                        row.click_id = self.program.register_adapter_item_click(
                            adapter_view,
                            adapter_view_id,
                            position,
                        );
                    }
                    captured_rows.push(row);
                }
                self.program.append_view_child(adapter_view, &view);
            }
        }

        match (adapter_view_id, item_layout_id) {
            (Some(adapter_view_id), Some(item_layout_id)) if !captured_rows.is_empty() => {
                self.program.store_adapter_rows(DexAdapterRows {
                    adapter_view_id,
                    item_layout_id,
                    rows: captured_rows,
                });
            }
            (Some(adapter_view_id), _) => self.program.clear_adapter_rows(adapter_view_id),
            _ => {}
        }

        Ok(())
    }

    fn invoke_receiver_dispatched_method(
        &self,
        method: &DexMethodId,
        invocation: &DexInvocation,
        records_menu_inflate: bool,
    ) -> Result<Option<DexInvocationResult>> {
        let Some(receiver_descriptor) = receiver_dispatch_descriptor(invocation) else {
            return Ok(None);
        };

        let method_key = method_cache_key(self.current_dex_file_index, invocation.method_index);
        let cached = object_receiver_dispatch_descriptor(invocation).and_then(|receiver| {
            self.program
                .caches
                .borrow()
                .virtual_resolved_methods
                .get(&method_key)
                .and_then(|by_receiver| by_receiver.get(receiver))
                .cloned()
        });
        let resolved = match cached {
            Some(resolved) => Some(resolved),
            None => {
                let resolved = self
                    .program
                    .resolve_exact_method_in_class_hierarchy(receiver_descriptor, method)?;
                if let (Some(cache_receiver), Some(resolved)) =
                    (object_receiver_dispatch_descriptor(invocation), &resolved)
                {
                    self.program
                        .caches
                        .borrow_mut()
                        .virtual_resolved_methods
                        .entry(method_key)
                        .or_default()
                        .insert(cache_receiver.to_owned(), resolved.clone());
                }
                resolved
            }
        };

        if let Some(resolved) = resolved {
            if let Some(result) = self.invoke_resolved_intrinsic(&resolved, invocation)? {
                if records_menu_inflate {
                    self.program.sync_inflated_menu_items(invocation)?;
                }
                return Ok(Some(result));
            }
            let result = self.program.execute_method(
                None,
                &resolved,
                Some(&invocation.arguments),
                self.depth + 1,
            )?;
            if records_menu_inflate {
                self.program.sync_inflated_menu_items(invocation)?;
            }
            return Ok(Some(invocation_result_from_execution(result)));
        }

        if invocation.kind != DexInvokeKind::Interface {
            return Ok(None);
        }

        if let Some(resolved) = self
            .program
            .resolve_interface_method_in_class_hierarchy(receiver_descriptor, method)?
        {
            if let Some(result) = self.invoke_resolved_intrinsic(&resolved, invocation)? {
                if records_menu_inflate {
                    self.program.sync_inflated_menu_items(invocation)?;
                }
                return Ok(Some(result));
            }
            let result = self.program.execute_method(
                None,
                &resolved,
                Some(&invocation.arguments),
                self.depth + 1,
            )?;
            if records_menu_inflate {
                self.program.sync_inflated_menu_items(invocation)?;
            }
            return Ok(Some(invocation_result_from_execution(result)));
        }

        Ok(None)
    }

    fn invoke_receiver_intrinsic_only(
        &self,
        dex_file_index: usize,
        method_index: u32,
        kind: DexInvokeKind,
        arguments: Vec<DexValue>,
    ) -> Result<Option<DexInvocationResult>> {
        let method = self.program.method_id(dex_file_index, method_index)?;
        let invocation = DexInvocation {
            kind,
            range: false,
            method_index,
            argument_registers: Default::default(),
            arguments: arguments.into_iter().collect(),
        };
        let Some(receiver_descriptor) = receiver_dispatch_descriptor(&invocation) else {
            return Ok(None);
        };

        let method_key = method_cache_key(dex_file_index, method_index);
        let cached = self
            .program
            .caches
            .borrow()
            .virtual_resolved_methods
            .get(&method_key)
            .and_then(|by_receiver| by_receiver.get(receiver_descriptor))
            .cloned();
        let resolved = match cached {
            Some(resolved) => Some(resolved),
            None => {
                let resolved = self
                    .program
                    .resolve_exact_method_in_class_hierarchy(receiver_descriptor, &method)?;
                if let Some(resolved) = &resolved {
                    self.program
                        .caches
                        .borrow_mut()
                        .virtual_resolved_methods
                        .entry(method_key)
                        .or_default()
                        .insert(receiver_descriptor.to_owned(), resolved.clone());
                }
                resolved
            }
        };

        if let Some(resolved) = resolved {
            return self.invoke_resolved_intrinsic(&resolved, &invocation);
        }

        if kind != DexInvokeKind::Interface {
            return Ok(None);
        }

        let Some(resolved) = self
            .program
            .resolve_interface_method_in_class_hierarchy(receiver_descriptor, &method)?
        else {
            return Ok(None);
        };

        self.invoke_resolved_intrinsic(&resolved, &invocation)
    }

    fn append_string_builder_object(&self, invocation: &DexInvocation) -> Result<DexValue> {
        if invocation.arguments.len() != 2 {
            return Err(WinedroidError::new(format!(
                "StringBuilder.append(Object) expected 2 arguments, got {}",
                invocation.arguments.len()
            )));
        }

        let builder = invocation.arguments[0].clone();
        let appended = self.string_value_of_object(&invocation.arguments[1])?;

        self.program
            .append_string_builder_text(builder, &appended)
            .ok_or_else(|| {
                WinedroidError::new(
                    "StringBuilder.append(Object) could not append to builder state",
                )
            })
    }

    fn string_value_of_object(&self, value: &DexValue) -> Result<String> {
        match value {
            DexValue::String(value) => return Ok(value.clone().to_string()),
            DexValue::Null | DexValue::Int(0) => return Ok("null".to_owned()),
            DexValue::Object(_) | DexValue::Reference(_) => {}
            DexValue::Uninitialized | DexValue::Int(_) | DexValue::Long(_) | DexValue::Float(_) => {
                return Err(WinedroidError::new(format!(
                    "StringBuilder.append(Object) requires an object-like value\nargument: {value}"
                )));
            }
        }

        let to_string = DexMethodId {
            class_descriptor: "Ljava/lang/Object;".to_owned(),
            name: "toString".to_owned(),
            proto: dex::DexProto {
                shorty: "L".to_owned(),
                return_type: "Ljava/lang/String;".to_owned(),
                parameters: Vec::new(),
            },
        };
        let to_string_invocation = DexInvocation {
            kind: DexInvokeKind::Virtual,
            range: false,
            method_index: 0,
            argument_registers: Default::default(),
            arguments: smallvec::smallvec![value.clone()],
        };

        if let Some(result) =
            self.invoke_receiver_dispatched_method(&to_string, &to_string_invocation, false)?
        {
            return self.string_from_to_string_result(value, result);
        }

        self.program.object_value_to_string(value).ok_or_else(|| {
            WinedroidError::new(format!(
                "StringBuilder.append(Object) could not stringify object\nargument: {value}"
            ))
        })
    }

    fn string_from_to_string_result(
        &self,
        receiver: &DexValue,
        result: DexInvocationResult,
    ) -> Result<String> {
        match result {
            DexInvocationResult::RawValue(value) => {
                self.string_from_to_string_result(receiver, DexInvocationResult::Value(value.into_value()?))
            }
            DexInvocationResult::Value(DexValue::String(value)) => Ok(value.to_string()),
            DexInvocationResult::Value(DexValue::Null) => Ok("null".to_owned()),
            DexInvocationResult::Value(value) => self
                .program
                .char_sequence_text(&value)
                .or_else(|| self.program.object_value_to_string(&value))
                .ok_or_else(|| {
                    WinedroidError::new(format!(
                        "Object.toString returned a non-string value\nreceiver: {receiver}\nvalue: {value}"
                    ))
                }),
            DexInvocationResult::Void => Err(WinedroidError::new(format!(
                "Object.toString returned void\nreceiver: {receiver}"
            ))),
            DexInvocationResult::Throw(exception) => Err(WinedroidError::new(format!(
                "Object.toString threw while appending to StringBuilder\nreceiver: {receiver}\nexception: {exception}"
            ))),
            DexInvocationResult::Parked(execution) => {
                self.program.discard_parked_execution(&execution);
                Err(WinedroidError::new(format!(
                    "Object.toString parked while appending to StringBuilder\nreceiver: {receiver}"
                )))
            }
        }
    }

    // cite: libcore Thread.java#start
    fn start_thread(&self, invocation: &DexInvocation) -> Result<()> {
        if invocation.arguments.len() != 1 {
            return Err(WinedroidError::new(format!(
                "Thread.start expected receiver only, got {} arguments",
                invocation.arguments.len()
            )));
        }

        self.program.thread_start(invocation).ok_or_else(|| {
            WinedroidError::new("Thread.start requires an object-backed Thread receiver")
        })?;

        let thread = invocation.arguments[0].clone();
        self.program
            .runtime
            .borrow_mut()
            .post_main_thread_task(MainThreadTask::StartThread { thread });

        Ok(())
    }

    // cite: frameworks-base Dialog.java#show, dispatchOnCreate, onStart
    // cite: frameworks-base WindowManagerGlobal.java#addView
    fn dispatch_dialog_lifecycle_method(
        &self,
        dialog: &DexValue,
        method_name: &str,
        proto_descriptor: &str,
    ) -> Result<()> {
        let Some(class_descriptor) = value_class_descriptor(dialog) else {
            return Ok(());
        };
        let (shorty, return_type, parameters) = match proto_descriptor {
            "()V" => ("V".to_owned(), "V".to_owned(), Vec::new()),
            "(Landroid/os/Bundle;)V" => (
                "VL".to_owned(),
                "V".to_owned(),
                vec!["Landroid/os/Bundle;".to_owned()],
            ),
            _ => return Ok(()),
        };
        let method = DexMethodId {
            class_descriptor: class_descriptor.to_owned(),
            name: method_name.to_owned(),
            proto: crate::dex::DexProto {
                shorty,
                return_type,
                parameters,
            },
        };
        let Some(resolved) = self
            .program
            .resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
        else {
            return Ok(());
        };

        let arguments: Vec<DexValue> = match proto_descriptor {
            "(Landroid/os/Bundle;)V" => vec![dialog.clone(), DexValue::Null],
            _ => vec![dialog.clone()],
        };
        let result =
            self.program
                .execute_method(None, &resolved, Some(&arguments), self.depth + 1)?;

        match result {
            DexExecutionResult::Void => Ok(()),
            DexExecutionResult::Int(_)
            | DexExecutionResult::Value(_)
            | DexExecutionResult::Throw(_) => Err(WinedroidError::new(format!(
                "Dialog lifecycle method did not return void\nmethod: {}\nresult: {result}",
                resolved.method.display_signature()
            ))),
            DexExecutionResult::Parked(execution) => {
                self.program.discard_parked_execution(&execution);
                Err(WinedroidError::new(format!(
                    "Dialog lifecycle method did not return void\nmethod: {}\nresult: parked",
                    resolved.method.display_signature()
                )))
            }
        }
    }

    fn dialog_show_runtime_view(&self, invocation: &DexInvocation) -> Result<()> {
        // cite: frameworks-base Dialog.java#show
        let dialog = invocation.arguments[0].clone();
        let lifecycle = self
            .dispatch_dialog_lifecycle_method(&dialog, "onCreate", "(Landroid/os/Bundle;)V")
            .and_then(|()| self.dispatch_dialog_lifecycle_method(&dialog, "onStart", "()V"));
        if lifecycle.is_err() {
            self.program
                .dialog_show_with_overlay(invocation, true)
                .ok_or_else(|| WinedroidError::new("Dialog.show() received invalid arguments"))?;
            return Ok(());
        }

        let content_view = self.program.dialog_content_view(invocation);

        self.program
            .dialog_show_with_overlay(invocation, content_view.is_none())
            .ok_or_else(|| WinedroidError::new("Dialog.show() received invalid arguments"))?;

        let Some(content_view) = content_view else {
            return Ok(());
        };

        let was_attached = self.program.view_value_is_attached_to_window(&content_view);
        self.program.register_runtime_view_root(&content_view);

        if !was_attached && self.program.view_value_is_attached_to_window(&content_view) {
            self.program
                .dispatch_view_attached_to_window(&content_view, self.depth)?;
        }

        Ok(())
    }

    // cite: frameworks-base Dialog.java#dismiss, dismissDialog
    fn dialog_dismiss_runtime_view(&self, invocation: &DexInvocation) -> Result<()> {
        if invocation.arguments.is_empty() {
            return Err(WinedroidError::new(
                "Dialog.dismiss() expected a receiver argument",
            ));
        }
        let dialog = invocation.arguments[0].clone();

        self.dispatch_dialog_lifecycle_method(&dialog, "onStop", "()V")?;

        let content_view = self.program.dialog_content_view(invocation);
        self.program
            .dialog_dismiss(invocation, content_view.as_ref())
            .ok_or_else(|| WinedroidError::new("Dialog.dismiss() received invalid arguments"))?;

        if let Some(listener) = self.program.dialog_on_dismiss_listener(&dialog) {
            if dex_value_is_object_like(&listener) {
                let Some(class_descriptor) = value_class_descriptor(&listener) else {
                    return Ok(());
                };
                let method = DexMethodId {
                    class_descriptor: class_descriptor.to_owned(),
                    name: "onDismiss".to_owned(),
                    proto: crate::dex::DexProto {
                        shorty: "VL".to_owned(),
                        return_type: "V".to_owned(),
                        parameters: vec!["Landroid/content/DialogInterface;".to_owned()],
                    },
                };
                if let Some(resolved) = self
                    .program
                    .resolve_exact_method_in_class_hierarchy(class_descriptor, &method)?
                {
                    let result = self.program.execute_method(
                        None,
                        &resolved,
                        Some(&[listener, dialog]),
                        self.depth + 1,
                    )?;
                    match result {
                        DexExecutionResult::Void => {}
                        DexExecutionResult::Parked(execution) => {
                            self.program.discard_parked_execution(&execution);
                            return Err(WinedroidError::new(
                                "Dialog.OnDismissListener parked without a guest-thread scheduler",
                            ));
                        }
                        result => {
                            return Err(WinedroidError::new(format!(
                                "Dialog.OnDismissListener did not complete normally\nresult: {result}"
                            )));
                        }
                    }
                }
            }
        }

        Ok(())
    }

    fn activity_set_content_view_runtime_view(&self, invocation: &DexInvocation) -> Result<()> {
        let Some(view) = invocation.arguments.get(1).cloned() else {
            return Err(WinedroidError::new(format!(
                "Activity.setContentView(View) expected a view argument, got {} arguments",
                invocation.arguments.len()
            )));
        };
        let was_attached = self.program.view_value_is_attached_to_window(&view);

        self.program
            .activity_set_content_view(invocation)
            .ok_or_else(|| {
                WinedroidError::new("Activity.setContentView(View) received invalid arguments")
            })?;

        if !was_attached && self.program.view_value_is_attached_to_window(&view) {
            self.program
                .dispatch_view_attached_to_window(&view, self.depth)?;
        }

        Ok(())
    }

    fn view_group_add_view_runtime_child(
        &self,
        method: &DexMethodId,
        invocation: &DexInvocation,
    ) -> Result<()> {
        let Some(child) = invocation.arguments.get(1).cloned() else {
            return Err(WinedroidError::new(format!(
                "ViewGroup.addView expected a child view argument, got {} arguments",
                invocation.arguments.len()
            )));
        };
        let was_attached = self.program.view_value_is_attached_to_window(&child);
        let stored = match method.proto.descriptor().as_str() {
            "(Landroid/view/View;)V" => self.program.view_group_add_view(invocation),
            "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V" => self
                .program
                .view_group_add_view_with_layout_params(invocation),
            "(Landroid/view/View;I)V" => {
                self.program.view_group_add_view_at_index(invocation, false)
            }
            "(Landroid/view/View;ILandroid/view/ViewGroup$LayoutParams;)V" => {
                self.program.view_group_add_view_at_index(invocation, true)
            }
            descriptor => {
                return Err(WinedroidError::new(format!(
                    "unsupported ViewGroup.addView descriptor in attach dispatch: {descriptor}"
                )));
            }
        };

        stored
            .ok_or_else(|| WinedroidError::new("ViewGroup.addView received invalid arguments"))?;

        if !was_attached && self.program.view_value_is_attached_to_window(&child) {
            self.program
                .dispatch_view_attached_to_window(&child, self.depth)?;
        }

        Ok(())
    }

    pub(crate) fn view_group_remove_all_views(&self, invocation: &DexInvocation) -> Result<()> {
        self.program
            .view_group_remove_all_views(invocation)
            .ok_or_else(|| {
                WinedroidError::new("ViewGroup.removeAllViews received invalid arguments")
            })
    }

    fn view_group_draw_child(&self, invocation: &DexInvocation) -> Result<i32> {
        if !matches!(invocation.arguments.len(), 4 | 5) {
            return Err(WinedroidError::new(format!(
                "ViewGroup.drawChild expected receiver, Canvas, child View, and drawing time; got {} arguments",
                invocation.arguments.len()
            )));
        }

        let canvas = &invocation.arguments[1];
        let child = &invocation.arguments[2];
        if !dex_value_is_object_like(&invocation.arguments[0])
            || !dex_value_is_object_like(canvas)
            || !dex_value_is_object_like(child)
        {
            return Err(WinedroidError::new(format!(
                "ViewGroup.drawChild requires object-backed receiver, Canvas, and child View\nreceiver: {}\ncanvas: {}\nchild: {}",
                invocation.arguments[0], canvas, child
            )));
        }

        self.program
            .dispatch_runtime_view_draw(child, canvas, self.depth + 1)?;

        Ok(1)
    }
}

impl DexProgram {
    pub(crate) fn main_thread_uptime_millis(&self) -> i64 {
        self.runtime.borrow().vm.main_thread_uptime_millis
    }

    pub(crate) fn current_wall_clock_millis(&self) -> i64 {
        self.runtime.borrow().current_wall_clock_millis()
    }

    pub(crate) fn next_heap_object_id(&self) -> u64 {
        let mut runtime = self.runtime.borrow_mut();
        let id = runtime.heap.next_object_id;
        runtime.heap.next_object_id += 1;
        id
    }

    // cite: frameworks-base Activity.java#runOnUiThread
    pub(crate) fn activity_run_on_ui_thread(
        &self,
        invocation: &DexInvocation,
        depth: usize,
    ) -> Result<()> {
        if invocation.arguments.len() != 2 {
            return Err(WinedroidError::new(format!(
                "Activity.runOnUiThread expected 2 arguments, got {}",
                invocation.arguments.len()
            )));
        }

        let runnable = invocation.arguments[1].clone();
        if !self.current_guest_thread_is_main() {
            self.runtime.borrow_mut().post_handler_runnable(
                MAIN_THREAD_HANDLER_KEY.to_owned(),
                runnable,
                0,
                false,
            );
            return Ok(());
        }

        self.run_runnable_at_depth(runnable, "Activity.runOnUiThread", depth)
    }

    pub(crate) fn run_runnable_at_depth(
        &self,
        runnable: DexValue,
        context: &str,
        depth: usize,
    ) -> Result<()> {
        let Some(class_descriptor) = value_class_descriptor(&runnable) else {
            return Err(WinedroidError::new(format!(
                "{context} requires an object-backed Runnable\nargument: {runnable}"
            )));
        };
        let run_method = DexMethodId {
            class_descriptor: class_descriptor.to_owned(),
            name: "run".to_owned(),
            proto: crate::dex::DexProto {
                shorty: "V".to_owned(),
                return_type: "V".to_owned(),
                parameters: Vec::new(),
            },
        };
        let Some(resolved) =
            self.resolve_exact_method_in_class_hierarchy(class_descriptor, &run_method)?
        else {
            return Err(WinedroidError::new(format!(
                "{context} Runnable.run() was not found\nrunnable class: {class_descriptor}"
            )));
        };
        let result = self.execute_method(None, &resolved, Some(&[runnable]), depth + 1)?;

        match result {
            DexExecutionResult::Void => Ok(()),
            DexExecutionResult::Throw(exception) => Err(WinedroidError::new(format!(
                "{context} Runnable.run() threw uncaught {}",
                self.describe_uncaught_throw(&exception)
            ))),
            DexExecutionResult::Int(_) | DexExecutionResult::Value(_) => Err(WinedroidError::new(
                format!("{context} Runnable.run() did not complete normally"),
            )),
            DexExecutionResult::Parked(execution) => {
                self.discard_parked_execution(&execution);
                Err(WinedroidError::new(format!(
                    "{context} Runnable.run() did not complete normally"
                )))
            }
        }
    }
}

// cite: art interpreter_common.h#DoInvoke, FindMethodToCall
// cite: art class_linker-inl.h#ResolveMethod
fn invoke_uncached_code_from_frame(
    handler: &mut DexRunInvocationHandler<'_>,
    invocation: &DexInvocationFrame<'_>,
    method_key: MethodCacheKey,
) -> Result<Option<DexInvocationResult>> {
    let method = handler
        .program
        .method_id(handler.current_dex_file_index, invocation.method_index())?;

    if is_menu_inflater_inflate_method(&method) || records_content_view_method(&method) {
        return Ok(None);
    }
    if let Some(result) = invoke_frame_runtime_contract(handler, invocation, &method)? {
        return Ok(Some(result));
    }
    if frame_invocation_requires_materialized_runtime_contract(&method.class_descriptor) {
        return Ok(None);
    }

    match invocation.kind() {
        DexInvokeKind::Static | DexInvokeKind::Direct => {
            let resolved = match handler.program.resolve_exact_method(&method)? {
                Some(resolved) => Some(resolved),
                None => handler
                    .program
                    .resolve_exact_method_in_class_hierarchy(&method.class_descriptor, &method)?,
            };
            let Some(resolved) = resolved else {
                return Ok(None);
            };
            invoke_resolved_code_from_frame(handler, invocation, method_key, None, resolved)
        }
        DexInvokeKind::Super => {
            let Some(resolved) = handler
                .program
                .resolve_exact_method_in_class_hierarchy(&method.class_descriptor, &method)?
            else {
                return Ok(None);
            };
            invoke_resolved_code_from_frame(handler, invocation, method_key, None, resolved)
        }
        DexInvokeKind::Virtual | DexInvokeKind::Interface => {
            let Some(receiver_descriptor) = invocation.argument_class_descriptor(0)? else {
                return Ok(None);
            };
            let resolved = handler
                .program
                .resolve_exact_method_in_class_hierarchy(receiver_descriptor, &method)?;
            let resolved = if resolved.is_some() || invocation.kind() != DexInvokeKind::Interface {
                resolved
            } else {
                handler
                    .program
                    .resolve_interface_method_in_class_hierarchy(receiver_descriptor, &method)?
            };
            let Some(resolved) = resolved else {
                return Ok(None);
            };
            invoke_resolved_code_from_frame(
                handler,
                invocation,
                method_key,
                Some(receiver_descriptor),
                resolved,
            )
        }
    }
}

fn invoke_resolved_code_from_frame(
    handler: &mut DexRunInvocationHandler<'_>,
    invocation: &DexInvocationFrame<'_>,
    method_key: MethodCacheKey,
    receiver_descriptor: Option<&str>,
    resolved: Rc<ResolvedMethod>,
) -> Result<Option<DexInvocationResult>> {
    if resolved.encoded_method.code_offset == 0 {
        return Ok(None);
    }

    let direct_kind = matches!(
        invocation.kind(),
        DexInvokeKind::Static | DexInvokeKind::Direct
    );
    let null_assert_arg = if direct_kind {
        handler
            .program
            .code_item(&resolved)
            .ok()
            .and_then(|code| detect_null_assert_arg(handler.program, &resolved, &code))
    } else {
        None
    };
    if let Some(arg_index) = null_assert_arg {
        if null_assert_shortcut_applies(invocation, &resolved, arg_index)? {
            cache_resolved_frame_code_method(
                handler,
                method_key,
                receiver_descriptor,
                &resolved,
                Some(arg_index),
                direct_kind,
            );
            return Ok(Some(DexInvocationResult::Void));
        }
    }

    if let Some(intrinsic) = handler.program.method_intrinsic(&resolved)? {
        if let Some(result) =
            handler.invoke_resolved_intrinsic_from_frame(&resolved, intrinsic, invocation)?
        {
            cache_resolved_frame_code_method(
                handler,
                method_key,
                receiver_descriptor,
                &resolved,
                None,
                direct_kind,
            );
            return Ok(Some(result));
        }
    }

    cache_resolved_frame_code_method(
        handler,
        method_key,
        receiver_descriptor,
        &resolved,
        null_assert_arg,
        direct_kind,
    );
    let result = handler.program.execute_method_from_invocation_frame(
        &resolved,
        invocation,
        handler.depth + 1,
    )?;
    Ok(Some(invocation_result_from_execution(result)))
}

fn cache_resolved_frame_code_method(
    handler: &mut DexRunInvocationHandler<'_>,
    method_key: MethodCacheKey,
    receiver_descriptor: Option<&str>,
    resolved: &Rc<ResolvedMethod>,
    null_assert_arg: Option<usize>,
    direct_kind: bool,
) {
    if direct_kind {
        let mut caches = handler.program.caches.borrow_mut();
        caches.direct_code_methods.insert(method_key);
        caches
            .direct_resolved_methods
            .insert(method_key, resolved.clone());
        caches.null_assert_args.insert(method_key, null_assert_arg);
        return;
    }

    if let Some(receiver_descriptor) = receiver_descriptor {
        let mut caches = handler.program.caches.borrow_mut();
        caches
            .virtual_resolved_methods
            .entry(method_key)
            .or_default()
            .insert(receiver_descriptor.to_owned(), resolved.clone());
        caches
            .virtual_code_methods
            .entry(method_key)
            .or_default()
            .insert(receiver_descriptor.to_owned());
    }
}

fn invoke_frame_runtime_contract(
    handler: &mut DexRunInvocationHandler<'_>,
    invocation: &DexInvocationFrame<'_>,
    method: &DexMethodId,
) -> Result<Option<DexInvocationResult>> {
    if method.class_descriptor == "Ljava/util/Random;" && method.name == "nextInt" {
        if method.proto.descriptor_is("()I") {
            // cite: libcore Random.java#nextInt, next
            let Some(value) = handler.program.random_next_unbounded_int(invocation)? else {
                return Ok(None);
            };
            return Ok(Some(DexInvocationResult::RawValue(
                DexPendingResult::from_value(DexValue::Int(value)),
            )));
        }
        if method.proto.descriptor_is("(I)I") {
            // cite: libcore Random.java#nextInt, next
            let Some(value) = handler.program.random_next_int(invocation)? else {
                return Ok(None);
            };
            return Ok(Some(DexInvocationResult::RawValue(
                DexPendingResult::from_value(DexValue::Int(value)),
            )));
        }
    }

    if method.class_descriptor == "Ljava/util/ArrayDeque;" {
        if method.name == "offer" && method.proto.descriptor_is("(Ljava/lang/Object;)Z") {
            // cite: libcore ArrayDeque.java#offer, offerLast, addLast
            let Some(()) = handler.program.array_deque_add_last(invocation)? else {
                return Ok(None);
            };
            return Ok(Some(DexInvocationResult::RawValue(
                DexPendingResult::from_value(DexValue::Int(1)),
            )));
        }
        if method.name == "offerLast" && method.proto.descriptor_is("(Ljava/lang/Object;)Z") {
            // cite: libcore ArrayDeque.java#offerLast, addLast
            let Some(()) = handler.program.array_deque_add_last(invocation)? else {
                return Ok(None);
            };
            return Ok(Some(DexInvocationResult::RawValue(
                DexPendingResult::from_value(DexValue::Int(1)),
            )));
        }
        if method.name == "add" && method.proto.descriptor_is("(Ljava/lang/Object;)Z") {
            // cite: libcore ArrayDeque.java#add, addLast
            let Some(()) = handler.program.array_deque_add_last(invocation)? else {
                return Ok(None);
            };
            return Ok(Some(DexInvocationResult::RawValue(
                DexPendingResult::from_value(DexValue::Int(1)),
            )));
        }
        if method.name == "addLast" && method.proto.descriptor_is("(Ljava/lang/Object;)V") {
            // cite: libcore ArrayDeque.java#addLast
            let Some(()) = handler.program.array_deque_add_last(invocation)? else {
                return Ok(None);
            };
            return Ok(Some(DexInvocationResult::Void));
        }
    }

    Ok(None)
}

fn frame_invocation_requires_materialized_runtime_contract(class_descriptor: &str) -> bool {
    class_descriptor.starts_with("Ljava/")
        || class_descriptor.starts_with("Ljavax/")
        || class_descriptor.starts_with("Landroid/")
        || class_descriptor.starts_with("Ldalvik/")
        || class_descriptor.starts_with("Lorg/xml/")
        || class_descriptor.starts_with("Lorg/w3c/")
        || frame_invocation_androidx_runtime_contract(class_descriptor)
}

fn frame_invocation_androidx_runtime_contract(class_descriptor: &str) -> bool {
    let Some(rest) = class_descriptor.strip_prefix("Landroidx/") else {
        return false;
    };

    rest.starts_with("fragment/")
        || rest.starts_with("appcompat/")
        || rest.starts_with("lifecycle/")
        || rest.starts_with("preference/")
        || rest.starts_with("recyclerview/")
        || rest.starts_with("work/")
}

impl DexInvocationHandler for DexRunInvocationHandler<'_> {
    fn current_class_descriptor(&self) -> Option<&str> {
        self.current_class_descriptor.as_deref()
    }

    fn invoke_from_frame(
        &mut self,
        invocation: DexInvocationFrame<'_>,
    ) -> Result<DexInvocationResult> {
        let method_index = invocation.method_index();
        let result = self.invoke_supported_from_frame(invocation);
        self.finish_invocation(method_index, result)
    }

    fn invoke(&mut self, invocation: DexInvocation) -> Result<DexInvocationResult> {
        let method_index = invocation.method_index;
        let result = self.invoke_supported(invocation);
        self.finish_invocation(method_index, result)
    }

    fn exception_matches(&mut self, exception: &DexValue, type_descriptor: &str) -> Result<bool> {
        Ok(self.program.value_matches_type(exception, type_descriptor))
    }

    fn allocate_generated_exception(
        &mut self,
        exception: DexGeneratedException,
    ) -> Result<DexValue> {
        Ok(self.program.allocate_generated_exception(exception))
    }

    fn read_instance_field(&mut self, access: DexFieldAccess) -> Result<DexValue> {
        let resolved = self
            .program
            .resolved_instance_field(self.current_dex_file_index, access.field_index)?;
        let signature = match &resolved {
            Some(resolved) => Rc::clone(&resolved.signature),
            None => self
                .program
                .field_signature_by_index(self.current_dex_file_index, access.field_index)?,
        };
        let trace_field = if cached_env_flag(&DEX_TRACE, "WINEDROID_DEX_TRACE") {
            Some(
                self.program
                    .field_id(self.current_dex_file_index, access.field_index)?,
            )
        } else {
            None
        };

        let stored_value = match &resolved {
            Some(resolved) => self
                .program
                .read_stored_instance_field_resolved(resolved, &access.object)?,
            None => self.program.read_stored_instance_field_ic(
                self.current_dex_file_index,
                access.field_index,
                &access.object,
                &signature,
            ),
        };
        if let Some(value) = stored_value {
            if let DexValue::Object(obj) = &access.object {
                if let Some(resolved) = &resolved {
                    let runtime = self.program.runtime.borrow();
                    if let (Some(layout), Some(class_desc)) = (
                        runtime.heap.instance_fields.object_layout(obj.id),
                        runtime.heap.instance_fields.object_class_rc(obj.id),
                    ) {
                        drop(runtime);
                        if let Some(slot) =
                            self.program.resolved_slot_for_class(resolved, &class_desc)
                        {
                            self.program.store_field_inline_cache(
                                self.current_dex_file_index,
                                access.field_index,
                                Some((layout, slot)),
                            );
                        }
                    }
                }
            }
            if let Some(field) = &trace_field {
                trace_instance_field_read(self.depth, &access, field, &value, "stored");
            }
            return Ok(value);
        }

        let field = match trace_field {
            Some(field) => field,
            None => self
                .program
                .field_id(self.current_dex_file_index, access.field_index)?,
        };

        if let Some(value) = self
            .program
            .read_bootstrap_instance_field(&access.object, &field)
        {
            trace_instance_field_read(self.depth, &access, &field, &value, "bootstrap");
            return Ok(value);
        }

        if let Some(value) = resolved
            .as_ref()
            .and_then(|resolved| resolved.default_value.clone())
            .or_else(|| default_field_value(&field))
        {
            trace_instance_field_read(self.depth, &access, &field, &value, "default");
            return Ok(value);
        }

        Err(WinedroidError::new(format!(
            "DEX instance field read not implemented\nfield: {}\ndestination register: v{}\nobject register: v{}\nnext missing primitive: object field storage",
            field.display_signature(),
            access.destination_register,
            access.object_register
        )))
    }

    fn write_instance_field(&mut self, write: DexFieldWrite) -> Result<()> {
        let resolved = self
            .program
            .resolved_instance_field(self.current_dex_file_index, write.field_index)?;
        let signature = match &resolved {
            Some(resolved) => Rc::clone(&resolved.signature),
            None => self
                .program
                .field_signature_by_index(self.current_dex_file_index, write.field_index)?,
        };
        let trace_field = if cached_env_flag(&DEX_TRACE, "WINEDROID_DEX_TRACE") {
            Some(
                self.program
                    .field_id(self.current_dex_file_index, write.field_index)?,
            )
        } else {
            None
        };

        if let Some(field) = &trace_field {
            trace_instance_field_write(self.depth, &write, field);
        }
        let wrote = match &resolved {
            Some(resolved) => self.program.write_stored_instance_field_resolved(
                resolved,
                &write.object,
                write.value.clone(),
            )?,
            None => self.program.write_stored_instance_field_ic(
                self.current_dex_file_index,
                write.field_index,
                &write.object,
                &signature,
                write.value.clone(),
            ),
        };
        if wrote {
            if let DexValue::Object(obj) = &write.object {
                if let Some(resolved) = &resolved {
                    let runtime = self.program.runtime.borrow();
                    if let (Some(layout), Some(class_desc)) = (
                        runtime.heap.instance_fields.object_layout(obj.id),
                        runtime.heap.instance_fields.object_class_rc(obj.id),
                    ) {
                        drop(runtime);
                        if let Some(slot) =
                            self.program.resolved_slot_for_class(resolved, &class_desc)
                        {
                            self.program.store_field_inline_cache(
                                self.current_dex_file_index,
                                write.field_index,
                                Some((layout, slot)),
                            );
                        }
                    }
                }
            }
            return Ok(());
        }

        let field = match trace_field {
            Some(field) => field,
            None => self
                .program
                .field_id(self.current_dex_file_index, write.field_index)?,
        };

        if bootstrap_instance_field_write(&field) {
            return Ok(());
        }

        Err(WinedroidError::new(format!(
            "DEX instance field write not implemented\nfield: {}\nvalue register: v{}\nobject register: v{} (holds {})\nnext missing primitive: object field storage",
            field.display_signature(),
            write.value_register,
            write.object_register,
            write.object
        )))
    }

    fn read_static_field(
        &mut self,
        access: DexStaticFieldAccess,
    ) -> Result<DexStaticFieldReadResult> {
        let resolved = self
            .program
            .resolved_static_field(self.current_dex_file_index, access.field_index)?;
        let field = match &resolved {
            Some(resolved) => Rc::clone(&resolved.field),
            None => self
                .program
                .field_id(self.current_dex_file_index, access.field_index)?,
        };

        // cite: art nterp.cc#NterpGetStaticField
        match self
            .program
            .ensure_class_initialized(&field.class_descriptor, self.depth)?
        {
            ClassInitializationResult::Complete => {}
            ClassInitializationResult::Throw(exception) => {
                return Ok(DexStaticFieldReadResult::Throw(exception));
            }
            ClassInitializationResult::Parked(execution) => {
                return Ok(DexStaticFieldReadResult::Parked(execution));
            }
        }

        let stored_value = match &resolved {
            Some(resolved) => self.program.read_stored_static_field_resolved(resolved),
            None => self.program.read_stored_static_field(&field),
        };
        if let Some(value) = stored_value {
            trace_static_field_read(self.depth, &access, &field, &value, "stored");
            return Ok(DexStaticFieldReadResult::Value(value));
        }

        if let Some(value) = bootstrap_static_field(&field) {
            trace_static_field_read(self.depth, &access, &field, &value, "bootstrap");
            return Ok(DexStaticFieldReadResult::Value(value));
        }

        if let Some(value) = resolved
            .as_ref()
            .and_then(|resolved| resolved.default_value.clone())
            .or_else(|| default_field_value(&field))
        {
            trace_static_field_read(self.depth, &access, &field, &value, "default");
            return Ok(DexStaticFieldReadResult::Value(value));
        }

        Err(WinedroidError::new(format!(
            "DEX static field read not implemented\nfield: {}\ndestination register: v{}\nnext missing primitive: static field storage",
            field.display_signature(),
            access.destination_register
        )))
    }

    fn write_static_field(
        &mut self,
        write: DexStaticFieldWrite,
    ) -> Result<DexStaticFieldWriteResult> {
        let resolved = self
            .program
            .resolved_static_field(self.current_dex_file_index, write.field_index)?;
        let field = match &resolved {
            Some(resolved) => Rc::clone(&resolved.field),
            None => self
                .program
                .field_id(self.current_dex_file_index, write.field_index)?,
        };

        // cite: art nterp.cc#NterpGetStaticField
        match self
            .program
            .ensure_class_initialized(&field.class_descriptor, self.depth)?
        {
            ClassInitializationResult::Complete => {}
            ClassInitializationResult::Throw(exception) => {
                return Ok(DexStaticFieldWriteResult::Throw(exception));
            }
            ClassInitializationResult::Parked(execution) => {
                return Ok(DexStaticFieldWriteResult::Parked(execution));
            }
        }
        let wrote = match &resolved {
            Some(resolved) => self
                .program
                .write_stored_static_field_resolved(resolved, write.value.clone()),
            None => {
                self.program
                    .write_stored_static_field(&field, write.value.clone());
                true
            }
        };
        if !wrote {
            return Err(WinedroidError::new(format!(
                "DEX static field write not implemented\nfield: {}\nvalue register: v{}\nnext missing primitive: static field storage",
                field.display_signature(),
                write.value_register
            )));
        }

        Ok(DexStaticFieldWriteResult::Complete)
    }

    fn load_string(&mut self, access: DexStringAccess) -> Result<DexValue> {
        let value = self
            .program
            .string_value(self.current_dex_file_index, access.string_index)?;

        Ok(DexValue::String(std::rc::Rc::from(value)))
    }

    fn load_class(&mut self, access: DexClassAccess) -> Result<DexValue> {
        let descriptor = self
            .program
            .type_descriptor_value(self.current_dex_file_index, access.type_index)?;

        Ok(DexValue::Reference(std::rc::Rc::from(format!(
            "Ljava/lang/Class;:{descriptor}"
        ))))
    }

    fn allocate_object(&mut self, instance: DexNewInstance) -> Result<DexValue> {
        let descriptor = self
            .program
            .type_descriptor_value(self.current_dex_file_index, instance.type_index)?;

        Ok(self.program.allocate_object(descriptor))
    }

    fn allocate_array(&mut self, array: DexNewArray) -> Result<DexValue> {
        let descriptor = self
            .program
            .type_descriptor_value(self.current_dex_file_index, array.type_index)?;
        let size = array.size;

        self.program
            .allocate_array(descriptor, size)
            .ok_or_else(|| {
                WinedroidError::new(format!(
                    "DEX new-array allocation failed\nsize register: v{}\nsize: {}",
                    array.size_register, size
                ))
            })
    }

    fn array_length(&mut self, length: DexArrayLength) -> Result<i32> {
        self.program.array_length(&length.array).ok_or_else(|| {
            WinedroidError::new(format!(
                "DEX array-length failed\narray register: v{}\narray: {}\nnext missing primitive: array length storage",
                length.array_register, length.array
            ))
        })
    }

    fn array_length_by_id(&mut self, object_id: u64) -> Option<i32> {
        let len = self
            .program
            .runtime
            .borrow()
            .heap
            .array_entries
            .len_by_id(object_id)?;
        i32::try_from(len).ok()
    }

    fn read_array(&mut self, read: DexArrayRead) -> Result<DexValue> {
        self.program
            .read_array_value(&read.array, read.index)
            .ok_or_else(|| {
                WinedroidError::new(format!(
                    "DEX array read failed\narray register: v{}\nindex register: v{}\nindex: {}\narray: {}\nnext missing primitive: array value storage",
                    read.array_register, read.index_register, read.index, read.array
                ))
            })
    }

    fn read_array_int_by_id(&mut self, object_id: u64, index: i32) -> Option<i32> {
        let index = usize::try_from(index).ok()?;
        self.program
            .runtime
            .borrow()
            .heap
            .array_entries
            .read_int_by_id(object_id, index)
    }

    fn read_array_long_by_id(&mut self, object_id: u64, index: i32) -> Option<i64> {
        let index = usize::try_from(index).ok()?;
        self.program
            .runtime
            .borrow()
            .heap
            .array_entries
            .read_long_by_id(object_id, index)
    }

    fn read_instance_field_unboxed(
        &mut self,
        object_id: u64,
        field_index: u32,
    ) -> Option<(u8, u64)> {
        if cached_env_flag(&DEX_TRACE, "WINEDROID_DEX_TRACE") {
            return None;
        }
        let (ic_layout, ic_slot) = self
            .program
            .field_inline_cache(self.current_dex_file_index, field_index)?;
        let (tag, word) = self
            .program
            .runtime
            .borrow()
            .heap
            .instance_fields
            .object_field_tag_word_if_layout(object_id, ic_layout, ic_slot)?;
        ((FIELD_TAG_NULL..=FIELD_TAG_FLOAT).contains(&tag) || tag == FIELD_TAG_OBJECT)
            .then_some((tag, word))
    }

    fn write_instance_field_unboxed(
        &mut self,
        object_id: u64,
        field_index: u32,
        tag: u8,
        word: u64,
    ) -> bool {
        if cached_env_flag(&DEX_TRACE, "WINEDROID_DEX_TRACE") {
            return false;
        }
        let Some((ic_layout, ic_slot)) = self
            .program
            .field_inline_cache(self.current_dex_file_index, field_index)
        else {
            return false;
        };
        self.program
            .runtime
            .borrow_mut()
            .heap
            .instance_fields
            .set_object_field_tag_word_if_layout(object_id, ic_layout, ic_slot, tag, word)
    }

    fn read_array_unboxed_by_id(&mut self, object_id: u64, index: i32) -> Option<(u8, u64)> {
        let idx = usize::try_from(index).ok()?;
        let runtime = self.program.runtime.borrow();
        let entry = runtime.heap.array_entries.get_by_id(object_id)?;
        let (tag, word) = entry.get_tag_word(idx)?;
        ((FIELD_TAG_NULL..=FIELD_TAG_FLOAT).contains(&tag) || tag == FIELD_TAG_OBJECT)
            .then_some((tag, word))
    }

    fn write_array_unboxed_by_id(
        &mut self,
        object_id: u64,
        index: i32,
        tag: u8,
        word: u64,
    ) -> bool {
        let Ok(idx) = usize::try_from(index) else {
            return false;
        };
        let mut runtime = self.program.runtime.borrow_mut();
        match tag {
            FIELD_TAG_OBJECT => runtime
                .heap
                .array_entries
                .set_object_id_by_id(object_id, idx, word),
            FIELD_TAG_NULL => runtime.heap.array_entries.set_null_by_id(object_id, idx),
            _ => false,
        }
    }

    fn read_array_by_id(&mut self, object_id: u64, index: i32) -> Option<DexValue> {
        let index = usize::try_from(index).ok()?;
        self.program
            .runtime
            .borrow()
            .heap
            .array_entries
            .read_value_by_id(object_id, index)
    }

    fn write_array(&mut self, write: DexArrayWrite) -> Result<()> {
        self.program
            .write_array_value(&write.array, write.index, write.value.clone())
            .ok_or_else(|| {
                WinedroidError::new(format!(
                    "DEX array write failed\narray register: v{}\nindex register: v{}\nvalue register: v{}\nindex: {}\narray: {}\nvalue: {}\nnext missing primitive: array value storage",
                    write.array_register,
                    write.index_register,
                    write.value_register,
                    write.index,
                    write.array,
                    write.value
                ))
            })
    }

    fn write_array_int_by_id(&mut self, object_id: u64, index: i32, value: i32) -> bool {
        let Ok(index) = usize::try_from(index) else {
            return false;
        };
        self.program
            .runtime
            .borrow_mut()
            .heap
            .array_entries
            .set_int_by_id(object_id, index, value)
    }

    fn write_array_long_by_id(&mut self, object_id: u64, index: i32, value: i64) -> bool {
        let Ok(index) = usize::try_from(index) else {
            return false;
        };
        self.program
            .runtime
            .borrow_mut()
            .heap
            .array_entries
            .set_long_by_id(object_id, index, value)
    }

    fn write_array_by_id(&mut self, object_id: u64, index: i32, value: DexValue) -> bool {
        let Ok(index) = usize::try_from(index) else {
            return false;
        };
        self.program
            .runtime
            .borrow_mut()
            .heap
            .array_entries
            .set_value_by_id(object_id, index, value)
    }

    fn allocate_filled_array(&mut self, array: DexFilledNewArray) -> Result<DexValue> {
        let descriptor = self
            .program
            .type_descriptor_value(self.current_dex_file_index, array.type_index)?;

        Ok(self.program.allocate_filled_array(descriptor, array.values))
    }

    fn check_cast(&mut self, check: DexTypeCheck) -> Result<DexCheckCastResult> {
        let target_descriptor = self
            .program
            .type_descriptor_value(self.current_dex_file_index, check.type_index)?;
        // cite: art method_verifier.cc#CodeFlowVerifyInstruction
        if reference_descriptor(&target_descriptor) != Some(target_descriptor.as_str()) {
            return Err(WinedroidError::new(format!(
                "DEX check-cast target is not a reference type\ntype index: {}\ntarget: {}",
                check.type_index, target_descriptor
            )));
        }

        // cite: art interpreter_switch_impl-inl.h#CHECK_CAST
        if matches!(&check.value, DexValue::Null | DexValue::Int(0))
            || self
                .program
                .value_matches_type(&check.value, &target_descriptor)
        {
            return Ok(DexCheckCastResult::Success);
        }
        if !matches!(
            &check.value,
            DexValue::Object(_) | DexValue::Reference(_) | DexValue::String(_)
        ) {
            // cite: art method_verifier.cc#CodeFlowVerifyInstruction
            return Err(WinedroidError::new(format!(
                "DEX check-cast expected a reference in v{}; found {}",
                check.register, check.value
            )));
        }

        let source_descriptor = value_class_descriptor(&check.value).ok_or_else(|| {
            WinedroidError::new(format!(
                "DEX check-cast source type is unavailable\nregister: v{}\nvalue: {}",
                check.register, check.value
            ))
        })?;
        trace_check_cast_failure(self.depth, source_descriptor, &target_descriptor);
        let source_name = descriptor_to_pretty_name(source_descriptor).ok_or_else(|| {
            WinedroidError::new(format!(
                "DEX check-cast source descriptor is invalid\ndescriptor: {source_descriptor}"
            ))
        })?;
        let target_name = descriptor_to_pretty_name(&target_descriptor).ok_or_else(|| {
            WinedroidError::new(format!(
                "DEX check-cast target descriptor is invalid\ndescriptor: {target_descriptor}"
            ))
        })?;

        // cite: art common_throws.cc#ThrowClassCastException
        Ok(DexCheckCastResult::Throw(DexGeneratedException {
            class_descriptor: "Ljava/lang/ClassCastException;".to_owned(),
            detail_message: Some(format!("{source_name} cannot be cast to {target_name}")),
        }))
    }

    fn instance_of(&mut self, check: DexInstanceOf) -> Result<i32> {
        let target_descriptor = self
            .program
            .type_descriptor_value(self.current_dex_file_index, check.type_index)?;

        Ok(i32::from(
            self.program
                .value_matches_type(&check.value, &target_descriptor),
        ))
    }
}

fn invocation_result_from_execution(result: DexExecutionResult) -> DexInvocationResult {
    match result {
        DexExecutionResult::Void => DexInvocationResult::Void,
        DexExecutionResult::Int(value) => {
            DexInvocationResult::RawValue(DexPendingResult::from_value(DexValue::Int(value)))
        }
        DexExecutionResult::Value(value) => {
            DexInvocationResult::RawValue(DexPendingResult::from_value(value))
        }
        DexExecutionResult::Throw(value) => DexInvocationResult::Throw(value),
        DexExecutionResult::Parked(execution) => DexInvocationResult::Parked(execution),
    }
}

fn tree_set_add_value_method(
    program: &DexProgram,
    method: &DexMethodId,
    invocation: &DexInvocation,
) -> bool {
    if method.name != "add" || !method.proto.descriptor_is("(Ljava/lang/Object;)Z") {
        return false;
    }

    invocation
        .arguments
        .first()
        .and_then(value_class_descriptor)
        .map(|descriptor| program.descriptor_matches_type(descriptor, "Ljava/util/TreeSet;"))
        .unwrap_or(false)
}

trait NullAssertResolver {
    fn resolve_null_assert_type(&self, dex_file_index: usize, type_index: u32) -> Option<String>;
    fn resolve_null_assert_method(
        &self,
        dex_file_index: usize,
        method_index: u32,
    ) -> Option<Rc<DexMethodId>>;
    fn null_assert_descriptor_matches(&self, candidate: &str, target: &str) -> bool;
}

impl NullAssertResolver for DexProgram {
    fn resolve_null_assert_type(&self, dex_file_index: usize, type_index: u32) -> Option<String> {
        self.type_descriptor_value(dex_file_index, type_index).ok()
    }

    fn resolve_null_assert_method(
        &self,
        dex_file_index: usize,
        method_index: u32,
    ) -> Option<Rc<DexMethodId>> {
        self.method_id(dex_file_index, method_index).ok()
    }

    fn null_assert_descriptor_matches(&self, candidate: &str, target: &str) -> bool {
        self.descriptor_matches_type(candidate, target)
    }
}

// cite: art method_verifier.cc#SetTypesFromSignature, CheckBranchTarget, CodeFlowVerifyInstruction, VerifyInvocationArgsFromIterator
// cite: art dex_instruction_list.h#IF_EQZ, RETURN_VOID, NEW_INSTANCE, INVOKE_DIRECT, INVOKE_DIRECT_RANGE, THROW
fn detect_null_assert_arg<R: NullAssertResolver + ?Sized>(
    resolver: &R,
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
) -> Option<usize> {
    if resolved.encoded_method.access_flags & DEX_ACC_STATIC == 0
        || resolved.method.proto.return_type != "V"
        || code.tries_size != 0
        || !code.try_blocks.is_empty()
    {
        return None;
    }

    let instructions = &code.instructions;
    if instructions.len() < 9
        || instructions[0] & 0x00ff != 0x0038
        || instructions[1] as i16 != 3
        || instructions[2] != 0x000e
        || instructions[3] & 0x00ff != 0x0022
    {
        return None;
    }

    let guarded_register = instructions[0] >> 8;
    let argument_index = null_assert_reference_argument_index(resolved, code, guarded_register)?;
    let exception_register = instructions[3] >> 8;
    if exception_register >= code.registers_size {
        return None;
    }

    let exception_type =
        resolver.resolve_null_assert_type(resolved.dex_file_index, u32::from(instructions[4]))?;
    if !resolver.null_assert_descriptor_matches(&exception_type, "Ljava/lang/Throwable;") {
        return None;
    }

    let mut constructor_seen = false;
    let mut previous_was_invoke = false;
    let mut pc = 5;
    while pc < instructions.len() {
        let instruction = instructions[pc];
        let opcode = (instruction & 0x00ff) as u8;
        if opcode == 0x27 {
            if pc + 1 != instructions.len()
                || instruction >> 8 != exception_register
                || !constructor_seen
            {
                return None;
            }
            return Some(argument_index);
        }

        let width = null_assert_tail_instruction_width(opcode)?;
        pc.checked_add(width)
            .filter(|end| *end <= instructions.len())?;

        if matches!(opcode, 0x0a..=0x0c) && !previous_was_invoke {
            return None;
        }

        if null_assert_tail_overwrites_register(
            instructions,
            pc,
            opcode,
            code.registers_size,
            exception_register,
        )? {
            return None;
        }

        if let Some(source_register) = null_assert_tail_source_register(instructions, pc, opcode)? {
            if source_register >= code.registers_size
                || (!constructor_seen && source_register == exception_register)
            {
                return None;
            }
        }

        let invocation = if null_assert_tail_is_invoke(opcode) {
            Some(null_assert_invocation(instructions, pc, opcode)?)
        } else {
            None
        };
        if let Some((method_index, argument_registers)) = invocation.as_ref() {
            if argument_registers.len() > usize::from(code.outs_size)
                || argument_registers
                    .iter()
                    .any(|register| *register >= code.registers_size)
            {
                return None;
            }

            let first_argument = argument_registers.first().copied();
            if matches!(opcode, 0x70 | 0x76) && first_argument == Some(exception_register) {
                if constructor_seen {
                    return None;
                }
                let constructor =
                    resolver.resolve_null_assert_method(resolved.dex_file_index, *method_index)?;
                let constructor_words = method_parameter_word_count(&constructor.proto.parameters)?;
                if constructor.name != "<init>"
                    || constructor.proto.return_type != "V"
                    || argument_registers.len() != constructor_words.checked_add(1)?
                    || argument_registers
                        .iter()
                        .skip(1)
                        .any(|register| *register == exception_register)
                    || !resolver.null_assert_descriptor_matches(
                        &exception_type,
                        &constructor.class_descriptor,
                    )
                {
                    return None;
                }
                constructor_seen = true;
            } else if !constructor_seen
                && argument_registers
                    .iter()
                    .any(|register| *register == exception_register)
            {
                return None;
            }
        }

        previous_was_invoke = invocation.is_some();
        pc += width;
    }

    None
}

fn null_assert_reference_argument_index(
    resolved: &ResolvedMethod,
    code: &DexCodeItem,
    register: u16,
) -> Option<usize> {
    let parameter_words = method_parameter_word_count(&resolved.method.proto.parameters)?;
    if parameter_words != usize::from(code.ins_size) {
        return None;
    }

    let first_parameter = code.registers_size.checked_sub(code.ins_size)?;
    let word_index = usize::from(register.checked_sub(first_parameter)?);
    let mut parameter_start = 0;
    for descriptor in &resolved.method.proto.parameters {
        let width = method_parameter_word_width(descriptor)?;
        if word_index == parameter_start {
            return valid_reference_parameter_descriptor(descriptor).then_some(word_index);
        }
        if word_index < parameter_start.checked_add(width)? {
            return None;
        }
        parameter_start = parameter_start.checked_add(width)?;
    }

    None
}

fn method_parameter_word_count(parameters: &[String]) -> Option<usize> {
    parameters.iter().try_fold(0usize, |words, descriptor| {
        words.checked_add(method_parameter_word_width(descriptor)?)
    })
}

fn method_parameter_word_width(descriptor: &str) -> Option<usize> {
    match descriptor.as_bytes().first().copied()? {
        b'J' | b'D' if descriptor.len() == 1 => Some(2),
        b'Z' | b'B' | b'S' | b'C' | b'I' | b'F' if descriptor.len() == 1 => Some(1),
        b'L' | b'[' if valid_reference_parameter_descriptor(descriptor) => Some(1),
        _ => None,
    }
}

fn valid_reference_parameter_descriptor(descriptor: &str) -> bool {
    if descriptor.starts_with('L') {
        return descriptor.len() > 2 && descriptor.ends_with(';');
    }

    let component = descriptor.trim_start_matches('[');
    if component.len() == descriptor.len() || component.is_empty() {
        return false;
    }
    if component.starts_with('L') {
        return component.len() > 2 && component.ends_with(';');
    }
    component.len() == 1
        && matches!(
            component.as_bytes()[0],
            b'Z' | b'B' | b'S' | b'C' | b'I' | b'J' | b'F' | b'D'
        )
}

// cite: art dex_instruction.h#SizeInCodeUnits
// cite: art dex_instruction_list.h#MOVE_OBJECT, MOVE_OBJECT_FROM16, MOVE_OBJECT_16, MOVE_RESULT, MOVE_RESULT_WIDE, MOVE_RESULT_OBJECT, CONST_STRING, CONST_STRING_JUMBO, CONST_CLASS, NEW_INSTANCE, IGET_OBJECT, SGET_OBJECT, INVOKE_VIRTUAL, INVOKE_DIRECT, INVOKE_STATIC, INVOKE_INTERFACE, INVOKE_VIRTUAL_RANGE, INVOKE_DIRECT_RANGE, INVOKE_STATIC_RANGE, INVOKE_INTERFACE_RANGE
fn null_assert_tail_instruction_width(opcode: u8) -> Option<usize> {
    match opcode {
        0x07 | 0x0a..=0x0c => Some(1),
        0x08 | 0x1a | 0x1c | 0x22 | 0x54 | 0x62 => Some(2),
        0x09 | 0x1b | 0x6e | 0x70..=0x72 | 0x74 | 0x76..=0x78 => Some(3),
        _ => None,
    }
}

// cite: art dex_instruction.h#VRegA
fn null_assert_tail_destination_register(
    instructions: &[u16],
    pc: usize,
    opcode: u8,
) -> Option<u16> {
    let instruction = *instructions.get(pc)?;
    match opcode {
        0x07 => Some((instruction >> 8) & 0x000f),
        0x08 | 0x0a..=0x0c | 0x1a..=0x1c | 0x22 | 0x62 => Some(instruction >> 8),
        0x09 => instructions.get(pc + 1).copied(),
        0x54 => Some((instruction >> 8) & 0x000f),
        _ => None,
    }
}

fn null_assert_tail_overwrites_register(
    instructions: &[u16],
    pc: usize,
    opcode: u8,
    register_count: u16,
    protected_register: u16,
) -> Option<bool> {
    let destination = null_assert_tail_destination_register(instructions, pc, opcode);
    let Some(destination) = destination else {
        return Some(false);
    };
    let destination_width = if opcode == 0x0b { 2 } else { 1 };
    let end = destination.checked_add(destination_width)?;
    if end > register_count {
        return None;
    }

    Some(destination <= protected_register && protected_register < end)
}

// cite: art dex_instruction.h#VRegB
fn null_assert_tail_source_register(
    instructions: &[u16],
    pc: usize,
    opcode: u8,
) -> Option<Option<u16>> {
    let instruction = *instructions.get(pc)?;
    match opcode {
        0x07 => Some(Some((instruction >> 12) & 0x000f)),
        0x08 => Some(Some(*instructions.get(pc + 1)?)),
        0x09 => Some(Some(*instructions.get(pc + 2)?)),
        0x54 => Some(Some((instruction >> 12) & 0x000f)),
        _ => Some(None),
    }
}

fn null_assert_tail_is_invoke(opcode: u8) -> bool {
    matches!(opcode, 0x6e | 0x70..=0x72 | 0x74 | 0x76..=0x78)
}

// cite: art dex_instruction.h#VRegA, VRegB, VRegC, GetVarArgs
// cite: art method_verifier.cc#VerifyInvocationArgsFromIterator
fn null_assert_invocation(
    instructions: &[u16],
    pc: usize,
    opcode: u8,
) -> Option<(u32, DexInvocationRegisters)> {
    let instruction = *instructions.get(pc)?;
    let method_index = u32::from(*instructions.get(pc + 1)?);
    let register_word = *instructions.get(pc + 2)?;
    let non_static = !matches!(opcode, 0x71 | 0x77);
    let mut argument_registers = DexInvocationRegisters::new();
    match opcode {
        0x6e | 0x70..=0x72 => {
            let argument_count = usize::from((instruction >> 12) & 0x000f);
            if argument_count > 5 || (non_static && argument_count == 0) {
                return None;
            }
            let candidates = [
                register_word & 0x000f,
                (register_word >> 4) & 0x000f,
                (register_word >> 8) & 0x000f,
                (register_word >> 12) & 0x000f,
                (instruction >> 8) & 0x000f,
            ];
            argument_registers.extend(candidates.into_iter().take(argument_count));
        }
        0x74 | 0x76..=0x78 => {
            let argument_count = usize::from(instruction >> 8);
            if non_static && argument_count == 0 {
                return None;
            }
            for offset in 0..argument_count {
                argument_registers.push(register_word.checked_add(u16::try_from(offset).ok()?)?);
            }
        }
        _ => return None,
    }

    Some((method_index, argument_registers))
}

fn method_intrinsic_key(resolved: &ResolvedMethod) -> MethodCacheKey {
    method_cache_key(resolved.dex_file_index, resolved.encoded_method.code_offset)
}

fn requested_compiled_runtime_flag() -> Option<&'static str> {
    if std::env::var_os("WD_NO_JIT").is_some() {
        return None;
    }
    [
        "WINEDROID_DEX3OAT_GRAPH",
        "WINEDROID_DEX3OAT_JIT",
        "WD_CGDIFF",
    ]
    .into_iter()
    .find(|name| std::env::var_os(name).is_some())
}

#[cfg(all(feature = "jit", not(target_family = "wasm")))]
fn jit_dispatch_enabled() -> bool {
    static JIT_ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *JIT_ENABLED.get_or_init(|| requested_compiled_runtime_flag().is_some())
}

fn record_method_count_histogram(resolved: &ResolvedMethod) {
    if !method_count_histogram_enabled() {
        return;
    }

    thread_local! {
        static HIST: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::new());
        static TOTAL: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    let sig = format!(
        "{}->{}{}",
        resolved.method.class_descriptor,
        resolved.method.name,
        resolved.method.proto.descriptor()
    );
    HIST.with(|hist| {
        *hist.borrow_mut().entry(sig).or_default() += 1;
    });
    let n = TOTAL.with(|total| {
        let n = total.get() + 1;
        total.set(n);
        n
    });
    if n % 250_000 != 0 {
        return;
    }

    HIST.with(|hist| {
        let hist = hist.borrow();
        let mut rows: Vec<_> = hist.iter().collect();
        rows.sort_by(|a, b| b.1.cmp(a.1));
        eprintln!(
            "=== TOP METHODS BY CALL COUNT (n={n}, distinct={}) ===",
            hist.len()
        );
        for (sig, count) in rows.iter().take(30) {
            eprintln!("{count:>8}  {sig}");
        }
    });
}

fn method_count_histogram_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("WD_METHOD_HISTOGRAM").is_some())
}

fn method_wall_histogram_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("WD_METHOD_TIME_HISTOGRAM").is_some())
}

fn method_execution_observers_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        trace::enabled("perf")
            || method_count_histogram_enabled()
            || method_wall_histogram_enabled()
            || cached_env_flag(&DEX_TRACE_RETURNS, "WINEDROID_DEX_TRACE_RETURNS")
    })
}

#[derive(Clone, Copy, Default)]
struct MethodTimeStat {
    count: u64,
    inclusive: Duration,
    self_time: Duration,
}

struct MethodTimeFrame {
    signature: String,
    start: Instant,
    child_elapsed: Duration,
}

struct MethodTimeScope {
    active: bool,
}

thread_local! {
    static METHOD_TIME_STACK: RefCell<Vec<MethodTimeFrame>> = const { RefCell::new(Vec::new()) };
    static METHOD_TIME_HIST: RefCell<HashMap<String, MethodTimeStat>> =
        RefCell::new(HashMap::new());
    static METHOD_TIME_TOTAL: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

impl MethodTimeScope {
    fn enter(resolved: &ResolvedMethod) -> Self {
        let signature = format!(
            "{}->{}{}",
            resolved.method.class_descriptor,
            resolved.method.name,
            resolved.method.proto.descriptor()
        );
        METHOD_TIME_STACK.with(|stack| {
            stack.borrow_mut().push(MethodTimeFrame {
                signature,
                start: Instant::now(),
                child_elapsed: Duration::ZERO,
            });
        });

        Self { active: true }
    }
}

impl Drop for MethodTimeScope {
    fn drop(&mut self) {
        if !self.active {
            return;
        }

        let Some(frame) = METHOD_TIME_STACK.with(|stack| stack.borrow_mut().pop()) else {
            return;
        };
        let inclusive = frame.start.elapsed();
        let self_time = inclusive.saturating_sub(frame.child_elapsed);
        METHOD_TIME_STACK.with(|stack| {
            if let Some(parent) = stack.borrow_mut().last_mut() {
                parent.child_elapsed = parent.child_elapsed.saturating_add(inclusive);
            }
        });
        METHOD_TIME_HIST.with(|hist| {
            let mut hist = hist.borrow_mut();
            let stat = hist.entry(frame.signature).or_default();
            stat.count = stat.count.saturating_add(1);
            stat.inclusive = stat.inclusive.saturating_add(inclusive);
            stat.self_time = stat.self_time.saturating_add(self_time);
        });
        let n = METHOD_TIME_TOTAL.with(|total| {
            let n = total.get() + 1;
            total.set(n);
            n
        });
        if n % 1000 == 0 {
            METHOD_TIME_HIST.with(|hist| {
                let hist = hist.borrow();
                let mut rows: Vec<_> = hist.iter().collect();
                rows.sort_by(|a, b| {
                    (b.1)
                        .self_time
                        .cmp(&(a.1).self_time)
                        .then_with(|| (b.1).inclusive.cmp(&(a.1).inclusive))
                        .then_with(|| (b.1).count.cmp(&(a.1).count))
                });
                eprintln!(
                    "=== TOP METHODS BY SELF TIME (n={n}, distinct={}) ===",
                    hist.len()
                );
                for (sig, stat) in rows.iter().take(30) {
                    eprintln!(
                        "{:>8} self={:>8.2}ms incl={:>8.2}ms  {}",
                        stat.count,
                        stat.self_time.as_secs_f64() * 1000.0,
                        stat.inclusive.as_secs_f64() * 1000.0,
                        sig
                    );
                }
            });
        }
    }
}

fn receiver_dispatch_descriptor(invocation: &DexInvocation) -> Option<&str> {
    if !matches!(
        invocation.kind,
        DexInvokeKind::Virtual | DexInvokeKind::Interface
    ) {
        return None;
    }

    value_class_descriptor(invocation.arguments.first()?)
}

fn object_receiver_dispatch_descriptor(invocation: &DexInvocation) -> Option<&str> {
    if !matches!(
        invocation.kind,
        DexInvokeKind::Virtual | DexInvokeKind::Interface
    ) {
        return None;
    }

    let Some(DexValue::Object(receiver)) = invocation.arguments.first() else {
        return None;
    };

    Some(receiver.class_descriptor.as_ref())
}

fn push_default_entrypoint_argument(arguments: &mut Vec<DexValue>, descriptor: &str) -> Option<()> {
    if descriptor.starts_with('L') || descriptor.starts_with('[') {
        arguments.push(DexValue::Null);
        return Some(());
    }

    match descriptor {
        "Z" | "B" | "C" | "S" | "I" => arguments.push(DexValue::Int(0)),
        "F" => arguments.push(DexValue::Float(0.0)),
        "J" | "D" => {
            arguments.push(DexValue::Long(0));
            arguments.push(DexValue::Long(0));
        }
        _ => return None,
    }

    Some(())
}

fn lifecycle_state_ordinal(value: &DexValue) -> Option<i32> {
    let DexValue::Reference(reference) = value else {
        return None;
    };

    if let Some(name) = reference
        .strip_prefix("Landroidx/lifecycle/l;.")
        .and_then(|value| value.split(':').next())
    {
        return match name {
            "a" => Some(0),
            "b" => Some(1),
            "c" => Some(2),
            "d" => Some(3),
            "e" => Some(4),
            _ => None,
        };
    }

    if reference.ends_with(".DESTROYED") {
        return Some(0);
    }

    if reference.ends_with(".INITIALIZED") {
        return Some(1);
    }

    if reference.ends_with(".CREATED") {
        return Some(2);
    }

    if reference.ends_with(".STARTED") {
        return Some(3);
    }

    if reference.ends_with(".RESUMED") {
        return Some(4);
    }

    None
}

fn lifecycle_event_ordinal(value: &DexValue) -> Option<i32> {
    let DexValue::Reference(reference) = value else {
        return None;
    };

    let name = if let Some(name) = reference.strip_prefix("Landroidx/lifecycle/k;.") {
        name
    } else if let Some(name) = reference.strip_prefix("Landroidx/lifecycle/Lifecycle$Event;.") {
        name
    } else {
        return None;
    };
    let name = name.split(':').next().unwrap_or(name);

    match name {
        "ON_CREATE" => Some(0),
        "ON_START" => Some(1),
        "ON_RESUME" => Some(2),
        "ON_PAUSE" => Some(3),
        "ON_STOP" => Some(4),
        "ON_DESTROY" => Some(5),
        "ON_ANY" => Some(6),
        _ => None,
    }
}

fn enum_reference_name(value: &DexValue) -> Option<String> {
    let DexValue::Reference(reference) = value else {
        return None;
    };

    let field_start = reference.find(";.")? + 2;
    let field_end = reference[field_start..]
        .find(':')
        .map(|offset| field_start + offset)
        .unwrap_or(reference.len());

    reference.get(field_start..field_end).map(str::to_owned)
}

fn obfuscated_lifecycle_event_target_state(arguments: &[DexValue]) -> Option<DexValue> {
    let event = arguments.first()?;
    let DexValue::Reference(reference) = event else {
        return None;
    };
    let name = reference
        .strip_prefix("Landroidx/lifecycle/k;.")
        .and_then(|value| value.split(':').next())?;

    let state = match name {
        "ON_CREATE" | "ON_STOP" => "c",
        "ON_START" | "ON_PAUSE" => "d",
        "ON_RESUME" => "e",
        "ON_DESTROY" => "a",
        _ => return None,
    };

    Some(DexValue::Reference(std::rc::Rc::from(format!(
        "Landroidx/lifecycle/l;.{state}:Landroidx/lifecycle/l;"
    ))))
}

// cite: frameworks-base ActivityThread.java#main
fn main_guest_thread_reference() -> DexValue {
    DexValue::Reference(std::rc::Rc::from("Ljava/lang/Thread;:main"))
}

// cite: libcore ThreadPoolExecutor.java#runWorker
fn background_pool_thread_reference() -> DexValue {
    DexValue::Reference(std::rc::Rc::from("Ljava/lang/Thread;:pool"))
}

// cite: frameworks-base Activity.java#runOnUiThread
const MAIN_THREAD_HANDLER_KEY: &str = "Landroid/app/Activity;.runOnUiThread";

fn future_task_get_cause_field() -> DexFieldId {
    // cite: libcore Throwable.java#Throwable
    DexFieldId {
        class_descriptor: "Ljava/lang/Throwable;".to_owned(),
        type_descriptor: "Ljava/lang/Throwable;".to_owned(),
        name: "cause".to_owned(),
    }
}

fn argument_registers_display(registers: &[u16]) -> String {
    if registers.is_empty() {
        return "none".to_owned();
    }

    registers
        .iter()
        .map(|register| format!("v{register}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn cached_env_flag(cell: &'static std::sync::OnceLock<bool>, name: &str) -> bool {
    *cell.get_or_init(|| env::var_os(name).is_some())
}

static DEX_TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
static DEX_TRACE_RETURNS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
static DEX_TRACE_FIELD_WRITES: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

fn method_trace_prefixes() -> Option<&'static [String]> {
    use std::sync::OnceLock;
    static PREFIXES: OnceLock<Option<Vec<String>>> = OnceLock::new();
    PREFIXES
        .get_or_init(|| {
            env::var("WINEDROID_METHOD_TRACE").ok().map(|value| {
                value
                    .split(',')
                    .map(str::trim)
                    .filter(|prefix| !prefix.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
        })
        .as_deref()
}

fn trace_invocation(depth: usize, invocation: &DexInvocation, method: &DexMethodId) {
    if let Some(prefixes) = method_trace_prefixes() {
        if prefixes
            .iter()
            .any(|prefix| method.class_descriptor.starts_with(prefix.as_str()))
        {
            eprintln!(
                "[method-trace] d{depth} {}.{} args: {}",
                method.class_descriptor,
                method.display_signature(),
                invocation_arguments_display(&invocation.arguments)
            );
        }
    }
    if !cached_env_flag(&DEX_TRACE, "WINEDROID_DEX_TRACE") {
        return;
    }

    eprintln!(
        "{}{} {}.{} args: {}",
        "  ".repeat(depth),
        invocation.instruction_name(),
        method.class_descriptor,
        method.display_signature(),
        invocation_arguments_display(&invocation.arguments)
    );
}

fn trace_method_result(depth: usize, resolved: &ResolvedMethod, result: &DexExecutionResult) {
    if !cached_env_flag(&DEX_TRACE_RETURNS, "WINEDROID_DEX_TRACE_RETURNS") {
        return;
    }

    eprintln!(
        "{}return {}.{} -> {}",
        "  ".repeat(depth),
        resolved.class_descriptor,
        resolved.method.display_signature(),
        dex_execution_result_display(result)
    );
}

fn trace_check_cast_failure(depth: usize, source_descriptor: &str, target_descriptor: &str) {
    if !cached_env_flag(&DEX_TRACE, "WINEDROID_DEX_TRACE") {
        return;
    }

    eprintln!(
        "{}check-cast {} -> {} failed",
        "  ".repeat(depth),
        source_descriptor,
        target_descriptor
    );
}

fn trace_instance_field_read(
    depth: usize,
    access: &DexFieldAccess,
    field: &DexFieldId,
    value: &DexValue,
    source: &str,
) {
    if !cached_env_flag(&DEX_TRACE, "WINEDROID_DEX_TRACE") {
        return;
    }

    eprintln!(
        "{}iget {} -> {} ({source}; object v{}, destination v{})",
        "  ".repeat(depth),
        field.display_signature(),
        value,
        access.object_register,
        access.destination_register
    );
}

fn trace_instance_field_write(depth: usize, write: &DexFieldWrite, field: &DexFieldId) {
    if !cached_env_flag(&DEX_TRACE_FIELD_WRITES, "WINEDROID_DEX_TRACE_FIELD_WRITES") {
        return;
    }

    eprintln!(
        "{}iput {} <- {} (object {}, value register v{})",
        "  ".repeat(depth),
        field.display_signature(),
        write.value,
        write.object,
        write.value_register
    );
}

fn dex_execution_result_display(result: &DexExecutionResult) -> String {
    match result {
        DexExecutionResult::Void => "void".to_owned(),
        DexExecutionResult::Int(value) => format!("int {value}"),
        DexExecutionResult::Value(value) => value.to_string(),
        DexExecutionResult::Throw(value) => format!("throw {value}"),
        DexExecutionResult::Parked(_) => "parked".to_owned(),
    }
}

fn trace_static_field_read(
    depth: usize,
    access: &DexStaticFieldAccess,
    field: &DexFieldId,
    value: &DexValue,
    source: &str,
) {
    if !cached_env_flag(&DEX_TRACE, "WINEDROID_DEX_TRACE") {
        return;
    }

    eprintln!(
        "{}sget {} -> {} ({source}; destination v{})",
        "  ".repeat(depth),
        field.display_signature(),
        value,
        access.destination_register
    );
}

fn invocation_arguments_display(arguments: &[DexValue]) -> String {
    if arguments.is_empty() {
        return "none".to_owned();
    }

    arguments
        .iter()
        .map(|argument| argument.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

struct ApkManifestContext {
    package_name: Option<String>,
    min_sdk_version: i32,
    target_sdk_version: i32,
    request_legacy_external_storage: bool,
    default_private_storage: crate::guest_filesystem::PrivateStorageKind,
    requested_permissions: Vec<String>,
    application_class_descriptor: Option<String>,
    activity_themes: HashMap<String, u32>,
    application_theme: Option<u32>,
    activity_labels: HashMap<String, u32>,
    application_label: Option<u32>,
}

impl ApkManifestContext {
    fn from_manifest(manifest: manifest::AndroidManifest) -> Result<Self> {
        let min_sdk_version = manifest.effective_min_sdk_version()?;
        let target_sdk_version = manifest.effective_target_sdk_version()?;
        let request_legacy_external_storage = manifest.requests_legacy_external_storage()?;
        // cite: frameworks-base ApplicationInfo.java#initForUser, PRIVATE_FLAG_DEFAULT_TO_DEVICE_PROTECTED_STORAGE
        let default_private_storage = if manifest.defaults_to_device_protected_storage(false) {
            crate::guest_filesystem::PrivateStorageKind::DeviceProtected
        } else {
            crate::guest_filesystem::PrivateStorageKind::CredentialProtected
        };
        let requested_permissions =
            manifest.active_permission_names(BOOTSTRAP_ANDROID_SDK_INT, &HashSet::new());
        let application_class_descriptor = manifest
            .application_name
            .as_deref()
            .map(normalize_class_name);
        let activity_themes = manifest
            .activities
            .iter()
            .filter_map(|activity| {
                let theme = activity.theme?;
                Some((normalize_class_name(&activity.name), theme))
            })
            .collect();
        let activity_labels = manifest
            .activities
            .iter()
            .filter_map(|activity| {
                let label = activity.label?;
                Some((normalize_class_name(&activity.name), label))
            })
            .collect();

        Ok(Self {
            package_name: manifest.package_name,
            min_sdk_version,
            target_sdk_version,
            request_legacy_external_storage,
            default_private_storage,
            requested_permissions,
            application_class_descriptor,
            activity_themes,
            application_theme: manifest.application_theme,
            activity_labels,
            application_label: manifest.application_label,
        })
    }
}

fn load_apk_manifest_context(apk_path: &Path) -> Result<ApkManifestContext> {
    let manifest_data = if let Some(path) =
        installed_runtime_dir(apk_path).map(|dir| dir.join("AndroidManifest.xml"))
    {
        if path.exists() {
            fs::read(&path).map_err(|error| {
                WinedroidError::with_source(
                    format!(
                        "failed to read installed AndroidManifest.xml `{}`",
                        path.display()
                    ),
                    error,
                )
            })?
        } else {
            let mut apk = ApkArchive::open(apk_path)?;
            apk.read_required_file("AndroidManifest.xml")?
        }
    } else {
        let mut apk = ApkArchive::open(apk_path)?;
        apk.read_required_file("AndroidManifest.xml")?
    };
    ApkManifestContext::from_manifest(manifest::parse_manifest(&manifest_data)?)
}

fn load_dex_files(apk_path: &Path) -> Result<Vec<DexFile>> {
    if let Some(files) = load_installed_dex_files(apk_path)? {
        return Ok(files);
    }

    load_dex_files_from_apk(apk_path)
}

fn load_installed_dex_files(apk_path: &Path) -> Result<Option<Vec<DexFile>>> {
    let Some(dex_dir) = installed_runtime_dir(apk_path).map(|dir| dir.join("dex")) else {
        return Ok(None);
    };
    if !dex_dir.exists() {
        return Ok(None);
    }

    let entries = fs::read_dir(&dex_dir).map_err(|error| {
        WinedroidError::with_source(
            format!(
                "failed to read installed DEX directory `{}`",
                dex_dir.display()
            ),
            error,
        )
    })?;
    let mut dex_paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| {
            WinedroidError::with_source(
                format!(
                    "failed to read installed DEX directory `{}`",
                    dex_dir.display()
                ),
                error,
            )
        })?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if dex::is_dex_file(name) {
            dex_paths.push(path);
        }
    }
    dex_paths.sort();
    if dex_paths.is_empty() {
        return Err(WinedroidError::new(format!(
            "installed DEX directory `{}` does not contain any DEX files",
            dex_dir.display()
        )));
    }

    let mut files = Vec::with_capacity(dex_paths.len());
    for path in dex_paths {
        let source_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                WinedroidError::new(format!("invalid installed DEX path `{}`", path.display()))
            })?
            .to_owned();
        let data = {
            let _span = trace::stat_span("perf", "runtime read installed dex file");
            fs::read(&path).map_err(|error| {
                WinedroidError::with_source(
                    format!("failed to read installed DEX file `{}`", path.display()),
                    error,
                )
            })?
        };
        let file = {
            let cache_path = installed_dex_metadata_cache_path(&path)?;
            if cache_path.exists() {
                let cache = {
                    let _span =
                        trace::stat_span("perf", "runtime read installed dex metadata cache");
                    fs::read(&cache_path).map_err(|error| {
                        WinedroidError::with_source(
                            format!(
                                "failed to read installed DEX metadata cache `{}`",
                                cache_path.display()
                            ),
                            error,
                        )
                    })?
                };
                let _span = trace::stat_span("perf", "runtime load installed dex metadata cache");
                dex::parse_dex_file_with_metadata_cache(source_name, data, &cache)?
            } else {
                let _span = trace::stat_span("perf", "runtime parse installed dex file");
                dex::parse_dex_file(source_name, data)?
            }
        };
        files.push(file);
    }

    Ok(Some(files))
}

fn installed_dex_metadata_cache_path(dex_path: &Path) -> Result<PathBuf> {
    let file_name = dex_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| WinedroidError::new(format!("invalid DEX path `{}`", dex_path.display())))?;
    Ok(dex_path.with_file_name(format!("{file_name}.wdidx")))
}

fn load_dex_files_from_apk(apk_path: &Path) -> Result<Vec<DexFile>> {
    let mut apk = {
        let _span = trace::span("runtime", "open APK for full DEX load");
        ApkArchive::open(apk_path)?
    };
    let mut dex_entries = apk
        .entries()?
        .into_iter()
        .filter(|entry| dex::is_dex_file(&entry.name))
        .collect::<Vec<_>>();

    dex_entries.sort_by(|left, right| left.name.cmp(&right.name));

    if dex_entries.is_empty() {
        return Err(WinedroidError::new("APK does not contain any DEX files"));
    }

    let mut files = Vec::with_capacity(dex_entries.len());

    for entry in dex_entries {
        let data = {
            let _span = trace::stat_span("perf", "runtime read full dex entry");
            apk.read_required_file(&entry.name)?
        };
        let file = {
            let _span = trace::stat_span("perf", "runtime parse full dex file");
            dex::parse_dex_file(entry.name, data)?
        };
        files.push(file);
    }

    Ok(files)
}

fn load_apk_resources(apk_path: &Path) -> Result<Option<Vec<u8>>> {
    if let Some(path) = installed_runtime_dir(apk_path).map(|dir| dir.join("resources.arsc")) {
        if path.exists() {
            return fs::read(&path).map(Some).map_err(|error| {
                WinedroidError::with_source(
                    format!(
                        "failed to read installed resources.arsc `{}`",
                        path.display()
                    ),
                    error,
                )
            });
        }
    }

    let mut apk = ApkArchive::open(apk_path)?;

    apk.read_optional_file("resources.arsc")
}

fn installed_runtime_dir(apk_path: &Path) -> Option<PathBuf> {
    if apk_path.file_name().and_then(|name| name.to_str()) != Some("source.apk") {
        return None;
    }

    let parent = apk_path.parent()?;
    if parent.as_os_str().is_empty() {
        return None;
    }

    Some(parent.join("runtime"))
}

fn collect_method_matches(
    program: &DexProgram,
    loaded_class: &LoadedClass,
    encoded_methods: &[DexEncodedMethod],
    method_name: &str,
    matches: &mut Vec<ResolvedMethod>,
) -> Result<()> {
    let dex_file = &program.dex_files[loaded_class.dex_file_index];

    for encoded_method in encoded_methods {
        let method = program.method_id(loaded_class.dex_file_index, encoded_method.method_index)?;

        if method.name == method_name {
            matches.push(resolved_method(
                loaded_class.dex_file_index,
                dex_file,
                &loaded_class.class_def,
                encoded_method.clone(),
                &method,
            ));
        }
    }

    Ok(())
}

fn collect_exact_method_matches(
    program: &DexProgram,
    loaded_class: &LoadedClass,
    encoded_methods: &[DexEncodedMethod],
    expected_method: &DexMethodId,
    expected_proto_descriptor: &str,
    matches: &mut Vec<ResolvedMethod>,
) -> Result<()> {
    let dex_file = &program.dex_files[loaded_class.dex_file_index];

    for encoded_method in encoded_methods {
        let method = program.method_id(loaded_class.dex_file_index, encoded_method.method_index)?;

        if method.name != expected_method.name {
            continue;
        }

        if method.proto.descriptor() != expected_proto_descriptor {
            continue;
        }

        matches.push(resolved_method(
            loaded_class.dex_file_index,
            dex_file,
            &loaded_class.class_def,
            encoded_method.clone(),
            &method,
        ));
    }

    Ok(())
}

fn resolved_method(
    dex_file_index: usize,
    dex_file: &DexFile,
    class_def: &DexClassDef,
    encoded_method: DexEncodedMethod,
    method: &DexMethodId,
) -> ResolvedMethod {
    ResolvedMethod {
        dex_file_index,
        dex_file_name: dex_file.source_name().to_owned(),
        class_descriptor: class_def.descriptor.clone(),
        encoded_method,
        method: method.clone(),
    }
}

fn matching_prototypes_display(matches: &[ResolvedMethod]) -> String {
    matches
        .iter()
        .map(|resolved| resolved.method.proto.descriptor())
        .collect::<Vec<_>>()
        .join(", ")
}

// cite: art class_linker.cc#ResolveField
// cite: frameworks-base ViewGroup.java#LayoutParams
fn framework_field_declaring_class(field: &DexFieldId) -> Option<&'static str> {
    if field.class_descriptor == "Landroid/view/WindowManager$LayoutParams;"
        && matches!(field.name.as_str(), "width" | "height")
        && field.type_descriptor == "I"
    {
        return Some("Landroid/view/ViewGroup$LayoutParams;");
    }

    None
}

fn is_host_browser_url(value: &str) -> bool {
    let Some((scheme, _rest)) = value.split_once(':') else {
        return false;
    };

    scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
}

fn print_dex_run_summary(apk_path: &Path, resolved: &ResolvedMethod, code: &DexCodeItem) {
    println!("DEX run target");
    println!("  apk: {}", apk_path.display());
    println!("  dex file: {}", resolved.dex_file_name);
    println!("  class: {}", resolved.class_descriptor);
    println!("  method: {}", resolved.method.display_signature());
    println!("  method kind: {}", resolved.encoded_method.kind);
    println!("  code offset: 0x{:x}", resolved.encoded_method.code_offset);
    println!("  registers: {}", code.registers_size);
    println!("  ins: {}", code.ins_size);
    println!("  outs: {}", code.outs_size);
    println!("  tries: {}", code.tries_size);
    println!("  instructions: {}", code.instructions.len());
    println!();
}

fn method_execution_error(resolved: &ResolvedMethod, error: WinedroidError) -> WinedroidError {
    WinedroidError::with_source(
        format!(
            "while executing DEX method\n  dex file: {}\n  class: {}\n  method: {}",
            resolved.dex_file_name,
            resolved.class_descriptor,
            resolved.method.display_signature()
        ),
        error,
    )
}

#[cfg(test)]
mod tests;
