use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::java::lang::{core_impl as java_core, primitives_impl as java_primitives};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, FrameworkNewInstanceKind, MethodSpec,
    StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC,
};

const NUMBER_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "intValue",
        proto: "()I",
        handler: integer_int_value,
    },
    // cite: libcore Integer.java#shortValue
    MethodSpec {
        name: "shortValue",
        proto: "()S",
        handler: integer_short_value,
    },
    MethodSpec {
        name: "longValue",
        proto: "()J",
        handler: long_long_value,
    },
    MethodSpec {
        name: "floatValue",
        proto: "()F",
        handler: float_float_value,
    },
    MethodSpec {
        name: "doubleValue",
        proto: "()D",
        handler: double_double_value,
    },
];

const BOOLEAN_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "valueOf",
        proto: "(Z)Ljava/lang/Boolean;",
        handler: boolean_value_of,
    },
    MethodSpec {
        name: "booleanValue",
        proto: "()Z",
        handler: boolean_boolean_value,
    },
    // cite: libcore Boolean.java#parseBoolean
    MethodSpec {
        name: "parseBoolean",
        proto: "(Ljava/lang/String;)Z",
        handler: boolean_parse_boolean,
    },
    MethodSpec {
        name: "hashCode",
        proto: "(Z)I",
        handler: boolean_hash_code_static,
    },
    MethodSpec {
        name: "hashCode",
        proto: "()I",
        handler: boolean_hash_code,
    },
];

// cite: libcore Byte.java#Byte, valueOf, byteValue, shortValue, intValue, longValue, floatValue, doubleValue, toString, parseByte, equals, hashCode, compareTo
const BYTE_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "valueOf",
        proto: "(B)Ljava/lang/Byte;",
        handler: byte_value_of,
    },
    MethodSpec {
        name: "<init>",
        proto: "(B)V",
        handler: byte_init,
    },
    MethodSpec {
        name: "byteValue",
        proto: "()B",
        handler: byte_byte_value,
    },
    MethodSpec {
        name: "shortValue",
        proto: "()S",
        handler: byte_byte_value,
    },
    MethodSpec {
        name: "intValue",
        proto: "()I",
        handler: byte_byte_value,
    },
    MethodSpec {
        name: "longValue",
        proto: "()J",
        handler: byte_long_value,
    },
    MethodSpec {
        name: "floatValue",
        proto: "()F",
        handler: byte_float_value,
    },
    MethodSpec {
        name: "doubleValue",
        proto: "()D",
        handler: byte_double_value,
    },
    MethodSpec {
        name: "toString",
        proto: "()Ljava/lang/String;",
        handler: byte_to_string_instance,
    },
    MethodSpec {
        name: "toString",
        proto: "(B)Ljava/lang/String;",
        handler: byte_to_string_static,
    },
    MethodSpec {
        name: "parseByte",
        proto: "(Ljava/lang/String;)B",
        handler: byte_parse_byte,
    },
    MethodSpec {
        name: "hashCode",
        proto: "()I",
        handler: byte_byte_value,
    },
    MethodSpec {
        name: "equals",
        proto: "(Ljava/lang/Object;)Z",
        handler: byte_equals,
    },
    MethodSpec {
        name: "compareTo",
        proto: "(Ljava/lang/Byte;)I",
        handler: byte_compare_to,
    },
];

const CHARACTER_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "digit",
        proto: "(II)I",
        handler: character_digit,
    },
    MethodSpec {
        name: "valueOf",
        proto: "(C)Ljava/lang/Character;",
        handler: character_value_of,
    },
    MethodSpec {
        name: "charValue",
        proto: "()C",
        handler: character_char_value,
    },
    MethodSpec {
        name: "codePointAt",
        proto: "(Ljava/lang/CharSequence;I)I",
        handler: character_code_point_at,
    },
    MethodSpec {
        name: "charCount",
        proto: "(I)I",
        handler: character_char_count,
    },
    MethodSpec {
        name: "isDigit",
        proto: "(C)Z",
        handler: character_is_digit,
    },
    MethodSpec {
        name: "isWhitespace",
        proto: "(C)Z",
        handler: character_is_whitespace,
    },
    MethodSpec {
        name: "isSpaceChar",
        proto: "(C)Z",
        handler: character_is_space_char,
    },
    // cite: libcore Character.java#toLowerCase, toUpperCase
    MethodSpec {
        name: "toLowerCase",
        proto: "(C)C",
        handler: character_to_lower_case,
    },
    MethodSpec {
        name: "toUpperCase",
        proto: "(C)C",
        handler: character_to_upper_case,
    },
    // cite: libcore Character.java#isLetterOrDigit
    MethodSpec {
        name: "isLetterOrDigit",
        proto: "(I)Z",
        handler: character_is_letter_or_digit,
    },
    MethodSpec {
        name: "isLetterOrDigit",
        proto: "(C)Z",
        handler: character_is_letter_or_digit,
    },
];

