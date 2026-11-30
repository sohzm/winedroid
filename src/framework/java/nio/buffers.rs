use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexInvocation, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC,
};

// cite: libcore Buffer.java#Buffer
// cite: libcore ByteBuffer.java#ByteBuffer
// cite: libcore ByteOrder.java#ByteOrder
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/nio/Buffer;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Buffer.java#position
            MethodSpec {
                name: "position",
                proto: "()I",
                handler: buffer_position,
            },
            // cite: libcore Buffer.java#position(int)
            MethodSpec {
                name: "position",
                proto: "(I)Ljava/nio/Buffer;",
                handler: buffer_set_position,
            },
            // cite: libcore Buffer.java#limit
            MethodSpec {
                name: "limit",
                proto: "()I",
                handler: buffer_limit,
            },
            // cite: libcore Buffer.java#limit(int)
            MethodSpec {
                name: "limit",
                proto: "(I)Ljava/nio/Buffer;",
                handler: buffer_set_limit,
            },
            // cite: libcore Buffer.java#capacity
            MethodSpec {
                name: "capacity",
                proto: "()I",
                handler: buffer_capacity,
            },
            // cite: libcore Buffer.java#remaining
            MethodSpec {
                name: "remaining",
                proto: "()I",
                handler: buffer_remaining,
            },
            // cite: libcore Buffer.java#hasRemaining
            MethodSpec {
                name: "hasRemaining",
                proto: "()Z",
                handler: buffer_has_remaining,
            },
            // cite: libcore Buffer.java#flip
            MethodSpec {
                name: "flip",
                proto: "()Ljava/nio/Buffer;",
                handler: buffer_flip,
            },
            // cite: libcore Buffer.java#rewind
            MethodSpec {
                name: "rewind",
                proto: "()Ljava/nio/Buffer;",
                handler: buffer_rewind,
            },
            // cite: libcore Buffer.java#clear
            MethodSpec {
                name: "clear",
                proto: "()Ljava/nio/Buffer;",
                handler: buffer_clear,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/nio/ByteBuffer;",
        superclass: Some("Ljava/nio/Buffer;"),
        interfaces: &["Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ByteBuffer.java#allocateDirect
            MethodSpec {
                name: "allocateDirect",
                proto: "(I)Ljava/nio/ByteBuffer;",
                handler: allocate,
            },
            // cite: libcore ByteBuffer.java#allocate
            MethodSpec {
                name: "allocate",
                proto: "(I)Ljava/nio/ByteBuffer;",
                handler: allocate,
            },
            // cite: libcore ByteBuffer.java#wrap
            MethodSpec {
                name: "wrap",
                proto: "([B)Ljava/nio/ByteBuffer;",
                handler: wrap,
            },
            // cite: libcore ByteBuffer.java#position(int)
            MethodSpec {
                name: "position",
                proto: "(I)Ljava/nio/Buffer;",
                handler: buffer_set_position,
            },
            // cite: libcore ByteBuffer.java#limit(int)
            MethodSpec {
                name: "limit",
                proto: "(I)Ljava/nio/Buffer;",
                handler: buffer_set_limit,
            },
            // cite: libcore ByteBuffer.java#rewind
            MethodSpec {
                name: "rewind",
                proto: "()Ljava/nio/Buffer;",
                handler: buffer_rewind,
            },
            // cite: libcore ByteBuffer.java#order()
            MethodSpec {
                name: "order",
                proto: "()Ljava/nio/ByteOrder;",
                handler: buffer_order,
            },
            // cite: libcore ByteBuffer.java#order(ByteOrder)
            MethodSpec {
                name: "order",
                proto: "(Ljava/nio/ByteOrder;)Ljava/nio/ByteBuffer;",
                handler: buffer_set_order,
            },
            // cite: libcore ByteBuffer.java#put(byte)
            MethodSpec {
                name: "put",
                proto: "(B)Ljava/nio/ByteBuffer;",
                handler: put_byte,
            },
            // cite: libcore ByteBuffer.java#put(byte[])
            MethodSpec {
                name: "put",
                proto: "([B)Ljava/nio/ByteBuffer;",
                handler: put_bytes,
            },
            // cite: libcore ByteBuffer.java#put(byte[], int, int)
            MethodSpec {
                name: "put",
                proto: "([BII)Ljava/nio/ByteBuffer;",
                handler: put_bytes_range,
            },
            // cite: libcore ByteBuffer.java#putShort
            MethodSpec {
                name: "putShort",
                proto: "(S)Ljava/nio/ByteBuffer;",
                handler: put_short,
            },
            // cite: libcore ByteBuffer.java#putInt
            MethodSpec {
                name: "putInt",
                proto: "(I)Ljava/nio/ByteBuffer;",
                handler: put_int,
            },
            // cite: libcore ByteBuffer.java#putLong
            MethodSpec {
                name: "putLong",
                proto: "(J)Ljava/nio/ByteBuffer;",
                handler: put_long,
            },
            // cite: libcore ByteBuffer.java#putFloat
            MethodSpec {
                name: "putFloat",
                proto: "(F)Ljava/nio/ByteBuffer;",
                handler: put_float,
            },
            // cite: libcore ByteBuffer.java#putDouble
            MethodSpec {
                name: "putDouble",
                proto: "(D)Ljava/nio/ByteBuffer;",
                handler: put_double,
            },
            // cite: libcore ByteBuffer.java#get()
            MethodSpec {
                name: "get",
                proto: "()B",
                handler: get_byte,
            },
            // cite: libcore ByteBuffer.java#get(byte[])
            MethodSpec {
                name: "get",
                proto: "([B)Ljava/nio/ByteBuffer;",
                handler: get_bytes,
            },
            // cite: libcore ByteBuffer.java#getShort
            MethodSpec {
                name: "getShort",
                proto: "()S",
                handler: get_short,
            },
            // cite: libcore ByteBuffer.java#getInt
            MethodSpec {
                name: "getInt",
                proto: "()I",
                handler: get_int,
            },
            // cite: libcore ByteBuffer.java#getLong
            MethodSpec {
                name: "getLong",
                proto: "()J",
                handler: get_long,
            },
            // cite: libcore ByteBuffer.java#getFloat
            MethodSpec {
                name: "getFloat",
                proto: "()F",
                handler: get_float,
            },
            // cite: libcore ByteBuffer.java#getDouble
            MethodSpec {
                name: "getDouble",
                proto: "()D",
                handler: get_double,
            },
            // cite: libcore ByteBuffer.java#getChar
            MethodSpec {
                name: "getChar",
                proto: "()C",
                handler: get_char,
            },
            // cite: libcore ByteBuffer.java#array
            MethodSpec {
                name: "array",
                proto: "()[B",
                handler: array,
            },
            // cite: libcore ByteBuffer.java#arrayOffset
            MethodSpec {
                name: "arrayOffset",
                proto: "()I",
                handler: array_offset,
            },
            // cite: libcore ByteBuffer.java#hasArray
            MethodSpec {
                name: "hasArray",
                proto: "()Z",
                handler: has_array,
            },
            // cite: libcore ByteBuffer.java#isDirect
            MethodSpec {
                name: "isDirect",
                proto: "()Z",
                handler: is_direct,
            },
            // cite: libcore ByteBuffer.java#duplicate
            MethodSpec {
                name: "duplicate",
                proto: "()Ljava/nio/ByteBuffer;",
                handler: duplicate,
            },
            // cite: libcore ByteBuffer.java#slice
            MethodSpec {
                name: "slice",
                proto: "()Ljava/nio/ByteBuffer;",
                handler: slice,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/nio/ByteOrder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            // cite: libcore ByteOrder.java#BIG_ENDIAN
            StaticFieldSpec {
                name: "BIG_ENDIAN",
                type_descriptor: "Ljava/nio/ByteOrder;",
                value: StaticFieldValue::Dynamic(big_endian),
            },
            // cite: libcore ByteOrder.java#LITTLE_ENDIAN
            StaticFieldSpec {
                name: "LITTLE_ENDIAN",
                type_descriptor: "Ljava/nio/ByteOrder;",
                value: StaticFieldValue::Dynamic(little_endian),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: libcore ByteOrder.java#nativeOrder
            MethodSpec {
                name: "nativeOrder",
                proto: "()Ljava/nio/ByteOrder;",
                handler: native_order,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/nio/CharBuffer;",
        superclass: Some("Ljava/nio/Buffer;"),
        interfaces: &["Ljava/lang/CharSequence;", "Ljava/lang/Appendable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn byte_order(name: &str) -> DexValue {
    DexValue::Reference(Rc::from(format!("Ljava/nio/ByteOrder;:{name}")))
}

fn big_endian(_context: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(byte_order("big"))
}

fn little_endian(_context: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(byte_order("little"))
}

fn native_order(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(byte_order("little"))))
}

fn invocation<'a>(call: &'a FrameworkCall<'_>) -> Option<&'a DexInvocation> {
    call.invocation()
}

fn allocate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_allocate(invocation)
        .map(DexExecutionResult::Value))
}

fn wrap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_wrap(invocation)
        .map(DexExecutionResult::Value))
}

