use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::java::lang::{
    core_impl as java_core, primitives_impl as java_primitives, reflect_impl as reflection,
};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore Object.java#Object
// cite: libcore Cloneable.java#Cloneable
// cite: libcore AutoCloseable.java#AutoCloseable
// cite: libcore Appendable.java#Appendable
// cite: libcore Comparable.java#Comparable
// cite: libcore Runnable.java#Runnable
// cite: libcore CharSequence.java#CharSequence
// cite: libcore Enum.java#Enum
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Object;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: void_noop,
            },
            MethodSpec {
                name: "getClass",
                proto: "()Ljava/lang/Class;",
                handler: object_get_class,
            },
            MethodSpec {
                name: "hashCode",
                proto: "()I",
                handler: object_hash_code,
            },
            MethodSpec {
                name: "clone",
                proto: "()Ljava/lang/Object;",
                handler: object_clone,
            },
            MethodSpec {
                name: "notifyAll",
                proto: "()V",
                handler: object_notify_all,
            },
            MethodSpec {
                name: "equals",
                proto: "(Ljava/lang/Object;)Z",
                handler: object_equals,
            },
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: object_to_string,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Cloneable;",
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
        descriptor: "Ljava/lang/AutoCloseable;",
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
        descriptor: "Ljava/lang/Appendable;",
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
        descriptor: "Ljava/lang/Comparable;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "compareTo",
            proto: "(Ljava/lang/Object;)I",
            handler: comparable_compare_to,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Runnable;",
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
        descriptor: "Ljava/lang/CharSequence;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: object_to_string,
            },
            MethodSpec {
                name: "subSequence",
                proto: "(II)Ljava/lang/CharSequence;",
                handler: char_sequence_sub_sequence,
            },
            MethodSpec {
                name: "length",
                proto: "()I",
                handler: char_sequence_length,
            },
            MethodSpec {
                name: "charAt",
                proto: "(I)C",
                handler: char_sequence_char_at,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/Enum;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Comparable;", "Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/String;I)V",
                handler: enum_init,
            },
            MethodSpec {
                name: "valueOf",
                proto: "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;",
                handler: enum_value_of,
            },
            MethodSpec {
                name: "compareTo",
                proto: "(Ljava/lang/Enum;)I",
                handler: enum_compare_to,
            },
            MethodSpec {
                name: "compareTo",
                proto: "(Ljava/lang/Object;)I",
                handler: enum_compare_to,
            },
            MethodSpec {
                name: "ordinal",
                proto: "()I",
                handler: enum_ordinal,
            },
            MethodSpec {
                name: "name",
                proto: "()Ljava/lang/String;",
                handler: enum_name,
            },
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: enum_name,
            },
        ],
    },
];

fn void_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn object_get_class(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(reflection::object_get_class(invocation).map(DexExecutionResult::Value))
}

fn object_hash_code(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(reflection::object_hash_code(invocation).map(DexExecutionResult::Int))
}

fn object_clone(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .clone_array_object(invocation)
        .map(DexExecutionResult::Value))
}

fn object_notify_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if java_core::object_notify_all(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn object_equals(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_primitives::object_equals(invocation).map(DexExecutionResult::Int))
}

fn object_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .object_to_string(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn comparable_compare_to(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .comparable_compare_to(invocation)
        .map(DexExecutionResult::Int))
}

fn char_sequence_sub_sequence(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .char_sequence_sub_sequence(invocation)
        .map(DexExecutionResult::Value))
}

fn char_sequence_length(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore CharSequence.java#length
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(receiver) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some(text) = call.vm().char_sequence_text(receiver) else {
        return Ok(None);
    };
    Ok(i32::try_from(text.encode_utf16().count())
        .ok()
        .map(DexExecutionResult::Int))
}

fn char_sequence_char_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore CharSequence.java#charAt
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(receiver) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some(text) = call.vm().char_sequence_text(receiver) else {
        return Ok(None);
    };
    let Some(DexValue::Int(index)) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let Ok(index) = usize::try_from(*index) else {
        return Ok(None);
    };
    Ok(text
        .encode_utf16()
        .nth(index)
        .map(|unit| DexExecutionResult::Int(i32::from(unit))))
}

fn enum_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().initialize_enum(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn enum_value_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().enum_value_of(invocation))
}

fn enum_compare_to(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .enum_compare_to(&invocation.arguments)
        .map(DexExecutionResult::Int))
}

fn enum_ordinal(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .enum_ordinal(invocation)
        .map(DexExecutionResult::Int))
}

fn enum_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .enum_name(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}