const INTEGER_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "valueOf",
        proto: "(I)Ljava/lang/Integer;",
        handler: integer_value_of,
    },
    MethodSpec {
        name: "valueOf",
        proto: "(Ljava/lang/String;)Ljava/lang/Integer;",
        handler: integer_value_of_string,
    },
    MethodSpec {
        name: "<init>",
        proto: "(I)V",
        handler: integer_init,
    },
    MethodSpec {
        name: "parseInt",
        proto: "(Ljava/lang/String;)I",
        handler: integer_parse_int_dec,
    },
    MethodSpec {
        name: "parseInt",
        proto: "(Ljava/lang/String;I)I",
        handler: integer_parse_int_radix,
    },
    MethodSpec {
        name: "toString",
        proto: "(II)Ljava/lang/String;",
        handler: integer_to_string_radix,
    },
    MethodSpec {
        name: "rotateLeft",
        proto: "(II)I",
        handler: integer_rotate_left,
    },
    MethodSpec {
        name: "rotateRight",
        proto: "(II)I",
        handler: integer_rotate_right,
    },
    MethodSpec {
        name: "toHexString",
        proto: "(I)Ljava/lang/String;",
        handler: integer_to_hex_string,
    },
    // cite: libcore Integer.java#toBinaryString
    MethodSpec {
        name: "toBinaryString",
        proto: "(I)Ljava/lang/String;",
        handler: integer_to_binary_string,
    },
    MethodSpec {
        name: "intValue",
        proto: "()I",
        handler: integer_int_value,
    },
    // cite: libcore Integer.java#shortValue
    MethodSpec {
        name: "shortValue",
        proto: "()S",
        handler: integer_short_value,
    },
    MethodSpec {
        name: "numberOfLeadingZeros",
        proto: "(I)I",
        handler: integer_number_of_leading_zeros,
    },
    MethodSpec {
        name: "bitCount",
        proto: "(I)I",
        handler: integer_bit_count,
    },
    MethodSpec {
        name: "lowestOneBit",
        proto: "(I)I",
        handler: integer_lowest_one_bit,
    },
    MethodSpec {
        name: "highestOneBit",
        proto: "(I)I",
        handler: integer_highest_one_bit,
    },
    MethodSpec {
        name: "hashCode",
        proto: "(I)I",
        handler: integer_hash_code,
    },
    MethodSpec {
        name: "signum",
        proto: "(I)I",
        handler: integer_signum,
    },
    MethodSpec {
        name: "max",
        proto: "(II)I",
        handler: integer_max,
    },
    MethodSpec {
        name: "min",
        proto: "(II)I",
        handler: integer_min,
    },
    // cite: libcore Integer.java#toString
    MethodSpec {
        name: "toString",
        proto: "(I)Ljava/lang/String;",
        handler: integer_to_string_dec,
    },
];

