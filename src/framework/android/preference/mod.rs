pub(crate) mod impls;

use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_FINAL, ACC_PUBLIC,
};

use super::app::fragment::fragment_get_activity;
use crate::framework::androidx::preference::get_default_shared_preferences;

// cite: frameworks-base Preference.java#Preference
// cite: frameworks-base PreferenceGroup.java#PreferenceGroup
// cite: frameworks-base PreferenceScreen.java#PreferenceScreen
// cite: frameworks-base DialogPreference.java#DialogPreference
// cite: frameworks-base ListPreference.java#ListPreference
// cite: frameworks-base PreferenceFragment.java#PreferenceFragment
// cite: frameworks-base PreferenceManager.java#PreferenceManager
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/preference/PreferenceManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PreferenceManager.java#getDefaultSharedPreferences
            MethodSpec {
                name: "getDefaultSharedPreferences",
                proto: "(Landroid/content/Context;)Landroid/content/SharedPreferences;",
                handler: get_default_shared_preferences,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/preference/Preference;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Preference.java#getSharedPreferences
            MethodSpec {
                name: "getSharedPreferences",
                proto: "()Landroid/content/SharedPreferences;",
                handler: get_shared_preferences,
            },
            // cite: frameworks-base Preference.java#setSummary
            MethodSpec {
                name: "setSummary",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: set_summary,
            },
            MethodSpec {
                name: "setSummary",
                proto: "(I)V",
                handler: set_summary,
            },
            // cite: frameworks-base Preference.java#setTitle
            MethodSpec {
                name: "setTitle",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: set_title,
            },
            MethodSpec {
                name: "setTitle",
                proto: "(I)V",
                handler: set_title,
            },
            // cite: frameworks-base Preference.java#getSummary
            MethodSpec {
                name: "getSummary",
                proto: "()Ljava/lang/CharSequence;",
                handler: get_summary,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/preference/PreferenceGroup;",
        superclass: Some("Landroid/preference/Preference;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/preference/PreferenceScreen;",
        superclass: Some("Landroid/preference/PreferenceGroup;"),
        interfaces: &["Landroid/widget/AdapterView$OnItemClickListener;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Preference.java#getSharedPreferences
            MethodSpec {
                name: "getSharedPreferences",
                proto: "()Landroid/content/SharedPreferences;",
                handler: get_shared_preferences,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/preference/DialogPreference;",
        superclass: Some("Landroid/preference/Preference;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/preference/ListPreference;",
        superclass: Some("Landroid/preference/DialogPreference;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ListPreference.java#setSummary
            MethodSpec {
                name: "setSummary",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: set_summary,
            },
            MethodSpec {
                name: "setSummary",
                proto: "(I)V",
                handler: set_summary,
            },
            // cite: frameworks-base Preference.java#setTitle
            MethodSpec {
                name: "setTitle",
                proto: "(Ljava/lang/CharSequence;)V",
                handler: set_title,
            },
            MethodSpec {
                name: "setTitle",
                proto: "(I)V",
                handler: set_title,
            },
            // cite: frameworks-base ListPreference.java#getSummary, getEntry, getValue
            MethodSpec {
                name: "getSummary",
                proto: "()Ljava/lang/CharSequence;",
                handler: get_summary,
            },
            MethodSpec {
                name: "getEntry",
                proto: "()Ljava/lang/CharSequence;",
                handler: get_entry,
            },
            MethodSpec {
                name: "getValue",
                proto: "()Ljava/lang/String;",
                handler: get_value,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/preference/PreferenceFragment;",
        superclass: Some("Landroid/app/Fragment;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PreferenceFragment.java#PreferenceFragment
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base PreferenceFragment.java#onCreate
            MethodSpec {
                name: "onCreate",
                proto: "(Landroid/os/Bundle;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onResume",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "onPause",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base Fragment.java#getActivity, getContext
            MethodSpec {
                name: "getActivity",
                proto: "()Landroid/app/Activity;",
                handler: fragment_get_activity,
            },
            MethodSpec {
                name: "getContext",
                proto: "()Landroid/content/Context;",
                handler: fragment_get_activity,
            },
            // cite: frameworks-base PreferenceFragment.java#addPreferencesFromResource
            MethodSpec {
                name: "addPreferencesFromResource",
                proto: "(I)V",
                handler: add_preferences_from_resource,
            },
            // cite: frameworks-base PreferenceFragment.java#findPreference
            MethodSpec {
                name: "findPreference",
                proto: "(Ljava/lang/CharSequence;)Landroid/preference/Preference;",
                handler: find_preference,
            },
            // cite: frameworks-base PreferenceFragment.java#getPreferenceScreen
            MethodSpec {
                name: "getPreferenceScreen",
                proto: "()Landroid/preference/PreferenceScreen;",
                handler: get_preference_screen,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/PreferenceFragment;",
        superclass: Some("Landroid/app/Fragment;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: Some(FrameworkNewInstanceKind::Abstract),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PreferenceFragment.java#PreferenceFragment
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn get_shared_preferences(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let value = call
        .vm()
        .default_shared_preferences_reference()
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(value)))
}

fn add_preferences_from_resource(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    match call.vm().inflate_preferences_from_resource(invocation) {
        Ok(Some(())) => Ok(Some(DexExecutionResult::Void)),
        Ok(None) => Ok(Some(DexExecutionResult::Throw(
            call.vm()
                .resource_not_found_for_request(invocation, "preference XML"),
        ))),
        Err(error) => Ok(Some(DexExecutionResult::Throw(
            call.vm().resource_not_found_exception(error),
        ))),
    }
}

fn find_preference(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .preference_find(invocation)
        .map(DexExecutionResult::Value))
}

fn get_preference_screen(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/preference/PreferenceScreen;.instance"),
    ))))
}

fn set_summary(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    match call.vm().preference_set_summary(invocation) {
        Ok(Some(())) => Ok(Some(DexExecutionResult::Void)),
        Ok(None) => Ok(Some(DexExecutionResult::Throw(
            call.vm()
                .resource_not_found_for_request(invocation, "preference summary"),
        ))),
        Err(error) => Ok(Some(DexExecutionResult::Throw(
            call.vm().resource_not_found_exception(error),
        ))),
    }
}

fn set_title(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    match call.vm().preference_set_title(invocation) {
        Ok(Some(())) => Ok(Some(DexExecutionResult::Void)),
        Ok(None) => Ok(Some(DexExecutionResult::Throw(
            call.vm()
                .resource_not_found_for_request(invocation, "preference title"),
        ))),
        Err(error) => Ok(Some(DexExecutionResult::Throw(
            call.vm().resource_not_found_exception(error),
        ))),
    }
}

fn get_summary(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .preference_get_summary(invocation)
        .map(DexExecutionResult::Value))
}

fn get_entry(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .list_preference_get_entry(invocation)
        .map(DexExecutionResult::Value))
}

fn get_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .list_preference_get_value(invocation)
        .map(DexExecutionResult::Value))
}
