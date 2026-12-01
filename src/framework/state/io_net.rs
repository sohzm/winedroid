use std::collections::HashMap;

pub(crate) struct IoNetState {
    pub(crate) input_stream_values: HashMap<String, InputStreamState>,
    pub(crate) sax_attributes: HashMap<String, Vec<(String, String)>>,
}

impl IoNetState {
    pub(crate) fn new() -> Self {
        Self {
            input_stream_values: HashMap::new(),
            sax_attributes: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InputStreamState {
    pub(crate) bytes: Vec<u8>,
    pub(crate) position: usize,
}
