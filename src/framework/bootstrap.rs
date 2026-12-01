use crate::framework::constants::{
    JAVA_ACC_ABSTRACT, JAVA_ACC_FINAL, JAVA_ACC_INTERFACE, JAVA_ACC_PUBLIC,
};
use crate::framework::{FrameworkNewInstanceKind, FrameworkRegistry};

pub(crate) fn bootstrap_method_return_descriptor(
    class_descriptor: &str,
    method_name: &str,
) -> Option<&'static str> {
    match (class_descriptor, method_name) {
        ("Ljava/lang/Class;", "getRecordComponents") => {
            Some("[Ljava/lang/reflect/RecordComponent;")
        }
        ("Ljava/lang/Class;", "isRecord") => Some("Z"),
        _ => None,
    }
}

// cite: art class_linker.cc#ClassLinker::FindClassInBaseDexClassLoader
pub(crate) fn is_bootstrap_class_descriptor(class_descriptor: &str) -> bool {
    class_descriptor == "Ljava/lang/Object;"
        || class_descriptor.starts_with('[')
        || (!class_descriptor.starts_with("Landroidx/")
            && !class_descriptor.starts_with("Lcom/google/")
            && FrameworkRegistry::global().is_framework_class(class_descriptor))
}

pub(crate) fn bootstrap_class_modifiers(class_descriptor: &str) -> u32 {
    if class_descriptor.starts_with('[') || is_primitive_descriptor(class_descriptor) {
        return JAVA_ACC_PUBLIC | JAVA_ACC_FINAL | JAVA_ACC_ABSTRACT;
    }

    if let Some(modifiers) = FrameworkRegistry::global().modifiers(class_descriptor) {
        return modifiers;
    }

    if is_bootstrap_interface_descriptor(class_descriptor) {
        return JAVA_ACC_PUBLIC | JAVA_ACC_INTERFACE | JAVA_ACC_ABSTRACT;
    }

    if matches!(
        bootstrap_new_instance_kind(class_descriptor),
        Some(BootstrapNewInstanceKind::Abstract)
    ) {
        return JAVA_ACC_PUBLIC | JAVA_ACC_ABSTRACT;
    }

    JAVA_ACC_PUBLIC
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BootstrapNewInstanceKind {
    Abstract,
    MissingZeroArgumentConstructor,
    PublicZeroArgumentConstructor,
}

impl From<FrameworkNewInstanceKind> for BootstrapNewInstanceKind {
    fn from(kind: FrameworkNewInstanceKind) -> Self {
        match kind {
            FrameworkNewInstanceKind::Abstract => Self::Abstract,
            FrameworkNewInstanceKind::MissingZeroArgumentConstructor => {
                Self::MissingZeroArgumentConstructor
            }
            FrameworkNewInstanceKind::PublicZeroArgumentConstructor => {
                Self::PublicZeroArgumentConstructor
            }
        }
    }
}

pub(crate) fn bootstrap_new_instance_kind(
    class_descriptor: &str,
) -> Option<BootstrapNewInstanceKind> {
    FrameworkRegistry::global()
        .new_instance_kind(class_descriptor)
        .map(Into::into)
}

pub(crate) fn bootstrap_superclass_descriptor(class_descriptor: &str) -> Option<&'static str> {
    if class_descriptor.starts_with('[') {
        return Some("Ljava/lang/Object;");
    }

    FrameworkRegistry::global()
        .class(class_descriptor)
        .and_then(|spec| spec.superclass)
}

pub(crate) fn bootstrap_direct_interface_descriptors(
    class_descriptor: &str,
) -> &'static [&'static str] {
    // cite: libcore Class.java#getInterfaces
    if class_descriptor.starts_with('[') {
        return &["Ljava/lang/Cloneable;", "Ljava/io/Serializable;"];
    }

    FrameworkRegistry::global()
        .direct_interfaces(class_descriptor)
        .unwrap_or(&[])
}

pub(crate) fn is_bootstrap_interface_descriptor(class_descriptor: &str) -> bool {
    FrameworkRegistry::global().is_interface(class_descriptor)
}

pub(crate) fn is_primitive_descriptor(class_descriptor: &str) -> bool {
    matches!(
        class_descriptor,
        "Z" | "B" | "C" | "S" | "I" | "J" | "F" | "D" | "V"
    )
}
