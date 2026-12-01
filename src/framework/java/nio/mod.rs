pub(crate) mod buffers;
pub(crate) mod charset;
pub(crate) mod impls;

use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore FileChannel.java#FileChannel
// cite: libcore FileLock.java#FileLock
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/nio/channels/Channel;",
        superclass: None,
        interfaces: &["Ljava/io/Closeable;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/nio/channels/InterruptibleChannel;",
        superclass: None,
        interfaces: &["Ljava/nio/channels/Channel;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/nio/channels/spi/AbstractInterruptibleChannel;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/nio/channels/Channel;",
            "Ljava/nio/channels/InterruptibleChannel;",
        ],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "close",
            proto: "()V",
            handler: noop_void,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/nio/channels/FileChannel;",
        superclass: Some("Ljava/nio/channels/spi/AbstractInterruptibleChannel;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore FileChannel.java#lock
            MethodSpec {
                name: "lock",
                proto: "()Ljava/nio/channels/FileLock;",
                handler: file_channel_lock,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/nio/channels/FileLock;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/AutoCloseable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn file_channel_lock(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    let DexValue::Reference(reference) = &args[0] else {
        return Ok(None);
    };
    let Some(path) = reference.strip_prefix("Ljava/nio/channels/FileChannel;:") else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Ljava/nio/channels/FileLock;:{path}")),
    ))))
}
