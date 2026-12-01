use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_INTERFACE, ACC_PUBLIC};

// cite: frameworks-base AttributeSet.java#AttributeSet
// cite: frameworks-base Xml.java#Xml
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/util/AttributeSet;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/util/Xml;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Xml.java#newPullParser
            MethodSpec {
                name: "newPullParser",
                proto: "()Lorg/xmlpull/v1/XmlPullParser;",
                handler: new_pull_parser,
            },
            // cite: frameworks-base Xml.java#asAttributeSet
            MethodSpec {
                name: "asAttributeSet",
                proto: "(Lorg/xmlpull/v1/XmlPullParser;)Landroid/util/AttributeSet;",
                handler: as_attribute_set,
            },
            // cite: frameworks-base Xml.java#parse
            MethodSpec {
                name: "parse",
                proto: "(Ljava/io/InputStream;Landroid/util/Xml$Encoding;Lorg/xml/sax/ContentHandler;)V",
                handler: parse,
            },
        ],
    },
];

fn new_pull_parser(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().xml_new_pull_parser(),
    )))
}

fn as_attribute_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    match &args[0] {
        DexValue::Object(_) | DexValue::Reference(_) => {
            Ok(Some(DexExecutionResult::Value(args[0].clone())))
        }
        _ => Ok(None),
    }
}

fn parse(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    call.vm().sax_parse(invocation, call.depth())?;
    Ok(Some(DexExecutionResult::Void))
}