fn buffer_position(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_position(invocation)
        .map(DexExecutionResult::Int))
}

fn buffer_set_position(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_set_position(invocation)
        .map(DexExecutionResult::Value))
}

fn buffer_limit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_limit(invocation)
        .map(DexExecutionResult::Int))
}

fn buffer_set_limit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_set_limit(invocation)
        .map(DexExecutionResult::Value))
}

fn buffer_capacity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_capacity(invocation)
        .map(DexExecutionResult::Int))
}

fn buffer_remaining(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_remaining(invocation)
        .map(DexExecutionResult::Int))
}

fn buffer_has_remaining(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_has_remaining(invocation)
        .map(|value| DexExecutionResult::Int(i32::from(value))))
}

fn buffer_flip(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_flip(invocation)
        .map(DexExecutionResult::Value))
}

fn buffer_rewind(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_rewind(invocation)
        .map(DexExecutionResult::Value))
}

fn buffer_clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_clear(invocation)
        .map(DexExecutionResult::Value))
}

fn buffer_order(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_order(invocation)
        .map(DexExecutionResult::Value))
}

fn buffer_set_order(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_set_order(invocation)
        .map(DexExecutionResult::Value))
}

fn put_byte(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_put_byte(invocation)
        .map(DexExecutionResult::Value))
}

