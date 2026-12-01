use std::collections::HashMap;

use crate::binary_xml::XmlEvent;
use crate::resource_table::ResourcePrimitive;

pub(crate) struct ResourcesState {
    pub(crate) themes: HashMap<String, RuntimeTheme>,
    pub(crate) typed_arrays: HashMap<String, RuntimeTypedArray>,
    pub(crate) xml_parsers: HashMap<String, XmlParserState>,
}

impl ResourcesState {
    pub(crate) fn new() -> Self {
        Self {
            themes: HashMap::new(),
            typed_arrays: HashMap::new(),
            xml_parsers: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RuntimeTheme {
    pub(crate) styles: Vec<RuntimeThemeStyle>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeThemeStyle {
    pub(crate) resource_id: u32,
    pub(crate) force: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RuntimeTypedArray {
    pub(crate) values: HashMap<i32, ResourcePrimitive>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct XmlParserState {
    pub(crate) resource_id: i32,
    pub(crate) events: Vec<XmlEvent>,
    pub(crate) position: XmlParserPosition,
    pub(crate) closed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum XmlParserPosition {
    StartDocument,
    Event(usize),
    EndDocument,
}
