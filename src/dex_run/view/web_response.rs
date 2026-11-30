use std::rc::Rc;

use super::*;
use crate::dex_run::runtime::WebResourceResponseState;

impl DexProgram {
    fn response_this(invocation: &DexInvocation) -> Option<DexValue> {
        invocation.arguments.first().cloned()
    }

    fn response_with<R>(
        &self,
        this: &DexValue,
        f: impl FnOnce(&mut WebResourceResponseState) -> R,
    ) -> Option<R> {
        self.runtime
            .borrow_mut()
            .framework
            .view
            .web_resource_responses
            .get_value_mut(this)
            .map(f)
    }

    fn response_read<R>(
        &self,
        this: &DexValue,
        f: impl FnOnce(&WebResourceResponseState) -> R,
    ) -> Option<R> {
        self.runtime
            .borrow()
            .framework
            .view
            .web_resource_responses
            .get_value(this)
            .map(f)
    }

    // cite: frameworks-base WebResourceResponse.java#WebResourceResponse
    pub(crate) fn web_resource_response_init(
        &self,
        invocation: &DexInvocation,
        detailed: bool,
    ) -> Option<()> {
        let this = Self::response_this(invocation)?;
        let mut state = WebResourceResponseState {
            mime_type: Self::response_string(invocation, 1),
            encoding: Self::response_string(invocation, 2),
            ..Default::default()
        };
        if detailed {
            state.status_code = Self::response_int(invocation, 3)?;
            state.reason_phrase = Self::response_string(invocation, 4);
            state.response_headers = invocation.arguments.get(5).cloned();
            state.data = invocation.arguments.get(6).cloned();
        } else {
            state.data = invocation.arguments.get(3).cloned();
        }
        self.runtime
            .borrow_mut()
            .framework
            .view
            .web_resource_responses
            .insert_value(&this, state);
        Some(())
    }

    // cite: frameworks-base WebResourceResponse.java#setStatusCodeAndReasonPhrase
    pub(crate) fn web_resource_response_set_status(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        let this = Self::response_this(invocation)?;
        let status_code = Self::response_int(invocation, 1)?;
        let reason_phrase = Self::response_string(invocation, 2);
        self.response_with(&this, |state| {
            state.status_code = status_code;
            state.reason_phrase = reason_phrase;
        })
    }

    pub(crate) fn web_resource_response_set_mime_type(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        let this = Self::response_this(invocation)?;
        let value = Self::response_string(invocation, 1);
        self.response_with(&this, |state| state.mime_type = value)
    }

    pub(crate) fn web_resource_response_set_encoding(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        let this = Self::response_this(invocation)?;
        let value = Self::response_string(invocation, 1);
        self.response_with(&this, |state| state.encoding = value)
    }

    pub(crate) fn web_resource_response_set_headers(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        let this = Self::response_this(invocation)?;
        let value = invocation.arguments.get(1).cloned();
        self.response_with(&this, |state| state.response_headers = value)
    }

    pub(crate) fn web_resource_response_set_data(&self, invocation: &DexInvocation) -> Option<()> {
        let this = Self::response_this(invocation)?;
        let value = invocation.arguments.get(1).cloned();
        self.response_with(&this, |state| state.data = value)
    }

    pub(crate) fn web_resource_response_mime_type(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        let this = Self::response_this(invocation)?;
        self.response_read(&this, |state| option_string(state.mime_type.as_deref()))
    }

    pub(crate) fn web_resource_response_encoding(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        let this = Self::response_this(invocation)?;
        self.response_read(&this, |state| option_string(state.encoding.as_deref()))
    }

    pub(crate) fn web_resource_response_status_code(
        &self,
        invocation: &DexInvocation,
    ) -> Option<i32> {
        let this = Self::response_this(invocation)?;
        self.response_read(&this, |state| state.status_code)
    }

    pub(crate) fn web_resource_response_reason_phrase(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        let this = Self::response_this(invocation)?;
        self.response_read(&this, |state| option_string(state.reason_phrase.as_deref()))
    }

    pub(crate) fn web_resource_response_headers(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        let this = Self::response_this(invocation)?;
        self.response_read(&this, |state| {
            state.response_headers.clone().unwrap_or(DexValue::Null)
        })
    }

    pub(crate) fn web_resource_response_data(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        let this = Self::response_this(invocation)?;
        self.response_read(&this, |state| state.data.clone().unwrap_or(DexValue::Null))
    }

    fn response_string(invocation: &DexInvocation, index: usize) -> Option<String> {
        match invocation.arguments.get(index) {
            Some(DexValue::String(value)) => Some(value.to_string()),
            _ => None,
        }
    }

    fn response_int(invocation: &DexInvocation, index: usize) -> Option<i32> {
        match invocation.arguments.get(index) {
            Some(DexValue::Int(value)) => Some(*value),
            _ => None,
        }
    }
}

fn option_string(value: Option<&str>) -> DexValue {
    match value {
        Some(value) => DexValue::String(Rc::from(value)),
        None => DexValue::Null,
    }
}