fn put_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_put_bytes(invocation)
        .map(DexExecutionResult::Value))
}

fn put_bytes_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_put_bytes_range(invocation)
        .map(DexExecutionResult::Value))
}

fn put_short(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_put_short(invocation)
        .map(DexExecutionResult::Value))
}

fn put_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_put_int(invocation)
        .map(DexExecutionResult::Value))
}

fn put_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_put_long(invocation)
        .map(DexExecutionResult::Value))
}

fn put_float(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_put_float(invocation)
        .map(DexExecutionResult::Value))
}

fn put_double(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_put_double(invocation)
        .map(DexExecutionResult::Value))
}

fn get_byte(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_get_byte(invocation)
        .map(DexExecutionResult::Int))
}

fn get_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_get_bytes(invocation)
        .map(DexExecutionResult::Value))
}

fn get_short(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_get_short(invocation)
        .map(DexExecutionResult::Int))
}

fn get_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_get_int(invocation)
        .map(DexExecutionResult::Int))
}

fn get_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_get_long(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn get_float(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_get_float(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_double(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_get_double(invocation)
        .map(|bits| DexExecutionResult::Value(DexValue::Long(bits))))
}

fn get_char(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_get_char(invocation)
        .map(DexExecutionResult::Int))
}

fn array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_array(invocation)
        .map(DexExecutionResult::Value))
}

fn array_offset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_array_offset(invocation)
        .map(DexExecutionResult::Int))
}

fn has_array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_has_array(invocation)
        .map(|value| DexExecutionResult::Int(i32::from(value))))
}

fn is_direct(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_is_direct(invocation)
        .map(|value| DexExecutionResult::Int(i32::from(value))))
}

fn duplicate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_duplicate(invocation)
        .map(DexExecutionResult::Value))
}

fn slice(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = invocation(call) else {
        return Ok(None);
    };
    Ok(call
        .program()
        .byte_buffer_slice(invocation)
        .map(DexExecutionResult::Value))
}
