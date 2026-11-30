use crate::framework::{FrameworkClassSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC};

// cite: frameworks-base WebResourceRequest.java#WebResourceRequest
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/webkit/WebResourceRequest;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[],
}];
