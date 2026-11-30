use crate::framework::{FrameworkClassSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC};

// cite: frameworks-base WebResourceError.java#WebResourceError
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/webkit/WebResourceError;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[],
}];