const LONG_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "valueOf",
        proto: "(J)Ljava/lang/Long;",
        handler: long_value_of,
    },
    MethodSpec {
        name: "<init>",
        proto: "(J)V",
        handler: long_init,
    },
    MethodSpec {
        name: "toString",
        proto: "(J)Ljava/lang/String;",
        handler: long_to_string_dec,
    },
    MethodSpec {
        name: "toString",
        proto: "(JI)Ljava/lang/String;",
        handler: long_to_string_radix,
    },
    MethodSpec {
        name: "getLong",
        proto: "(Ljava/lang/String;J)Ljava/lang/Long;",
        handler: long_get_long,
    },
    MethodSpec {
        name: "longValue",
        proto: "()J",
        handler: long_long_value,
    },
    MethodSpec {
        name: "numberOfLeadingZeros",
        proto: "(J)I",
        handler: long_number_of_leading_zeros,
    },
    MethodSpec {
        name: "numberOfTrailingZeros",
        proto: "(J)I",
        handler: long_number_of_trailing_zeros,
    },
    // cite: libcore Long.java#bitCount
    MethodSpec {
        name: "bitCount",
        proto: "(J)I",
        handler: long_bit_count,
    },
    MethodSpec {
        name: "hashCode",
        proto: "(J)I",
        handler: long_hash_code,
    },
    MethodSpec {
        name: "signum",
        proto: "(J)I",
        handler: long_signum,
    },
    MethodSpec {
        name: "compareUnsigned",
        proto: "(JJ)I",
        handler: long_compare_unsigned,
    },
    MethodSpec {
        name: "rotateLeft",
        proto: "(JI)J",
        handler: long_rotate_left,
    },
    MethodSpec {
        name: "rotateRight",
        proto: "(JI)J",
        handler: long_rotate_right,
    },
    MethodSpec {
        name: "compare",
        proto: "(JJ)I",
        handler: long_compare,
    },
    // cite: libcore Long.java#parseLong, valueOf
    MethodSpec {
        name: "parseLong",
        proto: "(Ljava/lang/String;)J",
        handler: long_parse_long,
    },
    MethodSpec {
        name: "parseLong",
        proto: "(Ljava/lang/String;I)J",
        handler: long_parse_long_radix,
    },
    MethodSpec {
        name: "valueOf",
        proto: "(Ljava/lang/String;)Ljava/lang/Long;",
        handler: long_value_of_string,
    },
];

const FLOAT_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "valueOf",
        proto: "(F)Ljava/lang/Float;",
        handler: float_value_of,
    },
    MethodSpec {
        name: "<init>",
        proto: "(F)V",
        handler: float_init,
    },
    MethodSpec {
        name: "floatValue",
        proto: "()F",
        handler: float_float_value,
    },
    MethodSpec {
        name: "intBitsToFloat",
        proto: "(I)F",
        handler: float_int_bits_to_float,
    },
    MethodSpec {
        name: "floatToRawIntBits",
        proto: "(F)I",
        handler: float_to_raw_int_bits,
    },
    MethodSpec {
        name: "floatToIntBits",
        proto: "(F)I",
        handler: float_to_int_bits,
    },
    MethodSpec {
        name: "hashCode",
        proto: "(F)I",
        handler: float_to_int_bits,
    },
    MethodSpec {
        name: "compare",
        proto: "(FF)I",
        handler: float_compare,
    },
    MethodSpec {
        name: "isNaN",
        proto: "(F)Z",
        handler: float_is_nan,
    },
    MethodSpec {
        name: "isInfinite",
        proto: "(F)Z",
        handler: float_is_infinite,
    },
    // cite: libcore Float.java#parseFloat
    MethodSpec {
        name: "parseFloat",
        proto: "(Ljava/lang/String;)F",
        handler: float_parse_float,
    },
];

const DOUBLE_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "valueOf",
        proto: "(D)Ljava/lang/Double;",
        handler: double_value_of,
    },
    MethodSpec {
        name: "<init>",
        proto: "(D)V",
        handler: double_init,
    },
    MethodSpec {
        name: "doubleValue",
        proto: "()D",
        handler: double_double_value,
    },
    MethodSpec {
        name: "isNaN",
        proto: "(D)Z",
        handler: double_is_nan,
    },
    MethodSpec {
        name: "doubleToRawLongBits",
        proto: "(D)J",
        handler: double_to_raw_long_bits,
    },
    MethodSpec {
        name: "parseDouble",
        proto: "(Ljava/lang/String;)D",
        handler: double_parse_double,
    },
    MethodSpec {
        name: "toString",
        proto: "(D)Ljava/lang/String;",
        handler: double_to_string,
    },
];

