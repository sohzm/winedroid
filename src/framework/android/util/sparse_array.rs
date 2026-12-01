use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base SparseArray.java#SparseArray
// cite: frameworks-base SparseLongArray.java#SparseLongArray
// cite: frameworks-base SparseBooleanArray.java#SparseBooleanArray
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/util/SparseArray;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SparseArray.java#SparseArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init,
            },
            // cite: frameworks-base SparseArray.java#size
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: size,
            },
            // cite: frameworks-base SparseArray.java#put
            MethodSpec {
                name: "put",
                proto: "(ILjava/lang/Object;)V",
                handler: put_object,
            },
            // cite: frameworks-base SparseArray.java#get
            MethodSpec {
                name: "get",
                proto: "(I)Ljava/lang/Object;",
                handler: get_object,
            },
            MethodSpec {
                name: "get",
                proto: "(ILjava/lang/Object;)Ljava/lang/Object;",
                handler: get_object_default,
            },
            // cite: frameworks-base SparseArray.java#remove, delete
            MethodSpec {
                name: "remove",
                proto: "(I)V",
                handler: remove,
            },
            MethodSpec {
                name: "delete",
                proto: "(I)V",
                handler: remove,
            },
            // cite: frameworks-base SparseArray.java#removeAt
            MethodSpec {
                name: "removeAt",
                proto: "(I)V",
                handler: remove_at,
            },
            // cite: frameworks-base SparseArray.java#clear
            MethodSpec {
                name: "clear",
                proto: "()V",
                handler: clear,
            },
            // cite: frameworks-base SparseArray.java#valueAt
            MethodSpec {
                name: "valueAt",
                proto: "(I)Ljava/lang/Object;",
                handler: value_at_object,
            },
            // cite: frameworks-base SparseArray.java#keyAt
            MethodSpec {
                name: "keyAt",
                proto: "(I)I",
                handler: key_at,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/util/SparseLongArray;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SparseLongArray.java#SparseLongArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: init,
            },
            // cite: frameworks-base SparseLongArray.java#size
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: size,
            },
            // cite: frameworks-base SparseLongArray.java#put, append
            MethodSpec {
                name: "put",
                proto: "(IJ)V",
                handler: put_long,
            },
            MethodSpec {
                name: "append",
                proto: "(IJ)V",
                handler: put_long,
            },
            // cite: frameworks-base SparseLongArray.java#get
            MethodSpec {
                name: "get",
                proto: "(I)J",
                handler: get_long,
            },
            MethodSpec {
                name: "get",
                proto: "(IJ)J",
                handler: get_long,
            },
            // cite: frameworks-base SparseLongArray.java#delete
            MethodSpec {
                name: "remove",
                proto: "(I)V",
                handler: remove,
            },
            MethodSpec {
                name: "delete",
                proto: "(I)V",
                handler: remove,
            },
            // cite: frameworks-base SparseLongArray.java#removeAt
            MethodSpec {
                name: "removeAt",
                proto: "(I)V",
                handler: remove_at,
            },
            // cite: frameworks-base SparseLongArray.java#clear
            MethodSpec {
                name: "clear",
                proto: "()V",
                handler: clear,
            },
            // cite: frameworks-base SparseLongArray.java#valueAt
            MethodSpec {
                name: "valueAt",
                proto: "(I)J",
                handler: value_at_long,
            },
            // cite: frameworks-base SparseLongArray.java#keyAt
            MethodSpec {
                name: "keyAt",
                proto: "(I)I",
                handler: key_at,
            },
            // cite: frameworks-base SparseLongArray.java#indexOfKey
            MethodSpec {
                name: "indexOfKey",
                proto: "(I)I",
                handler: index_of_key,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/util/SparseBooleanArray;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SparseBooleanArray.java#SparseBooleanArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: init,
            },
            // cite: frameworks-base SparseBooleanArray.java#size
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: size,
            },
            // cite: frameworks-base SparseBooleanArray.java#put, append
            MethodSpec {
                name: "put",
                proto: "(IZ)V",
                handler: put_boolean,
            },
            MethodSpec {
                name: "append",
                proto: "(IZ)V",
                handler: put_boolean,
            },
            // cite: frameworks-base SparseBooleanArray.java#get
            MethodSpec {
                name: "get",
                proto: "(I)Z",
                handler: get_boolean,
            },
            MethodSpec {
                name: "get",
                proto: "(IZ)Z",
                handler: get_boolean,
            },
            // cite: frameworks-base SparseBooleanArray.java#delete
            MethodSpec {
                name: "remove",
                proto: "(I)V",
                handler: remove,
            },
            MethodSpec {
                name: "delete",
                proto: "(I)V",
                handler: remove,
            },
            // cite: frameworks-base SparseBooleanArray.java#removeAt
            MethodSpec {
                name: "removeAt",
                proto: "(I)V",
                handler: remove_at,
            },
            // cite: frameworks-base SparseBooleanArray.java#clear
            MethodSpec {
                name: "clear",
                proto: "()V",
                handler: clear,
            },
            // cite: frameworks-base SparseBooleanArray.java#valueAt
            MethodSpec {
                name: "valueAt",
                proto: "(I)Z",
                handler: value_at_boolean,
            },
            // cite: frameworks-base SparseBooleanArray.java#keyAt
            MethodSpec {
                name: "keyAt",
                proto: "(I)I",
                handler: key_at,
            },
        ],
    },
];

fn init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_sparse_array(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_size(invocation)
        .map(DexExecutionResult::Int))
}

fn put_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_put(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_get(invocation, None)
        .map(DexExecutionResult::Value))
}

fn get_object_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let default_value = invocation.arguments.get(2).cloned();
    Ok(call
        .vm()
        .sparse_array_get(invocation, default_value)
        .map(DexExecutionResult::Value))
}

fn remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_remove(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn remove_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_remove_at(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_clear(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn value_at_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_value_at(invocation)
        .map(DexExecutionResult::Value))
}

fn key_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_key_at(invocation)
        .map(DexExecutionResult::Int))
}

fn index_of_key(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_index_of_key(invocation)
        .map(DexExecutionResult::Int))
}

fn put_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_long_array_put(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_long_array_get(invocation, 0)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn value_at_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_long_array_value_at(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn put_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_boolean_array_put(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_boolean_array_get(invocation, 0)
        .map(DexExecutionResult::Int))
}

fn value_at_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_boolean_array_value_at(invocation)
        .map(DexExecutionResult::Int))
}
