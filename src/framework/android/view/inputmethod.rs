use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE,
    ACC_PUBLIC, ACC_STATIC,
};

// cite: frameworks-base InputType.java#InputType
// cite: frameworks-base InputConnection.java#InputConnection
// cite: frameworks-base InputConnectionWrapper.java#InputConnectionWrapper
// cite: frameworks-base EditorInfo.java#EditorInfo
// cite: frameworks-base InputMethodManager.java#InputMethodManager
// cite: frameworks-base CursorAnchorInfo.java#CursorAnchorInfo, Builder
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/text/InputType;",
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
        descriptor: "Landroid/view/inputmethod/InputConnection;",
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
        descriptor: "Landroid/view/inputmethod/InputConnectionWrapper;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/view/inputmethod/InputConnection;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base InputConnectionWrapper.java#InputConnectionWrapper
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/view/inputmethod/InputConnection;Z)V",
                handler: init,
            },
            // cite: frameworks-base InputConnectionWrapper.java#setTarget
            MethodSpec {
                name: "setTarget",
                proto: "(Landroid/view/inputmethod/InputConnection;)V",
                handler: set_target,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/inputmethod/EditorInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/text/InputType;", "Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base EditorInfo.java#setInitialSurroundingSubText, setInitialToolType, setSupportedHandwritingGestures
            MethodSpec {
                name: "setInitialSurroundingSubText",
                proto: "(Ljava/lang/CharSequence;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setInitialSurroundingText",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setInitialToolType",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setStylusHandwritingEnabled",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSupportedHandwritingGestures",
                proto: "(Ljava/util/List;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSupportedHandwritingGesturePreviews",
                proto: "(Ljava/util/Set;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/inputmethod/InputMethodManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base InputMethodManager.java#updateSelection, updateCursorAnchorInfo, updateExtractedText
            MethodSpec {
                name: "updateSelection",
                proto: "(Landroid/view/View;IIII)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "updateCursorAnchorInfo",
                proto: "(Landroid/view/View;Landroid/view/inputmethod/CursorAnchorInfo;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "updateExtractedText",
                proto: "(Landroid/view/View;ILandroid/view/inputmethod/ExtractedText;)V",
                handler: noop_void,
            },
            // cite: frameworks-base InputMethodManager.java#isActive
            MethodSpec {
                name: "isActive",
                proto: "(Landroid/view/View;)Z",
                handler: return_one,
            },
            MethodSpec {
                name: "isActive",
                proto: "()Z",
                handler: return_one,
            },
            // cite: frameworks-base InputMethodManager.java#restartInput
            MethodSpec {
                name: "restartInput",
                proto: "(Landroid/view/View;)V",
                handler: restart_input,
            },
            // cite: frameworks-base InputMethodManager.java#showSoftInput
            MethodSpec {
                name: "showSoftInput",
                proto: "(Landroid/view/View;I)Z",
                handler: show_soft_input,
            },
            // cite: frameworks-base InputMethodManager.java#hideSoftInputFromWindow, toggleSoftInput
            MethodSpec {
                name: "hideSoftInputFromWindow",
                proto: "(Landroid/os/IBinder;I)Z",
                handler: return_one,
            },
            MethodSpec {
                name: "hideSoftInputFromWindow",
                proto: "(Landroid/os/IBinder;ILandroid/os/ResultReceiver;)Z",
                handler: return_one,
            },
            MethodSpec {
                name: "hideSoftInputFromView",
                proto: "(Landroid/view/View;I)Z",
                handler: return_one,
            },
            MethodSpec {
                name: "toggleSoftInput",
                proto: "(II)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/inputmethod/CursorAnchorInfo$Builder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base CursorAnchorInfo.java#Builder
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: cursor_anchor_builder_init,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm().input_connection_wrapper_init(invocation);
    Ok(Some(DexExecutionResult::Void))
}

fn set_target(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm().input_connection_wrapper_set_target(invocation);
    Ok(Some(DexExecutionResult::Void))
}

fn restart_input(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn show_soft_input(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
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
    Ok(Some(DexExecutionResult::Int(1)))
}

fn cursor_anchor_builder_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}