// cite: libcore Number.java#Number
// cite: libcore Boolean.java#Boolean, TYPE, TRUE, FALSE
// cite: libcore Byte.java#Byte, TYPE
// cite: libcore Short.java#Short, TYPE
// cite: libcore Character.java#Character, TYPE
// cite: libcore Integer.java#Integer, TYPE
// cite: libcore Long.java#Long, TYPE
// cite: libcore Float.java#Float, TYPE
// cite: libcore Double.java#Double, TYPE
// cite: libcore Void.java#Void, TYPE
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Number;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: NUMBER_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Boolean;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::MissingZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "TYPE",
                type_descriptor: "Ljava/lang/Class;",
                value: StaticFieldValue::Dynamic(primitive_class_z),
            },
            StaticFieldSpec {
                name: "TRUE",
                type_descriptor: "Ljava/lang/Boolean;",
                value: StaticFieldValue::Dynamic(boolean_true),
            },
            StaticFieldSpec {
                name: "FALSE",
                type_descriptor: "Ljava/lang/Boolean;",
                value: StaticFieldValue::Dynamic(boolean_false),
            },
        ],
        instance_fields: &[],
        methods: BOOLEAN_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Byte;",
        superclass: Some("Ljava/lang/Number;"),
        interfaces: &["Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::MissingZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "TYPE",
            type_descriptor: "Ljava/lang/Class;",
            value: StaticFieldValue::Dynamic(primitive_class_b),
        }],
        instance_fields: &[],
        methods: BYTE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Short;",
        superclass: Some("Ljava/lang/Number;"),
        interfaces: &["Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::MissingZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "TYPE",
            type_descriptor: "Ljava/lang/Class;",
            value: StaticFieldValue::Dynamic(primitive_class_s),
        }],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Character;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::MissingZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "TYPE",
            type_descriptor: "Ljava/lang/Class;",
            value: StaticFieldValue::Dynamic(primitive_class_c),
        }],
        instance_fields: &[],
        methods: CHARACTER_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Integer;",
        superclass: Some("Ljava/lang/Number;"),
        interfaces: &["Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::MissingZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "TYPE",
            type_descriptor: "Ljava/lang/Class;",
            value: StaticFieldValue::Dynamic(primitive_class_i),
        }],
        instance_fields: &[],
        methods: INTEGER_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Long;",
        superclass: Some("Ljava/lang/Number;"),
        interfaces: &["Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::MissingZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "TYPE",
            type_descriptor: "Ljava/lang/Class;",
            value: StaticFieldValue::Dynamic(primitive_class_j),
        }],
        instance_fields: &[],
        methods: LONG_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Float;",
        superclass: Some("Ljava/lang/Number;"),
        interfaces: &["Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::MissingZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "TYPE",
            type_descriptor: "Ljava/lang/Class;",
            value: StaticFieldValue::Dynamic(primitive_class_f),
        }],
        instance_fields: &[],
        methods: FLOAT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Double;",
        superclass: Some("Ljava/lang/Number;"),
        interfaces: &["Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: Some(FrameworkNewInstanceKind::MissingZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "TYPE",
            type_descriptor: "Ljava/lang/Class;",
            value: StaticFieldValue::Dynamic(primitive_class_d),
        }],
        instance_fields: &[],
        methods: DOUBLE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Void;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "TYPE",
            type_descriptor: "Ljava/lang/Class;",
            value: StaticFieldValue::Dynamic(primitive_class_v),
        }],
        instance_fields: &[],
        methods: &[],
    },
];

fn primitive_class_z(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Class;:Z",
    )))
}
fn primitive_class_b(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Class;:B",
    )))
}
fn primitive_class_c(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Class;:C",
    )))
}
fn primitive_class_s(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Class;:S",
    )))
}
fn primitive_class_i(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Class;:I",
    )))
}
fn primitive_class_j(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Class;:J",
    )))
}
fn primitive_class_f(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Class;:F",
    )))
}
fn primitive_class_d(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Class;:D",
    )))
}
fn primitive_class_v(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Class;:V",
    )))
}

fn boolean_true(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Boolean;:true",
    )))
}

fn boolean_false(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/lang/Boolean;:false",
    )))
}

fn boolean_value_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::boolean_value_of(invocation).map(DexExecutionResult::Value))
}

fn boolean_boolean_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::boolean_boolean_value(invocation).map(DexExecutionResult::Int))
}

// cite: libcore Boolean.java#parseBoolean
fn boolean_parse_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let parsed = call
        .arg(0)
        .and_then(|value| call.vm().string_text(value))
        .is_some_and(|text| text.eq_ignore_ascii_case("true"));
    Ok(Some(DexExecutionResult::Int(i32::from(parsed))))
}

fn boolean_hash_code_static(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Boolean.java#hashCode
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::Int(value)) = invocation.arguments.first() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(if *value != 0 {
        1231
    } else {
        1237
    })))
}

fn boolean_hash_code(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Boolean.java#hashCode
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(value) = java_primitives::boolean_boolean_value(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(if value != 0 {
        1231
    } else {
        1237
    })))
}

fn character_digit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::character_digit(invocation).map(DexExecutionResult::Int))
}

