use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

pub(crate) const ALL_CLASS_GROUPS: &[&'static [FrameworkClassSpec]] = &[CLASSES];

// cite: libcore SocketFactory.java#SocketFactory, getDefault
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
    descriptor: "Ljavax/net/SocketFactory;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_ABSTRACT,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "getDefault",
            proto: "()Ljavax/net/SocketFactory;",
            handler: get_default,
        },
        // cite: libcore SocketFactory.java#createSocket
        MethodSpec {
            name: "createSocket",
            proto: "()Ljava/net/Socket;",
            handler: create_socket,
        },
        MethodSpec {
            name: "createSocket",
            proto: "(Ljava/lang/String;I)Ljava/net/Socket;",
            handler: create_socket,
        },
        MethodSpec {
            name: "createSocket",
            proto: "(Ljava/lang/String;ILjava/net/InetAddress;I)Ljava/net/Socket;",
            handler: create_socket,
        },
        MethodSpec {
            name: "createSocket",
            proto: "(Ljava/net/InetAddress;I)Ljava/net/Socket;",
            handler: create_socket,
        },
        MethodSpec {
            name: "createSocket",
            proto: "(Ljava/net/InetAddress;ILjava/net/InetAddress;I)Ljava/net/Socket;",
            handler: create_socket,
        },
    ],
},
    // cite: libcore TrustManagerFactory.java#TrustManagerFactory, getDefaultAlgorithm
    FrameworkClassSpec {
        descriptor: "Ljavax/net/ssl/TrustManagerFactory;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getDefaultAlgorithm",
                proto: "()Ljava/lang/String;",
                handler: trust_manager_factory_default_algorithm,
            },
            MethodSpec {
                name: "getInstance",
                proto: "(Ljava/lang/String;)Ljavax/net/ssl/TrustManagerFactory;",
                handler: trust_manager_factory_instance,
            },
            MethodSpec {
                name: "getInstance",
                proto: "(Ljava/lang/String;Ljava/security/Provider;)Ljavax/net/ssl/TrustManagerFactory;",
                handler: trust_manager_factory_instance,
            },
            MethodSpec {
                name: "getAlgorithm",
                proto: "()Ljava/lang/String;",
                handler: trust_manager_factory_default_algorithm,
            },
            MethodSpec {
                name: "init",
                proto: "(Ljava/security/KeyStore;)V",
                handler: trust_manager_factory_init,
            },
            MethodSpec {
                name: "init",
                proto: "(Ljava/security/KeyStore;[C)V",
                handler: trust_manager_factory_init,
            },
            MethodSpec {
                name: "init",
                proto: "(Ljavax/net/ssl/ManagerFactoryParameters;)V",
                handler: trust_manager_factory_init,
            },
            MethodSpec {
                name: "getTrustManagers",
                proto: "()[Ljavax/net/ssl/TrustManager;",
                handler: trust_manager_factory_managers,
            },
        ],
    },
    // cite: libcore SSLContext.java#SSLContext, getInstance
    FrameworkClassSpec {
        descriptor: "Ljavax/net/ssl/SSLContext;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getInstance",
                proto: "(Ljava/lang/String;)Ljavax/net/ssl/SSLContext;",
                handler: ssl_context_instance,
            },
            MethodSpec {
                name: "getInstance",
                proto: "(Ljava/lang/String;Ljava/security/Provider;)Ljavax/net/ssl/SSLContext;",
                handler: ssl_context_instance,
            },
            MethodSpec {
                name: "getInstance",
                proto: "(Ljava/lang/String;Ljava/lang/String;)Ljavax/net/ssl/SSLContext;",
                handler: ssl_context_instance,
            },
            MethodSpec {
                name: "getDefault",
                proto: "()Ljavax/net/ssl/SSLContext;",
                handler: ssl_context_instance,
            },
            MethodSpec {
                name: "init",
                proto: "([Ljavax/net/ssl/KeyManager;[Ljavax/net/ssl/TrustManager;Ljava/security/SecureRandom;)V",
                handler: ssl_context_init,
            },
            MethodSpec {
                name: "getSocketFactory",
                proto: "()Ljavax/net/ssl/SSLSocketFactory;",
                handler: ssl_context_socket_factory,
            },
            MethodSpec {
                name: "getServerSocketFactory",
                proto: "()Ljavax/net/ssl/SSLServerSocketFactory;",
                handler: ssl_context_socket_factory,
            },
            MethodSpec {
                name: "getProtocol",
                proto: "()Ljava/lang/String;",
                handler: ssl_context_protocol,
            },
            MethodSpec {
                name: "getProvider",
                proto: "()Ljava/security/Provider;",
                handler: ssl_context_provider,
            },
            MethodSpec {
                name: "setDefault",
                proto: "(Ljavax/net/ssl/SSLContext;)V",
                handler: ssl_context_init,
            },
        ],
    },
    // cite: libcore SSLSocketFactory.java#SSLSocketFactory, getDefault
    FrameworkClassSpec {
        descriptor: "Ljavax/net/ssl/SSLSocketFactory;",
        superclass: Some("Ljavax/net/SocketFactory;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getDefault",
                proto: "()Ljavax/net/ssl/SSLSocketFactory;",
                handler: ssl_socket_factory_default,
            },
            MethodSpec {
                name: "getDefaultCipherSuites",
                proto: "()[Ljava/lang/String;",
                handler: ssl_socket_factory_strings,
            },
            MethodSpec {
                name: "getSupportedCipherSuites",
                proto: "()[Ljava/lang/String;",
                handler: ssl_socket_factory_strings,
            },
        ],
    },
    // cite: libcore TrustManager.java#TrustManager
    FrameworkClassSpec {
        descriptor: "Ljavax/net/ssl/TrustManager;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    // cite: libcore X509TrustManager.java#X509TrustManager
    FrameworkClassSpec {
        descriptor: "Ljavax/net/ssl/X509TrustManager;",
        superclass: None,
        interfaces: &["Ljavax/net/ssl/TrustManager;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "checkClientTrusted",
                proto: "([Ljava/security/cert/X509Certificate;Ljava/lang/String;)V",
                handler: trust_manager_check,
            },
            MethodSpec {
                name: "checkServerTrusted",
                proto: "([Ljava/security/cert/X509Certificate;Ljava/lang/String;)V",
                handler: trust_manager_check,
            },
            MethodSpec {
                name: "getAcceptedIssuers",
                proto: "()[Ljava/security/cert/X509Certificate;",
                handler: trust_manager_accepted_issuers,
            },
        ],
    },
];

