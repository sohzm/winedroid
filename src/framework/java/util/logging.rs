use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_PUBLIC,
};

// cite: libcore Logger.java#Logger
// cite: libcore Level.java#Level
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/logging/Logger;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "global",
            type_descriptor: "Ljava/util/logging/Logger;",
            value: StaticFieldValue::Dynamic(|_| {
                Some(DexValue::Reference(Rc::from(
                    "Ljava/util/logging/Logger;:global",
                )))
            }),
        }],
        instance_fields: &[],
        methods: &[
            // cite: libcore Logger.java#getLogger, getGlobal
            MethodSpec {
                name: "getLogger",
                proto: "(Ljava/lang/String;)Ljava/util/logging/Logger;",
                handler: logger_get_logger,
            },
            MethodSpec {
                name: "getLogger",
                proto: "(Ljava/lang/String;Ljava/lang/String;)Ljava/util/logging/Logger;",
                handler: logger_get_logger,
            },
            MethodSpec {
                name: "getGlobal",
                proto: "()Ljava/util/logging/Logger;",
                handler: logger_get_global,
            },
            // cite: libcore Logger.java#getName
            MethodSpec {
                name: "getName",
                proto: "()Ljava/lang/String;",
                handler: logger_get_name,
            },
            // cite: libcore Logger.java#log, fine, info, warning, severe, config
            MethodSpec {
                name: "log",
                proto: "(Ljava/util/logging/Level;Ljava/lang/String;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "log",
                proto: "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Object;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "log",
                proto: "(Ljava/util/logging/Level;Ljava/lang/String;[Ljava/lang/Object;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "log",
                proto: "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Throwable;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "fine",
                proto: "(Ljava/lang/String;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "info",
                proto: "(Ljava/lang/String;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "warning",
                proto: "(Ljava/lang/String;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "severe",
                proto: "(Ljava/lang/String;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "config",
                proto: "(Ljava/lang/String;)V",
                handler: logger_noop,
            },
            // cite: libcore Logger.java#isLoggable, setLevel, getLevel
            MethodSpec {
                name: "isLoggable",
                proto: "(Ljava/util/logging/Level;)Z",
                handler: logger_false,
            },
            MethodSpec {
                name: "setLevel",
                proto: "(Ljava/util/logging/Level;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "getLevel",
                proto: "()Ljava/util/logging/Level;",
                handler: logger_get_level,
            },
            // cite: libcore Logger.java#addHandler, removeHandler, getHandlers, setUseParentHandlers, setFilter
            MethodSpec {
                name: "addHandler",
                proto: "(Ljava/util/logging/Handler;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "removeHandler",
                proto: "(Ljava/util/logging/Handler;)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "setUseParentHandlers",
                proto: "(Z)V",
                handler: logger_noop,
            },
            MethodSpec {
                name: "getUseParentHandlers",
                proto: "()Z",
                handler: logger_false,
            },
            MethodSpec {
                name: "setFilter",
                proto: "(Ljava/util/logging/Filter;)V",
                handler: logger_noop,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/logging/Level;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "OFF",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_off),
            },
            StaticFieldSpec {
                name: "SEVERE",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_severe),
            },
            StaticFieldSpec {
                name: "WARNING",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_warning),
            },
            StaticFieldSpec {
                name: "INFO",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_info),
            },
            StaticFieldSpec {
                name: "CONFIG",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_config),
            },
            StaticFieldSpec {
                name: "FINE",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_fine),
            },
            StaticFieldSpec {
                name: "FINER",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_finer),
            },
            StaticFieldSpec {
                name: "FINEST",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_finest),
            },
            StaticFieldSpec {
                name: "ALL",
                type_descriptor: "Ljava/util/logging/Level;",
                value: StaticFieldValue::Dynamic(level_all),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: libcore Level.java#getName, getLocalizedName, intValue, toString
            MethodSpec {
                name: "getName",
                proto: "()Ljava/lang/String;",
                handler: level_get_name,
            },
            MethodSpec {
                name: "getLocalizedName",
                proto: "()Ljava/lang/String;",
                handler: level_get_name,
            },
            MethodSpec {
                name: "intValue",
                proto: "()I",
                handler: level_int_value,
            },
            MethodSpec {
                name: "toString",
                proto: "()Ljava/lang/String;",
                handler: level_get_name,
            },
            // cite: libcore Level.java#parse
            MethodSpec {
                name: "parse",
                proto: "(Ljava/lang/String;)Ljava/util/logging/Level;",
                handler: level_parse,
            },
        ],
    },
];

fn level_reference(name: &str, value: i32) -> DexValue {
    DexValue::Reference(Rc::from(format!(
        "Ljava/util/logging/Level;:{name}:{value}"
    )))
}

fn level_off(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(level_reference("OFF", 0x7fff_ffff))
}

fn level_severe(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(level_reference("SEVERE", 1000))
}

fn level_warning(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(level_reference("WARNING", 900))
}

fn level_info(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(level_reference("INFO", 800))
}

fn level_config(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(level_reference("CONFIG", 700))
}

fn level_fine(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(level_reference("FINE", 500))
}

fn level_finer(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(level_reference("FINER", 400))
}

fn level_finest(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(level_reference("FINEST", 300))
}

fn level_all(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(level_reference("ALL", i32::MIN))
}

fn logger_reference(name: &str) -> DexValue {
    DexValue::Reference(Rc::from(format!("Ljava/util/logging/Logger;:{name}")))
}

fn logger_name(value: &DexValue) -> String {
    match value {
        DexValue::Reference(reference) => reference
            .strip_prefix("Ljava/util/logging/Logger;:")
            .unwrap_or("global")
            .to_owned(),
        _ => "global".to_owned(),
    }
}

// cite: libcore Logger.java#getLogger
fn logger_get_logger(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::String(name)) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(logger_reference(name))))
}

fn logger_get_global(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(logger_reference("global"))))
}

// cite: libcore Logger.java#getName
fn logger_get_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let name = logger_name(receiver);
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        name,
    )))))
}

fn logger_get_level(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/logging/Level;:INFO:800"),
    ))))
}

fn logger_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn logger_false(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

// cite: libcore Level.java#getName, getLocalizedName
fn level_get_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Reference(reference)) = call.arg(0) else {
        return Ok(None);
    };
    let name = reference
        .strip_prefix("Ljava/util/logging/Level;:")
        .and_then(|rest| rest.split(':').next())
        .unwrap_or("INFO");
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        name,
    )))))
}

// cite: libcore Level.java#intValue
fn level_int_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Reference(reference)) = call.arg(0) else {
        return Ok(None);
    };
    let value = reference
        .strip_prefix("Ljava/util/logging/Level;:")
        .and_then(|rest| rest.split_once(':'))
        .and_then(|(_name, value)| value.parse::<i32>().ok())
        .unwrap_or(800);
    Ok(Some(DexExecutionResult::Int(value)))
}

// cite: libcore Level.java#parse
fn level_parse(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::String(name)) = call.arg(0) else {
        return Ok(None);
    };
    let value = match name.as_ref() {
        "OFF" => 0x7fff_ffff,
        "SEVERE" => 1000,
        "WARNING" => 900,
        "INFO" => 800,
        "CONFIG" => 700,
        "FINE" => 500,
        "FINER" => 400,
        "FINEST" => 300,
        "ALL" => i32::MIN,
        other => other.parse::<i32>().unwrap_or(800),
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Ljava/util/logging/Level;:{name}:{value}")),
    ))))
}

#[allow(dead_code)]
fn _level_field_context(_ctx: &FrameworkFieldContext<'_>) {}