fn character_value_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::character_value_of(invocation).map(DexExecutionResult::Value))
}

fn character_char_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::character_char_value(invocation).map(DexExecutionResult::Int))
}

fn character_code_point_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .character_code_point_at_char_sequence(invocation)
        .map(DexExecutionResult::Int))
}

fn character_char_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::character_char_count(invocation).map(DexExecutionResult::Int))
}

fn character_is_digit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::character_is_digit(invocation).map(DexExecutionResult::Int))
}

fn character_is_whitespace(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::character_is_whitespace(invocation).map(DexExecutionResult::Int))
}

fn character_is_space_char(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::character_is_space_char(invocation).map(DexExecutionResult::Int))
}

fn integer_value_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::integer_value_of(invocation).map(DexExecutionResult::Value))
}

fn integer_value_of_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Integer.java#valueOf
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(value) = java_primitives::integer_parse_int(invocation, 10) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/lang/Integer;:{value}")),
    ))))
}

fn integer_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().initialize_integer_box(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore Integer.java#parseInt
fn integer_parse_int_dec(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    match java_primitives::integer_parse_int(invocation, 10) {
        Some(value) => Ok(Some(DexExecutionResult::Int(value))),
        None => {
            let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
            Ok(Some(DexExecutionResult::Throw(ex)))
        }
    }
}

// cite: libcore Integer.java#parseInt
fn integer_parse_int_radix(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::Int(radix)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    match java_primitives::integer_parse_int(invocation, *radix) {
        Some(value) => Ok(Some(DexExecutionResult::Int(value))),
        None => {
            let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
            Ok(Some(DexExecutionResult::Throw(ex)))
        }
    }
}

fn integer_to_string_dec(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Integer.java#toString
    let Some(DexValue::Int(value)) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from(value.to_string()),
    ))))
}

fn integer_to_string_radix(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Integer.java#toString
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::Int(value)) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some(DexValue::Int(radix)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let radix = if !(2..=36).contains(radix) {
        10
    } else {
        *radix
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from(java_core::int_to_string_radix(
            i64::from(*value),
            radix as u32,
        )),
    ))))
}

fn integer_rotate_left(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Integer.java#rotateLeft
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::Int(value)) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some(DexValue::Int(distance)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(
        value.rotate_left(*distance as u32),
    )))
}

fn integer_rotate_right(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Integer.java#rotateRight
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::Int(value)) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some(DexValue::Int(distance)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(
        value.rotate_right(*distance as u32),
    )))
}

fn integer_to_hex_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::integer_to_hex_string(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

// cite: libcore Integer.java#toBinaryString
fn integer_to_binary_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Int(value)) = call.arg(0) else {
        return Ok(None);
    };
    let text = format!("{:b}", *value as u32);
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from(text),
    ))))
}

fn integer_int_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .integer_int_value(invocation)
        .map(DexExecutionResult::Int))
}

// cite: libcore Integer.java#shortValue
fn integer_short_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .integer_int_value(invocation)
        .map(|value| DexExecutionResult::Int(i32::from(value as i16))))
}

fn integer_number_of_leading_zeros(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::integer_number_of_leading_zeros(invocation).map(DexExecutionResult::Int))
}

fn integer_bit_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::integer_bit_count(invocation).map(DexExecutionResult::Int))
}

fn integer_lowest_one_bit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::integer_lowest_one_bit(invocation).map(DexExecutionResult::Int))
}

fn integer_highest_one_bit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::integer_highest_one_bit(invocation).map(DexExecutionResult::Int))
}

fn integer_hash_code(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::integer_hash_code(invocation).map(DexExecutionResult::Int))
}

fn integer_signum(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::integer_signum(invocation).map(DexExecutionResult::Int))
}

fn integer_max(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Integer.java#max
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::math_max_int(invocation).map(DexExecutionResult::Int))
}

fn integer_min(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Integer.java#min
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::math_min_int(invocation).map(DexExecutionResult::Int))
}

fn long_value_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_value_of(invocation).map(DexExecutionResult::Value))
}

fn long_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().initialize_long_box(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn long_to_string_dec(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_to_string(invocation, None)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn long_to_string_radix(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_to_string(invocation, Some(2))
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn long_get_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_get_long(invocation).map(DexExecutionResult::Value))
}

fn long_long_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .long_long_value(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn long_number_of_leading_zeros(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_number_of_leading_zeros(invocation).map(DexExecutionResult::Int))
}

fn long_number_of_trailing_zeros(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_number_of_trailing_zeros(invocation).map(DexExecutionResult::Int))
}

