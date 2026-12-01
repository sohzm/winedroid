use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::dex_run::reflection;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE,
    ACC_PUBLIC,
};

const JAVA_ACC_PUBLIC: u32 = 0x0001;
const JAVA_ACC_PRIVATE: u32 = 0x0002;
const JAVA_ACC_PROTECTED: u32 = 0x0004;
const JAVA_ACC_STATIC: u32 = 0x0008;
const JAVA_ACC_FINAL: u32 = 0x0010;
const JAVA_ACC_TRANSIENT: u32 = 0x0080;
const JAVA_ACC_ABSTRACT: u32 = 0x0400;

// cite: libcore AnnotatedElement.java#AnnotatedElement
// cite: libcore GenericDeclaration.java#GenericDeclaration
// cite: libcore Type.java#Type
// cite: libcore AccessibleObject.java#AccessibleObject
// cite: libcore Executable.java#Executable
// cite: libcore Method.java#Method
// cite: libcore Constructor.java#Constructor
// cite: libcore Modifier.java#Modifier
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/lang/reflect/AnnotatedElement;",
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
        descriptor: "Ljava/lang/reflect/GenericDeclaration;",
        superclass: None,
        interfaces: &["Ljava/lang/reflect/AnnotatedElement;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/reflect/Type;",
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
        descriptor: "Ljava/lang/reflect/Member;",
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
        descriptor: "Ljava/lang/reflect/AccessibleObject;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/reflect/AnnotatedElement;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore AccessibleObject.java#isAccessible, setAccessible, getAnnotations
            MethodSpec {
                name: "isAccessible",
                proto: "()Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "setAccessible",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getAnnotations",
                proto: "()[Ljava/lang/annotation/Annotation;",
                handler: get_annotations,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/reflect/Executable;",
        superclass: Some("Ljava/lang/reflect/AccessibleObject;"),
        interfaces: &[
            "Ljava/lang/reflect/Member;",
            "Ljava/lang/reflect/GenericDeclaration;",
        ],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/reflect/Constructor;",
        superclass: Some("Ljava/lang/reflect/Executable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Constructor.java#getParameterTypes, newInstance
            MethodSpec {
                name: "getParameterTypes",
                proto: "()[Ljava/lang/Class;",
                handler: constructor_get_parameter_types,
            },
            MethodSpec {
                name: "newInstance",
                proto: "([Ljava/lang/Object;)Ljava/lang/Object;",
                handler: constructor_new_instance,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/reflect/Method;",
        superclass: Some("Ljava/lang/reflect/Executable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Method.java#invoke, getReturnType
            MethodSpec {
                name: "invoke",
                proto: "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
                handler: method_invoke,
            },
            MethodSpec {
                name: "getReturnType",
                proto: "()Ljava/lang/Class;",
                handler: method_get_return_type,
            },
            MethodSpec {
                name: "getDeclaringClass",
                proto: "()Ljava/lang/Class;",
                handler: method_get_declaring_class,
            },
            // cite: libcore Method.java#getName
            MethodSpec {
                name: "getName",
                proto: "()Ljava/lang/String;",
                handler: method_get_name,
            },
            // cite: libcore Executable.java#getParameterTypes, getParameterCount
            MethodSpec {
                name: "getParameterTypes",
                proto: "()[Ljava/lang/Class;",
                handler: method_get_parameter_types,
            },
            MethodSpec {
                name: "getParameterCount",
                proto: "()I",
                handler: method_get_parameter_count,
            },
            // cite: libcore Method.java#getModifiers, isSynthetic, isBridge, isVarArgs
            MethodSpec {
                name: "getModifiers",
                proto: "()I",
                handler: method_get_modifiers,
            },
            MethodSpec {
                name: "isSynthetic",
                proto: "()Z",
                handler: method_is_synthetic,
            },
            MethodSpec {
                name: "isBridge",
                proto: "()Z",
                handler: method_is_bridge,
            },
            MethodSpec {
                name: "isVarArgs",
                proto: "()Z",
                handler: return_zero,
            },
            // cite: libcore AnnotatedElement.java#getAnnotation, isAnnotationPresent
            MethodSpec {
                name: "getAnnotation",
                proto: "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
                handler: return_null,
            },
            MethodSpec {
                name: "isAnnotationPresent",
                proto: "(Ljava/lang/Class;)Z",
                handler: return_zero,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/reflect/Field;",
        superclass: Some("Ljava/lang/reflect/AccessibleObject;"),
        interfaces: &["Ljava/lang/reflect/Member;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getInt",
                proto: "(Ljava/lang/Object;)I",
                handler: field_get_int,
            },
            MethodSpec {
                name: "get",
                proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
                handler: field_get,
            },
            MethodSpec {
                name: "getName",
                proto: "()Ljava/lang/String;",
                handler: field_get_name,
            },
            MethodSpec {
                name: "getType",
                proto: "()Ljava/lang/Class;",
                handler: field_get_type,
            },
            MethodSpec {
                name: "getGenericType",
                proto: "()Ljava/lang/reflect/Type;",
                handler: field_get_type,
            },
            MethodSpec {
                name: "getModifiers",
                proto: "()I",
                handler: field_get_modifiers,
            },
            MethodSpec {
                name: "isSynthetic",
                proto: "()Z",
                handler: field_is_synthetic,
            },
            MethodSpec {
                name: "getAnnotation",
                proto: "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
                handler: return_null,
            },
            MethodSpec {
                name: "setAccessible",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "isAccessible",
                proto: "()Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "equals",
                proto: "(Ljava/lang/Object;)Z",
                handler: field_equals,
            },
            MethodSpec {
                name: "hashCode",
                proto: "()I",
                handler: field_hash_code,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/reflect/Array;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "newInstance",
            proto: "(Ljava/lang/Class;I)Ljava/lang/Object;",
            handler: array_new_instance,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/lang/reflect/Modifier;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Modifier.java#isAbstract, isStatic, isTransient, isFinal, isPrivate, isProtected, isPublic
            MethodSpec {
                name: "isAbstract",
                proto: "(I)Z",
                handler: modifier_is_abstract,
            },
            MethodSpec {
                name: "isStatic",
                proto: "(I)Z",
                handler: modifier_is_static,
            },
            MethodSpec {
                name: "isTransient",
                proto: "(I)Z",
                handler: modifier_is_transient,
            },
            MethodSpec {
                name: "isFinal",
                proto: "(I)Z",
                handler: modifier_is_final,
            },
            MethodSpec {
                name: "isPrivate",
                proto: "(I)Z",
                handler: modifier_is_private,
            },
            MethodSpec {
                name: "isProtected",
                proto: "(I)Z",
                handler: modifier_is_protected,
            },
            MethodSpec {
                name: "isPublic",
                proto: "(I)Z",
                handler: modifier_is_public,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn get_annotations(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(call.alloc_filled_array(
        "[Ljava/lang/annotation/Annotation;",
        Vec::new(),
    ))))
}

fn constructor_get_parameter_types(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .constructor_get_parameter_types(invocation)
        .map(DexExecutionResult::Value))
}

fn constructor_new_instance(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let value = call
        .program()
        .reflect_constructor_new_instance(invocation, call.depth())?;
    Ok(Some(DexExecutionResult::Value(value)))
}

fn method_invoke(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_method_invoke(invocation)
        .map(DexExecutionResult::Value))
}

fn method_get_declaring_class(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_method_get_declaring_class(invocation)
        .map(DexExecutionResult::Value))
}

fn method_get_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_method_get_name(invocation)
        .map(DexExecutionResult::Value))
}

fn method_get_parameter_types(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_method_get_parameter_types(invocation)
        .map(DexExecutionResult::Value))
}

