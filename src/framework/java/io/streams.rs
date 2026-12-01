use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::java::text::impls as java_text;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore Closeable.java#Closeable
// cite: libcore Flushable.java#Flushable
// cite: libcore Serializable.java#Serializable
// cite: libcore InputStream.java#InputStream
// cite: libcore OutputStream.java#OutputStream
// cite: libcore FilterOutputStream.java#FilterOutputStream
// cite: libcore ByteArrayOutputStream.java#ByteArrayOutputStream
// cite: libcore PrintStream.java#PrintStream
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/io/Closeable;",
        superclass: None,
        interfaces: &["Ljava/lang/AutoCloseable;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Closeable.java#close
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/Flushable;",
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
        descriptor: "Ljava/io/Serializable;",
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
        descriptor: "Ljava/io/IOException;",
        superclass: Some("Ljava/lang/Exception;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FileNotFoundException;",
        superclass: Some("Ljava/io/IOException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/InputStream;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Closeable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore InputStream.java#close
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: input_stream_close,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FileInputStream;",
        superclass: Some("Ljava/io/InputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "(Ljava/io/File;)V",
            handler: file_input_stream_init,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/OutputStream;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Closeable;", "Ljava/io/Flushable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FilterOutputStream;",
        superclass: Some("Ljava/io/OutputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FileOutputStream;",
        superclass: Some("Ljava/io/OutputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/File;)V",
                handler: file_output_stream_init,
            },
            MethodSpec {
                name: "getChannel",
                proto: "()Ljava/nio/channels/FileChannel;",
                handler: file_output_stream_get_channel,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/ByteArrayOutputStream;",
        superclass: Some("Ljava/io/OutputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ByteArrayOutputStream.java#ByteArrayOutputStream, toByteArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "toByteArray",
                proto: "()[B",
                handler: byte_array_output_stream_to_byte_array,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/DataOutputStream;",
        superclass: Some("Ljava/io/FilterOutputStream;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/OutputStream;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeShort",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeInt",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeByte",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeBoolean",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "writeUTF",
                proto: "(Ljava/lang/String;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: return_zero,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/PrintStream;",
        superclass: Some("Ljava/io/FilterOutputStream;"),
        interfaces: &["Ljava/lang/Appendable;", "Ljava/io/Closeable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "print",
                proto: "(Ljava/lang/Object;)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "print",
                proto: "(Ljava/lang/String;)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "print",
                proto: "(I)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "print",
                proto: "(Z)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "println",
                proto: "(Ljava/lang/Object;)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "println",
                proto: "(Ljava/lang/String;)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "println",
                proto: "(I)V",
                handler: print_stream_write,
            },
            MethodSpec {
                name: "println",
                proto: "(Z)V",
                handler: print_stream_write,
            },
        ],
    },
];

fn print_stream_write(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if java_text::print_stream_write(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn input_stream_close(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    if let Some(key) = call.vm().resolve_input_stream_key(receiver) {
        call.io_net_mut().input_stream_values.remove(&key);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn file_input_stream_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().initialize_file_input_stream_from_file(invocation))
}

fn file_output_stream_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_file_output_stream_from_file(invocation))
}

fn file_output_stream_get_channel(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .file_output_stream_channel(invocation)
        .map(DexExecutionResult::Value))
}

fn byte_array_output_stream_to_byte_array(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.alloc_filled_array("[B", Vec::new()),
    )))
}