// cite: libcore Long.java#bitCount
fn long_bit_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Long(value)) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(
        (*value as u64).count_ones() as i32
    )))
}

fn long_hash_code(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_hash_code(invocation).map(DexExecutionResult::Int))
}

fn long_signum(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_signum(invocation).map(DexExecutionResult::Int))
}

fn long_compare_unsigned(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_compare_unsigned(invocation).map(DexExecutionResult::Int))
}

fn long_rotate_left(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_rotate_left(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn long_rotate_right(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::long_rotate_right(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn long_compare(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Long.java#compare
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some((first, second)) = java_primitives::math_two_longs(invocation) else {
        return Ok(None);
    };
    let value = match first.cmp(&second) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

// cite: libcore Long.java#parseLong
fn long_parse_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(arg) = call.arg(0) else {
        return Ok(None);
    };
    let Some(text) = call.vm().string_text(arg) else {
        let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    match text.trim().parse::<i64>() {
        Ok(v) => Ok(Some(DexExecutionResult::Value(DexValue::Long(v)))),
        Err(_) => {
            let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
            Ok(Some(DexExecutionResult::Throw(ex)))
        }
    }
}

// cite: libcore Long.java#parseLong
fn long_parse_long_radix(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arg, DexValue::Int(radix)]) = call.args() else {
        return Ok(None);
    };
    let radix = *radix;
    if !(2..=36).contains(&radix) {
        let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let Some(text) = call.vm().string_text(arg) else {
        let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    match i64::from_str_radix(text.trim(), radix as u32) {
        Ok(v) => Ok(Some(DexExecutionResult::Value(DexValue::Long(v)))),
        Err(_) => {
            let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
            Ok(Some(DexExecutionResult::Throw(ex)))
        }
    }
}

// cite: libcore Long.java#valueOf
fn long_value_of_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(arg) = call.arg(0) else {
        return Ok(None);
    };
    let Some(text) = call.vm().string_text(arg) else {
        let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let Ok(v) = text.trim().parse::<i64>() else {
        let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let boxed = call.alloc_object("Ljava/lang/Long;");
    call.write_field(
        &boxed,
        &crate::dex::DexFieldId {
            class_descriptor: "Ljava/lang/Long;".to_owned(),
            name: "value".to_owned(),
            type_descriptor: "J".to_owned(),
        },
        DexValue::Long(v),
    );
    Ok(Some(DexExecutionResult::Value(boxed)))
}

fn float_value_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::float_value_of(invocation).map(DexExecutionResult::Value))
}

fn float_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().initialize_float_box(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn float_float_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .float_float_value(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn float_int_bits_to_float(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::float_int_bits_to_float(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn float_to_raw_int_bits(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::float_to_raw_int_bits(invocation).map(DexExecutionResult::Int))
}

fn float_to_int_bits(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::float_to_int_bits(invocation).map(DexExecutionResult::Int))
}

fn float_compare(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::float_compare(invocation).map(DexExecutionResult::Int))
}

fn float_is_nan(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::float_is_nan(invocation).map(DexExecutionResult::Int))
}

fn float_is_infinite(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::float_is_infinite(invocation).map(DexExecutionResult::Int))
}

// cite: libcore Float.java#parseFloat
fn float_parse_float(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([arg]) = call.args() else {
        return Ok(None);
    };
    let Some(text) = call.vm().string_text(arg) else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    };
    match text.trim().parse::<f32>() {
        Ok(value) => Ok(Some(DexExecutionResult::Value(DexValue::Float(value)))),
        Err(_) => Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NumberFormatException;"),
        ))),
    }
}

fn double_value_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::double_value_of(invocation).map(DexExecutionResult::Value))
}

