use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base SharedPreferences.java#SharedPreferences, OnSharedPreferenceChangeListener, Editor, contains, getBoolean, getString, getInt, getLong, edit, putBoolean, putString, putInt, putLong, remove, clear, apply, commit
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/content/SharedPreferences;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "contains",
                proto: "(Ljava/lang/String;)Z",
                handler: prefs_contains,
            },
            MethodSpec {
                name: "getBoolean",
                proto: "(Ljava/lang/String;Z)Z",
                handler: prefs_get_boolean,
            },
            MethodSpec {
                name: "getString",
                proto: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                handler: prefs_get_string,
            },
            MethodSpec {
                name: "getInt",
                proto: "(Ljava/lang/String;I)I",
                handler: prefs_get_int,
            },
            MethodSpec {
                name: "getLong",
                proto: "(Ljava/lang/String;J)J",
                handler: prefs_get_long,
            },
            MethodSpec {
                name: "edit",
                proto: "()Landroid/content/SharedPreferences$Editor;",
                handler: prefs_edit,
            },
            // cite: frameworks-base SharedPreferences.java#registerOnSharedPreferenceChangeListener, unregisterOnSharedPreferenceChangeListener
            MethodSpec {
                name: "registerOnSharedPreferenceChangeListener",
                proto: "(Landroid/content/SharedPreferences$OnSharedPreferenceChangeListener;)V",
                handler: prefs_noop_void,
            },
            MethodSpec {
                name: "unregisterOnSharedPreferenceChangeListener",
                proto: "(Landroid/content/SharedPreferences$OnSharedPreferenceChangeListener;)V",
                handler: prefs_noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/SharedPreferences$OnSharedPreferenceChangeListener;",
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
        descriptor: "Landroid/content/SharedPreferences$Editor;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "putBoolean",
                proto: "(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                handler: editor_put_boolean,
            },
            MethodSpec {
                name: "putString",
                proto: "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                handler: editor_put_string,
            },
            MethodSpec {
                name: "putInt",
                proto: "(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;",
                handler: editor_put_int,
            },
            MethodSpec {
                name: "putLong",
                proto: "(Ljava/lang/String;J)Landroid/content/SharedPreferences$Editor;",
                handler: editor_put_long,
            },
            MethodSpec {
                name: "remove",
                proto: "(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                handler: editor_remove,
            },
            MethodSpec {
                name: "clear",
                proto: "()Landroid/content/SharedPreferences$Editor;",
                handler: editor_clear,
            },
            MethodSpec {
                name: "apply",
                proto: "()V",
                handler: editor_apply,
            },
            MethodSpec {
                name: "commit",
                proto: "()Z",
                handler: editor_commit,
            },
        ],
    },
];

fn prefs_noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn prefs_contains(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_contains(invocation)
        .map(DexExecutionResult::Int))
}

fn prefs_get_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_get_boolean(invocation)
        .map(DexExecutionResult::Int))
}

fn prefs_get_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_get_string(invocation)
        .map(DexExecutionResult::Value))
}

fn prefs_get_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_get_int(invocation)
        .map(DexExecutionResult::Int))
}

fn prefs_get_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_get_long(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn prefs_edit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_edit(invocation)
        .map(DexExecutionResult::Value))
}

fn editor_put_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_editor_put_boolean(invocation)
        .map(DexExecutionResult::Value))
}

fn editor_put_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_editor_put_string(invocation)
        .map(DexExecutionResult::Value))
}

fn editor_put_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_editor_put_int(invocation)
        .map(DexExecutionResult::Value))
}

fn editor_put_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_editor_put_long(invocation)
        .map(DexExecutionResult::Value))
}

fn editor_remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_editor_remove(invocation)
        .map(DexExecutionResult::Value))
}

fn editor_clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_editor_clear(invocation)
        .map(DexExecutionResult::Value))
}

fn editor_apply(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_editor_apply(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn editor_commit(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .shared_preferences_editor_commit(invocation)
        .map(DexExecutionResult::Int))
}
