use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

// cite: frameworks-base DisplayManager.java#DisplayManager, getDisplay
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/hardware/display/DisplayManager;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "getDisplay",
            proto: "(I)Landroid/view/Display;",
            handler: get_display,
        },
        MethodSpec {
            name: "getDisplays",
            proto: "()[Landroid/view/Display;",
            handler: get_displays,
        },
        MethodSpec {
            name: "registerDisplayListener",
            proto:
                "(Landroid/hardware/display/DisplayManager$DisplayListener;Landroid/os/Handler;)V",
            handler: noop_void,
        },
        MethodSpec {
            name: "unregisterDisplayListener",
            proto: "(Landroid/hardware/display/DisplayManager$DisplayListener;)V",
            handler: noop_void,
        },
    ],
}];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn get_display(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/view/Display;:default"),
    ))))
}

fn get_displays(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let display = DexValue::Reference(Rc::from("Landroid/view/Display;:default"));
    Ok(Some(DexExecutionResult::Value(call.alloc_filled_array(
        "[Landroid/view/Display;",
        vec![display],
    ))))
}
