use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore Reader.java#Reader
// cite: libcore Writer.java#Writer
// cite: libcore InputStreamReader.java#InputStreamReader
// cite: libcore OutputStreamWriter.java#OutputStreamWriter
// cite: libcore BufferedReader.java#BufferedReader
// cite: libcore BufferedWriter.java#BufferedWriter
// cite: libcore StringReader.java#StringReader
// cite: libcore StringWriter.java#StringWriter
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Readable;",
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
        descriptor: "Ljava/io/Reader;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Readable;", "Ljava/io/Closeable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "readLine",
                proto: "()Ljava/lang/String;",
                handler: reader_read_line,
            },
            // cite: libcore Reader.java#read, close
            MethodSpec {
                name: "read",
                proto: "()I",
                handler: reader_read_char,
            },
            MethodSpec {
                name: "read",
                proto: "([CII)I",
                handler: reader_read_buffer,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: reader_close,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/InputStreamReader;",
        superclass: Some("Ljava/io/Reader;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore InputStreamReader.java#InputStreamReader
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/InputStream;)V",
                handler: init_delegate,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/InputStream;Ljava/lang/String;)V",
                handler: init_delegate,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/InputStream;Ljava/nio/charset/Charset;)V",
                handler: init_delegate,
            },
            MethodSpec {
                name: "readLine",
                proto: "()Ljava/lang/String;",
                handler: reader_read_line,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FileReader;",
        superclass: Some("Ljava/io/InputStreamReader;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore FileReader.java#FileReader
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/File;)V",
                handler: file_reader_init,
            },
            MethodSpec {
                name: "readLine",
                proto: "()Ljava/lang/String;",
                handler: reader_read_line,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/BufferedReader;",
        superclass: Some("Ljava/io/Reader;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore BufferedReader.java#BufferedReader, readLine, close
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/Reader;)V",
                handler: init_delegate,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/Reader;I)V",
                handler: init_delegate,
            },
            MethodSpec {
                name: "readLine",
                proto: "()Ljava/lang/String;",
                handler: reader_read_line,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/StringReader;",
        superclass: Some("Ljava/io/Reader;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore StringReader.java#StringReader, read, close
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;)V",
                handler: string_reader_init,
            },
            MethodSpec {
                name: "read",
                proto: "()I",
                handler: string_reader_read_char,
            },
            MethodSpec {
                name: "read",
                proto: "([CII)I",
                handler: string_reader_read_buffer,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: string_reader_close,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/Writer;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/lang/Appendable;",
            "Ljava/io/Closeable;",
            "Ljava/io/Flushable;",
        ],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Writer.java#write, append, flush, close
            MethodSpec {
                name: "write",
                proto: "(Ljava/lang/String;)V",
                handler: writer_write_string,
            },
            MethodSpec {
                name: "write",
                proto: "(Ljava/lang/String;II)V",
                handler: writer_write_string_range,
            },
            MethodSpec {
                name: "write",
                proto: "(I)V",
                handler: writer_write_char,
            },
            MethodSpec {
                name: "append",
                proto: "(Ljava/lang/CharSequence;)Ljava/io/Writer;",
                handler: writer_append,
            },
            MethodSpec {
                name: "append",
                proto: "(Ljava/lang/CharSequence;II)Ljava/io/Writer;",
                handler: writer_append_range,
            },
            MethodSpec {
                name: "append",
                proto: "(C)Ljava/io/Writer;",
                handler: writer_append_char,
            },
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: writer_flush_or_close,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: writer_flush_or_close,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/OutputStreamWriter;",
        superclass: Some("Ljava/io/Writer;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/FileWriter;",
        superclass: Some("Ljava/io/OutputStreamWriter;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore FileWriter.java#FileWriter
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/File;)V",
                handler: file_writer_init,
            },
            MethodSpec {
                name: "write",
                proto: "(Ljava/lang/String;)V",
                handler: file_writer_write_string,
            },
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/BufferedWriter;",
        superclass: Some("Ljava/io/Writer;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore BufferedWriter.java#BufferedWriter
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/Writer;)V",
                handler: init_delegate,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/io/Writer;I)V",
                handler: init_delegate,
            },
            MethodSpec {
                name: "write",
                proto: "(Ljava/lang/String;)V",
                handler: file_writer_write_string,
            },
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/io/StringWriter;",
        superclass: Some("Ljava/io/Writer;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore StringWriter.java#StringWriter, write, append, toString, flush, close
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: string_writer_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: string_writer_init,
            },
            MethodSpec {
                name: "write",
                proto: "(Ljava/lang/String;)V",
                handler: string_writer_write_string,
            },
            MethodSpec {
                name: "write",
                proto: "(Ljava/lang/String;II)V",
                handler: string_writer_write_string_range,
            },
            MethodSpec {
                name: "write",
                proto: "(I)V",
                handler: string_writer_write_char,
            },
            MethodSpec {
                name: "append",
                proto: "(Ljava/lang/CharSequence;)Ljava/io/StringWriter;",
                handler: string_writer_append,
            },
            MethodSpec {
                name: "append",
                proto: "(Ljava/lang/CharSequence;II)Ljava/io/StringWriter;",
                handler: string_writer_append_range,
            },
            MethodSpec {
                name: "append",
                proto: "(C)Ljava/io/StringWriter;",
                handler: string_writer_append_char,
            },
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: string_writer_to_string,
            },
            MethodSpec {
                name: "flush",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn init_delegate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_reader_delegate(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn file_reader_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().initialize_file_reader_from_file(invocation))
}

