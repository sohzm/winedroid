use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_FINAL, ACC_PUBLIC};

const ARRAYS_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "asList",
        proto: "([Ljava/lang/Object;)Ljava/util/List;",
        handler: arrays_as_list,
    },
    // cite: libcore Arrays.java#fill
    MethodSpec {
        name: "fill",
        proto: "([II)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([FF)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([BB)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([ZZ)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([SS)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([JJ)V",
        handler: arrays_fill_long_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([Ljava/lang/Object;Ljava/lang/Object;)V",
        handler: arrays_fill_all,
    },
    MethodSpec {
        name: "fill",
        proto: "([JIIJ)V",
        handler: arrays_fill_long_range,
    },
    MethodSpec {
        name: "fill",
        proto: "([IIII)V",
        handler: arrays_fill_int_range,
    },
    MethodSpec {
        name: "fill",
        proto: "([Ljava/lang/Object;IILjava/lang/Object;)V",
        handler: arrays_fill_object_range,
    },
    MethodSpec {
        name: "equals",
        proto: "([Ljava/lang/Object;[Ljava/lang/Object;)Z",
        handler: arrays_equals_object,
    },
    MethodSpec {
        name: "sort",
        proto: "([III)V",
        handler: arrays_sort_int_range,
    },
    MethodSpec {
        name: "copyOf",
        proto: "([Ljava/lang/Object;I)[Ljava/lang/Object;",
        handler: arrays_copy_of_object,
    },
    MethodSpec {
        name: "copyOfRange",
        proto: "([Ljava/lang/Object;II)[Ljava/lang/Object;",
        handler: arrays_copy_of_range_object,
    },
    MethodSpec {
        name: "copyOfRange",
        proto: "([Ljava/lang/Object;IILjava/lang/Class;)[Ljava/lang/Object;",
        handler: arrays_copy_of_range_object,
    },
    MethodSpec {
        name: "copyOf",
        proto: "([II)[I",
        handler: arrays_copy_of_int,
    },
    MethodSpec {
        name: "copyOf",
        proto: "([JI)[J",
        handler: arrays_copy_of_long,
    },
    // cite: libcore Arrays.java#toString
    MethodSpec {
        name: "toString",
        proto: "([Ljava/lang/Object;)Ljava/lang/String;",
        handler: arrays_to_string_object,
    },
    // cite: libcore Arrays.java#hashCode
    MethodSpec {
        name: "hashCode",
        proto: "([Ljava/lang/Object;)I",
        handler: arrays_hash_code_object,
    },
];

const COLLECTIONS_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "singletonList",
        proto: "(Ljava/lang/Object;)Ljava/util/List;",
        handler: collections_singleton_list,
    },
    MethodSpec {
        name: "singletonMap",
        proto: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;",
        handler: collections_singleton_map,
    },
    MethodSpec {
        name: "emptyList",
        proto: "()Ljava/util/List;",
        handler: collections_empty_list,
    },
    MethodSpec {
        name: "reverse",
        proto: "(Ljava/util/List;)V",
        handler: collections_reverse,
    },
    MethodSpec {
        name: "sort",
        proto: "(Ljava/util/List;)V",
        handler: collections_sort,
    },
    MethodSpec {
        name: "unmodifiableList",
        proto: "(Ljava/util/List;)Ljava/util/List;",
        handler: collections_identity,
    },
    // cite: libcore Collections.java#unmodifiableSet, unmodifiableCollection, emptySet, addAll
    MethodSpec {
        name: "unmodifiableSet",
        proto: "(Ljava/util/Set;)Ljava/util/Set;",
        handler: collections_identity,
    },
    MethodSpec {
        name: "unmodifiableCollection",
        proto: "(Ljava/util/Collection;)Ljava/util/Collection;",
        handler: collections_identity,
    },
    MethodSpec {
        name: "emptySet",
        proto: "()Ljava/util/Set;",
        handler: collections_empty_set,
    },
    MethodSpec {
        name: "addAll",
        proto: "(Ljava/util/Collection;[Ljava/lang/Object;)Z",
        handler: collections_add_all,
    },
    MethodSpec {
        name: "binarySearch",
        proto: "(Ljava/util/List;Ljava/lang/Object;)I",
        handler: collections_binary_search,
    },
    MethodSpec {
        name: "singleton",
        proto: "(Ljava/lang/Object;)Ljava/util/Set;",
        handler: collections_singleton,
    },
    MethodSpec {
        name: "newSetFromMap",
        proto: "(Ljava/util/Map;)Ljava/util/Set;",
        handler: collections_new_set_from_map,
    },
    MethodSpec {
        name: "emptyMap",
        proto: "()Ljava/util/Map;",
        handler: collections_empty_map,
    },
    MethodSpec {
        name: "unmodifiableMap",
        proto: "(Ljava/util/Map;)Ljava/util/Map;",
        handler: collections_identity,
    },
    MethodSpec {
        name: "synchronizedMap",
        proto: "(Ljava/util/Map;)Ljava/util/Map;",
        handler: collections_synchronized_map,
    },
];

