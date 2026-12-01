use crate::dex::DexFieldId;
use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base LinearLayout.java#LinearLayout, LayoutParams
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/widget/LinearLayout;",
        superclass: Some("Landroid/view/ViewGroup;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base LinearLayout.java#LinearLayout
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
            // cite: frameworks-base LinearLayout.java#setOrientation
            MethodSpec {
                name: "setOrientation",
                proto: "(I)V",
                handler: set_orientation,
            },
            // cite: frameworks-base LinearLayout.java#setGravity
            MethodSpec {
                name: "setGravity",
                proto: "(I)V",
                handler: set_gravity,
            },
            // cite: frameworks-base LinearLayout.java#shouldDelayChildPressedState
            MethodSpec {
                name: "shouldDelayChildPressedState",
                proto: "()Z",
                handler: should_delay_child_pressed_state,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/widget/LinearLayout$LayoutParams;",
        superclass: Some("Landroid/view/ViewGroup$MarginLayoutParams;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base LinearLayout.java#LayoutParams
            MethodSpec {
                name: "<init>",
                proto: "(II)V",
                handler: layout_params_init_size,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIF)V",
                handler: layout_params_init_size_and_weight,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn set_orientation(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let field = DexFieldId {
        class_descriptor: "Landroid/widget/LinearLayout;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "orientation".to_owned(),
    };
    Ok(call
        .vm()
        .write_view_int_field_and_request_layout(invocation, &field)
        .map(|()| DexExecutionResult::Void))
}

fn set_gravity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let field = DexFieldId {
        class_descriptor: "Landroid/widget/LinearLayout;".to_owned(),
        type_descriptor: "I".to_owned(),
        name: "gravity".to_owned(),
    };
    Ok(call
        .vm()
        .write_view_int_field_and_request_layout(invocation, &field)
        .map(|()| DexExecutionResult::Void))
}

fn should_delay_child_pressed_state(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(0)))
}

fn layout_params_init_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_view_group_layout_params_size(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn layout_params_init_size_and_weight(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_linear_layout_params_size_and_weight(invocation)
        .map(|()| DexExecutionResult::Void))
}