fn double_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().initialize_double_box(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn double_double_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .double_double_value(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn double_is_nan(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::double_is_nan(invocation).map(DexExecutionResult::Int))
}

fn double_to_raw_long_bits(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::double_to_raw_long_bits(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn double_parse_double(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::double_parse_double(invocation)
        .map(|bits| DexExecutionResult::Value(DexValue::Long(bits))))
}

fn double_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::string_value_of_double(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn byte_value_field() -> crate::dex::DexFieldId {
    crate::dex::DexFieldId {
        class_descriptor: "Ljava/lang/Byte;".to_owned(),
        type_descriptor: "B".to_owned(),
        name: "value".to_owned(),
    }
}

fn read_byte_value(call: &FrameworkCall<'_>, value: &DexValue) -> Option<i8> {
    match value {
        DexValue::Reference(r) => r.strip_prefix("Ljava/lang/Byte;:")?.parse::<i8>().ok(),
        other if call.value_is_object_like(other) => {
            match call.read_field(other, &byte_value_field())? {
                DexValue::Int(v) => Some(v as i8),
                _ => None,
            }
        }
        _ => None,
    }
}

// cite: libcore Byte.java#valueOf
fn byte_value_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Int(value)) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/lang/Byte;:{}", *value as i8)),
    ))))
}

// cite: libcore Byte.java#Byte
fn byte_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(value)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let b = i32::from(*value as i8);
    let receiver = receiver.clone();
    call.write_field(&receiver, &byte_value_field(), DexValue::Int(b));
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore Byte.java#byteValue, shortValue, intValue, hashCode
fn byte_byte_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(read_byte_value(call, receiver).map(|b| DexExecutionResult::Int(i32::from(b))))
}

// cite: libcore Byte.java#longValue
fn byte_long_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(read_byte_value(call, receiver)
        .map(|b| DexExecutionResult::Value(DexValue::Long(i64::from(b)))))
}

// cite: libcore Byte.java#floatValue
fn byte_float_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(read_byte_value(call, receiver)
        .map(|b| DexExecutionResult::Value(DexValue::Float(f32::from(b)))))
}

// cite: libcore Byte.java#doubleValue
fn byte_double_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(read_byte_value(call, receiver)
        .map(|b| DexExecutionResult::Value(DexValue::Long(f64::from(b).to_bits() as i64))))
}

// cite: libcore Byte.java#toString
fn byte_to_string_instance(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let Some(b) = read_byte_value(call, receiver) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from(b.to_string()),
    ))))
}

// cite: libcore Byte.java#toString
fn byte_to_string_static(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Int(value)) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from((*value as i8).to_string()),
    ))))
}

// cite: libcore Byte.java#parseByte
fn byte_parse_byte(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(arg) = call.arg(0) else {
        return Ok(None);
    };
    let Some(text) = call.vm().string_text(arg) else {
        return Ok(None);
    };
    match text.trim().parse::<i8>() {
        Ok(b) => Ok(Some(DexExecutionResult::Int(i32::from(b)))),
        Err(_) => {
            let ex = call.alloc_object("Ljava/lang/NumberFormatException;");
            Ok(Some(DexExecutionResult::Throw(ex)))
        }
    }
}

// cite: libcore Byte.java#equals
fn byte_equals(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, other]) = call.args() else {
        return Ok(None);
    };
    let Some(a) = read_byte_value(call, receiver) else {
        return Ok(None);
    };
    let eq = read_byte_value(call, other).is_some_and(|b| a == b);
    Ok(Some(DexExecutionResult::Int(i32::from(eq))))
}

// cite: libcore Byte.java#compareTo
fn byte_compare_to(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, other]) = call.args() else {
        return Ok(None);
    };
    let Some(a) = read_byte_value(call, receiver) else {
        return Ok(None);
    };
    let Some(b) = read_byte_value(call, other) else {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    Ok(Some(DexExecutionResult::Int(i32::from(a) - i32::from(b))))
}

// cite: libcore Character.java#isLetterOrDigit
fn character_is_letter_or_digit(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(cp)]) = call.args() else {
        return Ok(None);
    };
    let is_alnum = char::from_u32(*cp as u32)
        .map(|ch| ch.is_alphanumeric())
        .unwrap_or(false);
    Ok(Some(DexExecutionResult::Int(i32::from(is_alnum))))
}

fn character_to_lower_case(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(cp)]) = call.args() else {
        return Ok(None);
    };
    let lower = char::from_u32(*cp as u32)
        .and_then(|ch| ch.to_lowercase().next())
        .map(|ch| ch as i32)
        .unwrap_or(*cp);
    Ok(Some(DexExecutionResult::Int(lower)))
}

fn character_to_upper_case(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::Int(cp)]) = call.args() else {
        return Ok(None);
    };
    let upper = char::from_u32(*cp as u32)
        .and_then(|ch| ch.to_uppercase().next())
        .map(|ch| ch as i32)
        .unwrap_or(*cp);
    Ok(Some(DexExecutionResult::Int(upper)))
}