const UUID_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "randomUUID",
        proto: "()Ljava/util/UUID;",
        handler: uuid_random,
    },
    MethodSpec {
        name: "toString",
        proto: "()Ljava/lang/String;",
        handler: uuid_to_string,
    },
    // cite: libcore UUID.java#getMostSignificantBits, getLeastSignificantBits
    MethodSpec {
        name: "getMostSignificantBits",
        proto: "()J",
        handler: uuid_most_sig_bits,
    },
    MethodSpec {
        name: "getLeastSignificantBits",
        proto: "()J",
        handler: uuid_least_sig_bits,
    },
];

// cite: libcore Arrays.java#Arrays
// cite: libcore Collections.java#Collections
// cite: libcore UUID.java#UUID
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/Arrays;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ARRAYS_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Collections;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: COLLECTIONS_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/UUID;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: UUID_METHODS,
    },
];

fn arrays_as_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_as_list(invocation)
        .map(DexExecutionResult::Value))
}

// cite: libcore Arrays.java#fill
fn arrays_fill_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([array, value]) = call.args() else {
        return Ok(None);
    };
    let Some(len) = call.vm().array_len(array) else {
        return Ok(None);
    };
    for i in 0..len {
        call.vm().array_set(array, i, value.clone());
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore Arrays.java#fill
fn arrays_fill_long_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (array, val) = match args {
        [array, DexValue::Long(v)] => (array, *v),
        [array, DexValue::Long(lo), DexValue::Long(hi)] if lo == hi => (array, *lo),
        _ => return Ok(None),
    };
    let Some(len) = call.vm().array_len(array) else {
        return Ok(None);
    };
    for i in 0..len {
        call.vm().array_set(array, i, DexValue::Long(val));
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_fill_long_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().arrays_fill_long_range(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_fill_int_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().arrays_fill_int_range(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_fill_object_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().arrays_fill_object_range(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_equals_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_equals_object(invocation)
        .map(DexExecutionResult::Int))
}

fn arrays_sort_int_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().arrays_sort_int_range(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn arrays_copy_of_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_copy_of_object(invocation)
        .map(DexExecutionResult::Value))
}

fn arrays_copy_of_range_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_copy_of_range_object(invocation)
        .map(DexExecutionResult::Value))
}

fn arrays_copy_of_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_copy_of_int(invocation)
        .map(DexExecutionResult::Value))
}

fn arrays_copy_of_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .arrays_copy_of_long(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_singleton_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_singleton_list(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_singleton_map(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Collections.java#singletonMap
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_singleton_map(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_empty_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().collections_empty_list(),
    )))
}

fn collections_reverse(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().collections_reverse_list(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn collections_sort(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .vm()
        .collections_sort_list(invocation, call.depth())?
        .is_none()
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn collections_identity(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(
        crate::framework::java::util::impls::collections_identity(invocation)
            .map(DexExecutionResult::Value),
    )
}

fn collections_binary_search(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_binary_search(invocation, call.depth())?
        .map(DexExecutionResult::Int))
}

fn collections_singleton(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_singleton_set(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_new_set_from_map(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .collections_new_set_from_map(invocation)
        .map(DexExecutionResult::Value))
}

fn collections_empty_map(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from("Ljava/util/Map;:collections:emptyMap"),
    ))))
}

// cite: libcore Collections.java#emptySet
fn collections_empty_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let set = call.alloc_object("Ljava/util/HashSet;");
    let key = call.value_identity_key(&set);
    call.collections_mut().list_entries.insert(key, Vec::new());
    Ok(Some(DexExecutionResult::Value(set)))
}

// cite: libcore Collections.java#addAll
fn collections_add_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([collection, elements]) = call.args() else {
        return Ok(None);
    };
    let collection = collection.clone();
    let Some(values) = call.vm().array_to_vec(elements) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let mut changed = false;
    let is_set = call
        .value_class_descriptor(&collection)
        .is_some_and(|d| d.contains("Set"));
    let col_key = call.value_identity_key(&collection);
    let mut collections = call.collections_mut();
    let entries = collections.list_entries.entry(col_key).or_default();
    for val in values {
        if is_set && entries.contains(&val) {
            continue;
        }
        entries.push(val);
        changed = true;
    }
    Ok(Some(DexExecutionResult::Int(i32::from(changed))))
}

