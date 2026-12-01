use crate::dex_interpreter::DexExecutionResult;
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

const MAP_ENTRY_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "getKey",
        proto: "()Ljava/lang/Object;",
        handler: map_entry_get_key,
    },
    MethodSpec {
        name: "getValue",
        proto: "()Ljava/lang/Object;",
        handler: map_entry_get_value,
    },
];

const MAP_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "get",
        proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_get,
    },
    MethodSpec {
        name: "containsKey",
        proto: "(Ljava/lang/Object;)Z",
        handler: map_contains_key,
    },
    MethodSpec {
        name: "put",
        proto: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_put,
    },
    MethodSpec {
        name: "putAll",
        proto: "(Ljava/util/Map;)V",
        handler: map_put_all,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_remove,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: map_clear,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: map_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: map_is_empty,
    },
    MethodSpec {
        name: "entrySet",
        proto: "()Ljava/util/Set;",
        handler: map_entry_set,
    },
    MethodSpec {
        name: "values",
        proto: "()Ljava/util/Collection;",
        handler: map_values,
    },
    MethodSpec {
        name: "keySet",
        proto: "()Ljava/util/Set;",
        handler: map_key_set,
    },
];

const ABSTRACT_MAP_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "get",
        proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_get,
    },
    MethodSpec {
        name: "containsKey",
        proto: "(Ljava/lang/Object;)Z",
        handler: map_contains_key,
    },
    MethodSpec {
        name: "put",
        proto: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_put,
    },
    MethodSpec {
        name: "putAll",
        proto: "(Ljava/util/Map;)V",
        handler: map_put_all,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_remove,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: map_clear,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: map_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: map_is_empty,
    },
    MethodSpec {
        name: "entrySet",
        proto: "()Ljava/util/Set;",
        handler: map_entry_set,
    },
    MethodSpec {
        name: "values",
        proto: "()Ljava/util/Collection;",
        handler: map_values,
    },
    MethodSpec {
        name: "keySet",
        proto: "()Ljava/util/Set;",
        handler: map_key_set,
    },
];

const HASH_MAP_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(I)V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(IF)V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(IFZ)V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/util/Map;)V",
        handler: map_put_all,
    },
    MethodSpec {
        name: "get",
        proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_get,
    },
    MethodSpec {
        name: "containsKey",
        proto: "(Ljava/lang/Object;)Z",
        handler: map_contains_key,
    },
    MethodSpec {
        name: "put",
        proto: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_put,
    },
    MethodSpec {
        name: "putAll",
        proto: "(Ljava/util/Map;)V",
        handler: map_put_all,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_remove,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: map_clear,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: map_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: map_is_empty,
    },
    MethodSpec {
        name: "entrySet",
        proto: "()Ljava/util/Set;",
        handler: map_entry_set,
    },
    MethodSpec {
        name: "values",
        proto: "()Ljava/util/Collection;",
        handler: map_values,
    },
    MethodSpec {
        name: "keySet",
        proto: "()Ljava/util/Set;",
        handler: map_key_set,
    },
];

const SIMPLE_MAP_IMPL_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(I)V",
        handler: void_noop,
    },
    MethodSpec {
        name: "get",
        proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_get,
    },
    MethodSpec {
        name: "containsKey",
        proto: "(Ljava/lang/Object;)Z",
        handler: map_contains_key,
    },
    MethodSpec {
        name: "put",
        proto: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_put,
    },
    MethodSpec {
        name: "putAll",
        proto: "(Ljava/util/Map;)V",
        handler: map_put_all,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
        handler: map_remove,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: map_clear,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: map_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: map_is_empty,
    },
    MethodSpec {
        name: "entrySet",
        proto: "()Ljava/util/Set;",
        handler: map_entry_set,
    },
    MethodSpec {
        name: "values",
        proto: "()Ljava/util/Collection;",
        handler: map_values,
    },
    MethodSpec {
        name: "keySet",
        proto: "()Ljava/util/Set;",
        handler: map_key_set,
    },
];

// cite: libcore Map.java#Map, Entry
// cite: libcore AbstractMap.java#AbstractMap
// cite: libcore SortedMap.java#SortedMap
// cite: libcore NavigableMap.java#NavigableMap
// cite: libcore HashMap.java#HashMap
// cite: libcore LinkedHashMap.java#LinkedHashMap
// cite: libcore IdentityHashMap.java#IdentityHashMap
// cite: libcore WeakHashMap.java#WeakHashMap
// cite: libcore TreeMap.java#TreeMap
// cite: libcore ConcurrentMap.java#ConcurrentMap
// cite: libcore ConcurrentHashMap.java#ConcurrentHashMap
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/Map;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: MAP_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Map$Entry;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: MAP_ENTRY_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/AbstractMap;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/Map;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ABSTRACT_MAP_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/SortedMap;",
        superclass: None,
        interfaces: &["Ljava/util/Map;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/NavigableMap;",
        superclass: None,
        interfaces: &["Ljava/util/SortedMap;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/HashMap;",
        superclass: Some("Ljava/util/AbstractMap;"),
        interfaces: &[
            "Ljava/util/Map;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: HASH_MAP_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/LinkedHashMap;",
        superclass: Some("Ljava/util/HashMap;"),
        interfaces: &["Ljava/util/Map;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: HASH_MAP_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/IdentityHashMap;",
        superclass: Some("Ljava/util/AbstractMap;"),
        interfaces: &[
            "Ljava/util/Map;",
            "Ljava/io/Serializable;",
            "Ljava/lang/Cloneable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: SIMPLE_MAP_IMPL_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/WeakHashMap;",
        superclass: Some("Ljava/util/AbstractMap;"),
        interfaces: &["Ljava/util/Map;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: SIMPLE_MAP_IMPL_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/TreeMap;",
        superclass: Some("Ljava/util/AbstractMap;"),
        interfaces: &[
            "Ljava/util/NavigableMap;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: SIMPLE_MAP_IMPL_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ConcurrentMap;",
        superclass: None,
        interfaces: &["Ljava/util/Map;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ConcurrentHashMap;",
        superclass: Some("Ljava/util/AbstractMap;"),
        interfaces: &[
            "Ljava/util/concurrent/ConcurrentMap;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: SIMPLE_MAP_IMPL_METHODS,
    },
];

fn void_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn map_entry_get_key(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .map_entry_key(invocation)
        .map(DexExecutionResult::Value))
}

fn map_entry_get_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .map_entry_value(invocation)
        .map(DexExecutionResult::Value))
}

fn map_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .read_hash_map_value(invocation)
        .map(DexExecutionResult::Value))
}

fn map_contains_key(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .hash_map_contains_key(invocation)
        .map(DexExecutionResult::Int))
}

fn map_put(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_hash_map_value(invocation)
        .map(DexExecutionResult::Value))
}

fn map_put_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().initialize_hash_map_from_map(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn map_remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .remove_hash_map_value(invocation)
        .map(DexExecutionResult::Value))
}

fn map_clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().clear_hash_map(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn map_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .hash_map_size(invocation)
        .map(DexExecutionResult::Int))
}

fn map_is_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .hash_map_is_empty(invocation)
        .map(DexExecutionResult::Int))
}

fn map_entry_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .map_entry_set(invocation)
        .map(DexExecutionResult::Value))
}

fn map_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .map_values(invocation)
        .map(DexExecutionResult::Value))
}

fn map_key_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .map_key_set(invocation)
        .map(DexExecutionResult::Value))
}