fn get_default(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljavax/net/SocketFactory;:default"),
    ))))
}

fn create_socket(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/net/Socket;:unconnected"),
    ))))
}

// cite: libcore TrustManagerFactory.java#getDefaultAlgorithm
fn trust_manager_factory_default_algorithm(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        "PKIX",
    )))))
}

fn trust_manager_factory_instance(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljavax/net/ssl/TrustManagerFactory;:default"),
    ))))
}

fn trust_manager_factory_init(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore TrustManagerFactory.java#getTrustManagers
fn trust_manager_factory_managers(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(call.alloc_filled_array(
        "[Ljavax/net/ssl/TrustManager;",
        vec![DexValue::Reference(Rc::from(
            "Ljavax/net/ssl/X509TrustManager;:platform",
        ))],
    ))))
}

fn trust_manager_check(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn trust_manager_accepted_issuers(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(call.alloc_filled_array(
        "[Ljava/security/cert/X509Certificate;",
        Vec::new(),
    ))))
}

fn ssl_context_instance(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljavax/net/ssl/SSLContext;:TLS"),
    ))))
}

fn ssl_context_init(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn ssl_context_socket_factory(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljavax/net/ssl/SSLSocketFactory;:default"),
    ))))
}

fn ssl_context_protocol(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        "TLS",
    )))))
}

fn ssl_context_provider(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn ssl_socket_factory_default(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljavax/net/ssl/SSLSocketFactory;:default"),
    ))))
}

fn ssl_socket_factory_strings(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.alloc_filled_array("[Ljava/lang/String;", Vec::new()),
    )))
}
