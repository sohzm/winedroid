use crate::framework::prelude::*;

impl dyn FrameworkVm + '_ {
    // cite: androidx FragmentManager.java#moveToState
    pub(crate) fn run_pending_fragment(&self, depth: usize) -> Result<()> {
        let Some(fragment) = self.framework().app.borrow_mut().pending_fragment.take() else {
            return Ok(());
        };
        let Some(class_descriptor) = value_class_descriptor(&fragment).map(str::to_owned) else {
            return Ok(());
        };

        self.attach_pending_fragment_to_active_host(&fragment);

        for (name, proto) in [
            (
                "onCreate",
                crate::dex::DexProto {
                    shorty: "VL".to_owned(),
                    return_type: "V".to_owned(),
                    parameters: vec!["Landroid/os/Bundle;".to_owned()],
                },
            ),
            (
                "onResume",
                crate::dex::DexProto {
                    shorty: "V".to_owned(),
                    return_type: "V".to_owned(),
                    parameters: Vec::new(),
                },
            ),
        ] {
            let method = DexMethodId {
                class_descriptor: class_descriptor.clone(),
                name: name.to_owned(),
                proto,
            };
            let Some(resolved) =
                self.resolve_exact_method_in_class_hierarchy(&class_descriptor, &method)?
            else {
                continue;
            };
            let arguments = if name == "onCreate" {
                vec![fragment.clone(), DexValue::Null]
            } else {
                vec![fragment.clone()]
            };
            let result = self.execute_method(None, &resolved, Some(&arguments), depth + 1)?;
            match result {
                DexExecutionResult::Void => {}
                DexExecutionResult::Parked(execution) => {
                    self.discard_parked_execution(&execution);
                    return Err(WinedroidError::new(format!(
                        "Fragment lifecycle method parked without a guest-thread scheduler\nclass: {class_descriptor}\nmethod: {name}"
                    )));
                }
                result => {
                    return Err(WinedroidError::new(format!(
                        "Fragment lifecycle method did not complete normally\nclass: {class_descriptor}\nmethod: {name}\nresult: {result}"
                    )));
                }
            }
        }

        Ok(())
    }

    fn attach_pending_fragment_to_active_host(&self, fragment: &DexValue) {
        // cite: androidx FragmentStateManager.java#attach
        // cite: androidx Fragment.java#performAttach
        let Some(host) = self.active_activity_fragment_host() else {
            return;
        };

        if self
            .read_stored_instance_field(fragment, &fragment_host_field())
            .is_none()
        {
            self.write_stored_instance_field(fragment, &fragment_host_field(), host.clone());
        }

        if self
            .read_stored_instance_field(fragment, &fragment_manager_field())
            .is_none()
        {
            if let Some(manager) =
                self.read_stored_instance_field(&host, &host_callback_fragment_manager_field())
            {
                self.write_stored_instance_field(fragment, &fragment_manager_field(), manager);
            }
        }

        // cite: androidx FragmentManager.java#attachController
        if let Some(child_manager) =
            self.read_stored_instance_field(fragment, &fragment_child_manager_field())
        {
            if dex_value_is_object_like(&child_manager)
                && self
                    .read_stored_instance_field(&child_manager, &fragment_manager_host_field())
                    .is_none()
            {
                self.write_stored_instance_field(
                    &child_manager,
                    &fragment_manager_host_field(),
                    host,
                );
            }
        }
    }

    fn active_activity_fragment_host(&self) -> Option<DexValue> {
        let activity = self.active_activity_receiver()?;
        let controller =
            self.read_stored_instance_field(&activity, &activity_fragment_controller_field())?;
        let host = self.read_stored_instance_field(&controller, &controller_host_field())?;
        if !dex_value_is_object_like(&host) {
            return None;
        }

        Some(host)
    }
}

fn fragment_host_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/Fragment;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentHostCallback;".to_owned(),
        name: "mHost".to_owned(),
    }
}

fn fragment_manager_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/Fragment;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentManager;".to_owned(),
        name: "mFragmentManager".to_owned(),
    }
}

fn activity_fragment_controller_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/FragmentActivity;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentController;".to_owned(),
        name: "mFragments".to_owned(),
    }
}

fn controller_host_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/FragmentController;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentHostCallback;".to_owned(),
        name: "mHost".to_owned(),
    }
}

fn host_callback_fragment_manager_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/FragmentHostCallback;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentManager;".to_owned(),
        name: "mFragmentManager".to_owned(),
    }
}

fn fragment_child_manager_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/Fragment;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentManager;".to_owned(),
        name: "mChildFragmentManager".to_owned(),
    }
}

fn fragment_manager_host_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Landroidx/fragment/app/FragmentManager;".to_owned(),
        type_descriptor: "Landroidx/fragment/app/FragmentHostCallback;".to_owned(),
        name: "mHost".to_owned(),
    }
}
