use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base Surface.java#Surface, isValid, release
// cite: frameworks-base SurfaceView.java#SurfaceView, getHolder
// cite: frameworks-base SurfaceHolder.java#SurfaceHolder, addCallback, getSurface
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/Surface;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Object;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "isValid",
                proto: "()Z",
                handler: return_one,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceHolder;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "addCallback",
                proto: "(Landroid/view/SurfaceHolder$Callback;)V",
                handler: holder_add_callback,
            },
            MethodSpec {
                name: "removeCallback",
                proto: "(Landroid/view/SurfaceHolder$Callback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getSurface",
                proto: "()Landroid/view/Surface;",
                handler: holder_get_surface,
            },
            MethodSpec {
                name: "setFormat",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setFixedSize",
                proto: "(II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSizeFromLayout",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceHolder$Callback;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "surfaceCreated",
                proto: "(Landroid/view/SurfaceHolder;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "surfaceChanged",
                proto: "(Landroid/view/SurfaceHolder;III)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "surfaceDestroyed",
                proto: "(Landroid/view/SurfaceHolder;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceView;",
        superclass: Some("Landroid/view/View;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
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
            MethodSpec {
                name: "getHolder",
                proto: "()Landroid/view/SurfaceHolder;",
                handler: surface_view_get_holder,
            },
            MethodSpec {
                name: "setZOrderOnTop",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setZOrderMediaOverlay",
                proto: "(Z)V",
                handler: noop_void,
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

fn surface_view_get_holder(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .surface_view_get_holder(invocation)
        .map(DexExecutionResult::Value))
}

fn holder_get_surface(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .surface_holder_get_surface(invocation)
        .map(DexExecutionResult::Value))
}

fn holder_add_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.program().surface_holder_add_callback(invocation, 1)?;
    Ok(Some(DexExecutionResult::Void))
}