fn reader_read_line(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .reader_read_line(receiver)
        .map(DexExecutionResult::Value))
}

fn string_reader_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_string_reader(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn string_reader_read_char(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_string_reader_char(invocation)
        .map(DexExecutionResult::Int))
}

fn string_reader_read_buffer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_string_reader_buffer(invocation)
        .map(DexExecutionResult::Int))
}

fn string_reader_close(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .close_string_reader(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn reader_read_char(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .require_string_reader_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(call
        .vm()
        .read_string_reader_char(invocation)
        .map(DexExecutionResult::Int))
}

fn reader_read_buffer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .require_string_reader_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(call
        .vm()
        .read_string_reader_buffer(invocation)
        .map(DexExecutionResult::Int))
}

fn reader_close(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .require_string_reader_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(call
        .vm()
        .close_string_reader(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn file_writer_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().initialize_file_writer_from_file(invocation))
}

fn file_writer_write_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .file_writer_write_string(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn writer_write_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().file_writer_write_string(invocation).is_some() {
        return Ok(Some(DexExecutionResult::Void));
    }
    if call
        .vm()
        .require_string_writer_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(call
        .vm()
        .write_string_writer_string(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn writer_write_string_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .require_string_writer_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(call
        .vm()
        .write_string_writer_string_range(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn writer_write_char(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .require_string_writer_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(call
        .vm()
        .write_string_writer_char(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn writer_append(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .require_string_writer_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(call
        .vm()
        .append_string_writer(invocation)
        .map(DexExecutionResult::Value))
}

fn writer_append_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .require_string_writer_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(call
        .vm()
        .append_string_writer_range(invocation)
        .map(DexExecutionResult::Value))
}

fn writer_append_char(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .require_string_writer_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(call
        .vm()
        .append_string_writer_char(invocation)
        .map(DexExecutionResult::Value))
}

fn writer_flush_or_close(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .require_string_writer_receiver(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn string_writer_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_string_writer(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn string_writer_write_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_string_writer_string(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn string_writer_write_string_range(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_string_writer_string_range(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn string_writer_write_char(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_string_writer_char(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn string_writer_append(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .append_string_writer(invocation)
        .map(DexExecutionResult::Value))
}

fn string_writer_append_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .append_string_writer_range(invocation)
        .map(DexExecutionResult::Value))
}

fn string_writer_append_char(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .append_string_writer_char(invocation)
        .map(DexExecutionResult::Value))
}

fn string_writer_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .string_writer_to_string(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(Rc::from(value)))))
}
