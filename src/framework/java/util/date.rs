use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::java::text::date_format::date_millis_field;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_PUBLIC,
};

// cite: libcore Date.java#Date
// cite: libcore Calendar.java#Calendar
// cite: libcore Random.java#Random
// cite: libcore ThreadLocalRandom.java#ThreadLocalRandom
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/Date;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/io/Serializable;",
            "Ljava/lang/Cloneable;",
            "Ljava/lang/Comparable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Date.java#Date
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: date_init_now,
            },
            MethodSpec {
                name: "<init>",
                proto: "(J)V",
                handler: date_init_millis,
            },
            // cite: libcore Date.java#getTime, setTime
            MethodSpec {
                name: "getTime",
                proto: "()J",
                handler: date_get_time,
            },
            MethodSpec {
                name: "setTime",
                proto: "(J)V",
                handler: date_init_millis,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Calendar;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/io/Serializable;",
            "Ljava/lang/Cloneable;",
            "Ljava/lang/Comparable;",
        ],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Calendar.java#getInstance, get
            MethodSpec {
                name: "getInstance",
                proto: "()Ljava/util/Calendar;",
                handler: calendar_get_instance,
            },
            MethodSpec {
                name: "get",
                proto: "(I)I",
                handler: calendar_get,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Random;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Random.java#Random
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: random_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(J)V",
                handler: random_init,
            },
            // cite: libcore Random.java#nextInt, next
            MethodSpec {
                name: "nextInt",
                proto: "()I",
                handler: random_next_unbounded_int,
            },
            MethodSpec {
                name: "nextInt",
                proto: "(I)I",
                handler: random_next_int,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ThreadLocalRandom;",
        superclass: Some("Ljava/util/Random;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ThreadLocalRandom.java#current
            MethodSpec {
                name: "current",
                proto: "()Ljava/util/concurrent/ThreadLocalRandom;",
                handler: thread_local_random_current,
            },
        ],
    },
];

fn date_init_now(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let millis = call.vm().current_wall_clock_millis();
    if !call.write_field(receiver, &date_millis_field(), DexValue::Long(millis)) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn date_init_millis(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let Some(DexValue::Long(millis)) = call.arg(1) else {
        return Ok(None);
    };
    if !call.write_field(receiver, &date_millis_field(), DexValue::Long(*millis)) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn date_get_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let Some(DexValue::Long(millis)) = call.read_field(receiver, &date_millis_field()) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(millis))))
}

fn calendar_get_instance(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/Calendar;.bootstrap"),
    ))))
}

fn calendar_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(field) = args[1] else {
        return Ok(None);
    };
    match field {
        11 => Ok(Some(DexExecutionResult::Int(12))),
        _ => Ok(None),
    }
}

fn random_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call.vm().initialize_random(invocation)?.is_none() {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn random_next_unbounded_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .random_next_unbounded_int(invocation)?
        .map(DexExecutionResult::Int))
}

fn random_next_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .random_next_int(invocation)?
        .map(DexExecutionResult::Int))
}

fn thread_local_random_current(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/Random;.bootstrap"),
    ))))
}
