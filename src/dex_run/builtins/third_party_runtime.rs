use super::super::*;

impl DexProgram {
    pub(super) fn invoke_third_party_runtime_builtin(
        &self,
        method: &DexMethodId,
        invocation: Option<&DexInvocation>,
    ) -> Option<DexExecutionResult> {
        if method.matches_builtin_signature(
            "Lcom/google/firebase/analytics/FirebaseAnalytics;",
            "getInstance",
            "(Landroid/content/Context;)Lcom/google/firebase/analytics/FirebaseAnalytics;",
        ) {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Lcom/google/firebase/analytics/FirebaseAnalytics;.bootstrap"),
            )));
        }

        if method.matches_builtin_signature(
            "Lcom/google/android/gms/internal/measurement/w6;",
            "<init>",
            "(Lcom/google/android/gms/internal/measurement/j7;Ljava/lang/Boolean;)V",
        ) {
            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature(
            "Lcom/google/android/gms/internal/measurement/j7;",
            "a",
            "(Lcom/google/android/gms/internal/measurement/f7;)V",
        ) {
            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature("Lw8/b0;", "getCoroutineContext", "()La8/i;") {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("La8/i;.bootstrap"),
            )));
        }

        if method.matches_builtin_signature("Lw8/d0;", "z", "(Lw8/b0;La8/i;Lw8/c0;Lk8/e;I)Lw8/v1;")
        {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Lw8/v1;.bootstrap"),
            )));
        }

        if method.matches_builtin_signature("Lw8/d0;", "y", "(Lw8/b0;La8/i;Lw8/c0;Lk8/e;)Lw8/v1;") {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Lw8/v1;.bootstrap"),
            )));
        }

        if method.matches_builtin_signature(
            "Lm2/b;",
            "f",
            "(Landroid/content/pm/PackageManager;Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
        ) {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Landroid/content/pm/PackageInfo;.bootstrap"),
            )));
        }

        if method.matches_builtin_signature(
            "Ln/n0;",
            "setWindowCallback",
            "(Landroid/view/Window$Callback;)V",
        ) {
            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature(
            "Ln/n0;",
            "setWindowTitle",
            "(Ljava/lang/CharSequence;)V",
        ) {
            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature(
            "Landroidx/lifecycle/k;",
            "a",
            "()Landroidx/lifecycle/l;",
        ) {
            let invocation = invocation?;
            return legacy_r8_fields::lifecycle_event_target_state(&invocation.arguments)
                .map(DexExecutionResult::Value);
        }

        if method.matches_builtin_signature("Ld0/g;", "<init>", "(Lg/F;)V") {
            let invocation = invocation?;
            self.store_constructor_argument_in_field(
                invocation,
                "Ld0/g;",
                "a",
                "Ljava/lang/Object;",
            )?;
            return Some(DexExecutionResult::Void);
        }

        if method.matches_builtin_signature("Lt2/g;", "c", "()Lt2/g;") {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Lt2/g;.default"),
            )));
        }

        if method.matches_builtin_signature("Lt2/g;", "b", "(Ljava/lang/Class;)Ljava/lang/Object;")
        {
            let invocation = invocation?;
            if invocation.arguments.get(1)
                == Some(&DexValue::Reference(std::rc::Rc::from(
                    "Ljava/lang/Class;:La3/e;",
                )))
            {
                return Some(DexExecutionResult::Value(DexValue::Reference(
                    std::rc::Rc::from("La3/e;.bootstrap"),
                )));
            }
        }

        if method.matches_builtin_signature("Lo8/a;", "a", "()Ljava/util/Random;") {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Ljava/util/Random;.bootstrap"),
            )));
        }

        if method.matches_builtin_signature("LB1/a;", "a", "()Ljava/util/Random;") {
            return Some(DexExecutionResult::Value(DexValue::Reference(
                std::rc::Rc::from("Ljava/util/Random;.bootstrap"),
            )));
        }

        if method.class_descriptor == "Ls/e;" {
            if method.name == "iterator" && method.proto.descriptor_is("()Ljava/util/Iterator;") {
                return Some(DexExecutionResult::Value(
                    self.fw().set_iterator(invocation)?,
                ));
            }
            if method.name == "size" && method.proto.descriptor_is("()I") {
                return Some(DexExecutionResult::Int(self.fw().set_size(invocation)?));
            }
            if method.name == "isEmpty" && method.proto.descriptor_is("()Z") {
                return Some(DexExecutionResult::Int(i32::from(
                    self.fw().set_size(invocation)? == 0,
                )));
            }
            if method.name == "contains" && method.proto.descriptor_is("(Ljava/lang/Object;)Z") {
                return Some(DexExecutionResult::Int(
                    self.fw().list_contains(invocation?)?,
                ));
            }
            if method.name == "remove" && method.proto.descriptor_is("(Ljava/lang/Object;)Z") {
                return Some(DexExecutionResult::Int(
                    self.fw().remove_collection_value(invocation?)?,
                ));
            }
            if method.name == "clear" && method.proto.descriptor_is("()V") {
                self.fw().clear_list(invocation?)?;
                return Some(DexExecutionResult::Void);
            }
            if method.name == "add" && method.proto.descriptor_is("(Ljava/lang/Object;)Z") {
                return Some(DexExecutionResult::Int(
                    self.fw().add_set_value(invocation?)?,
                ));
            }
            if method.name == "addAll" && method.proto.descriptor_is("(Ljava/util/Collection;)Z") {
                return Some(DexExecutionResult::Int(
                    self.fw().java_add_all_set_values(invocation?, 0).ok()?,
                ));
            }
        }

        None
    }
}