// cite: libcore Arrays.java#toString
fn arrays_to_string_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(arg) = call.arg(0) else {
        return Ok(None);
    };
    if matches!(arg, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Value(DexValue::String(
            std::rc::Rc::from("null"),
        ))));
    }
    let Some(values) = call.vm().array_to_vec(arg) else {
        return Ok(None);
    };
    let mut out = String::from("[");
    for (idx, val) in values.iter().enumerate() {
        if idx > 0 {
            out.push_str(", ");
        }
        match val {
            DexValue::Null => out.push_str("null"),
            DexValue::String(s) => out.push_str(s),
            other => {
                if let Some(s) = call.vm().string_text(other) {
                    out.push_str(&s);
                } else {
                    out.push_str(&other.to_string());
                }
            }
        }
    }
    out.push(']');
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from(out),
    ))))
}

// cite: libcore Arrays.java#hashCode
fn arrays_hash_code_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(arg) = call.arg(0) else {
        return Ok(None);
    };
    if matches!(arg, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let Some(values) = call.vm().array_to_vec(arg) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let mut hash: i32 = 1;
    for val in values {
        let elem = match val {
            DexValue::Null => 0,
            DexValue::Int(v) => v,
            DexValue::Long(v) => (v ^ (v >> 32)) as i32,
            DexValue::Float(v) => v.to_bits() as i32,
            DexValue::String(s) => {
                let mut h = 0i32;
                for u in s.encode_utf16() {
                    h = h.wrapping_mul(31).wrapping_add(i32::from(u));
                }
                h
            }
            DexValue::Object(o) => o.id as i32,
            DexValue::Reference(r) => {
                let mut h = 0i32;
                for b in r.as_bytes() {
                    h = h.wrapping_mul(31).wrapping_add(i32::from(*b));
                }
                h
            }
            DexValue::Uninitialized => 0,
        };
        hash = hash.wrapping_mul(31).wrapping_add(elem);
    }
    Ok(Some(DexExecutionResult::Int(hash)))
}

fn parse_uuid_halves(value: &DexValue) -> Option<(i64, i64)> {
    let DexValue::Reference(reference) = value else {
        return None;
    };
    let text = reference.strip_prefix("Ljava/util/UUID;:")?;
    let hex: String = text.chars().filter(|&c| c != '-').collect();
    if hex.len() != 32 {
        return None;
    }
    let msb = u64::from_str_radix(&hex[0..16], 16).ok()? as i64;
    let lsb = u64::from_str_radix(&hex[16..32], 16).ok()? as i64;
    Some((msb, lsb))
}

// cite: libcore UUID.java#getMostSignificantBits
fn uuid_most_sig_bits(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let (msb, _) = parse_uuid_halves(receiver).unwrap_or((0, 0));
    Ok(Some(DexExecutionResult::Value(DexValue::Long(msb))))
}

// cite: libcore UUID.java#getLeastSignificantBits
fn uuid_least_sig_bits(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let (_, lsb) = parse_uuid_halves(receiver).unwrap_or((0, 0));
    Ok(Some(DexExecutionResult::Value(DexValue::Long(lsb))))
}

fn collections_synchronized_map(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(
        <dyn crate::framework::vm::FrameworkVm>::collections_synchronized_map(invocation)
            .map(DexExecutionResult::Value),
    )
}

fn uuid_random(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore UUID.java#randomUUID
    let Some(value) = random_uuid_string() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/util/UUID;:{value}")),
    ))))
}

fn uuid_to_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore UUID.java#toString
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 1 {
        return Ok(None);
    }
    let DexValue::Reference(reference) = &invocation.arguments[0] else {
        return Ok(None);
    };
    let Some(value) = reference
        .strip_prefix("Ljava/util/UUID;:")
        .map(str::to_owned)
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::String(
        std::rc::Rc::from(value),
    ))))
}

#[cfg(windows)]
fn fill_random_bytes(bytes: &mut [u8]) -> bool {
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;
    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(
            h_algorithm: *mut std::ffi::c_void,
            pb_buffer: *mut u8,
            cb_buffer: u32,
            dw_flags: u32,
        ) -> i32;
    }
    let Ok(len) = u32::try_from(bytes.len()) else {
        return false;
    };
    unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            len,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        ) == 0
    }
}

#[cfg(not(windows))]
fn fill_random_bytes(bytes: &mut [u8]) -> bool {
    use std::io::Read;
    std::fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(bytes))
        .is_ok()
}

// cite: libcore UUID.java#randomUUID
fn random_uuid_string() -> Option<String> {
    let mut bytes = [0u8; 16];
    if !fill_random_bytes(&mut bytes) {
        return None;
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    Some(format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15]
    ))
}