fn method_get_parameter_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_method_get_parameter_count(invocation)
        .map(DexExecutionResult::Int))
}

fn method_get_modifiers(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_method_get_modifiers(invocation)
        .map(DexExecutionResult::Int))
}

fn method_is_synthetic(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_method_is_synthetic(invocation)
        .map(DexExecutionResult::Int))
}

fn method_is_bridge(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_method_is_bridge(invocation)
        .map(DexExecutionResult::Int))
}

fn method_get_return_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_method_get_return_type(invocation)
        .map(DexExecutionResult::Value))
}

fn field_get_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_field_get_int(invocation)
        .map(DexExecutionResult::Int))
}

fn field_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_field_get(invocation)
        .map(DexExecutionResult::Value))
}

fn field_get_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(reflection::reflect_field_get_name(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(Rc::from(value)))))
}

fn field_get_type(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(reflection::reflect_field_get_type(invocation).map(DexExecutionResult::Value))
}

fn field_get_modifiers(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(reflection::reflect_field_get_modifiers(invocation).map(DexExecutionResult::Int))
}

fn field_is_synthetic(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(reflection::reflect_field_is_synthetic(invocation).map(DexExecutionResult::Int))
}

fn field_equals(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(reflection::reflect_field_equals(invocation).map(DexExecutionResult::Int))
}

fn field_hash_code(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(reflection::reflect_field_hash_code(invocation).map(DexExecutionResult::Int))
}

fn array_new_instance(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .reflect_array_new_instance(invocation)
        .map(DexExecutionResult::Value))
}

fn modifier_flag(call: &FrameworkCall<'_>, flag: u32) -> Option<DexExecutionResult> {
    let invocation = call.invocation()?;
    reflection::modifier_has_flag(invocation, flag).map(DexExecutionResult::Int)
}

fn modifier_is_abstract(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(modifier_flag(call, JAVA_ACC_ABSTRACT))
}

fn modifier_is_static(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(modifier_flag(call, JAVA_ACC_STATIC))
}

fn modifier_is_transient(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(modifier_flag(call, JAVA_ACC_TRANSIENT))
}

fn modifier_is_final(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(modifier_flag(call, JAVA_ACC_FINAL))
}

fn modifier_is_private(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(modifier_flag(call, JAVA_ACC_PRIVATE))
}

fn modifier_is_protected(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(modifier_flag(call, JAVA_ACC_PROTECTED))
}

fn modifier_is_public(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(modifier_flag(call, JAVA_ACC_PUBLIC))
}
