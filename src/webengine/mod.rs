#[cfg(not(target_family = "wasm"))]
mod unix;

#[cfg(not(target_family = "wasm"))]
pub(crate) use unix::{send_command, try_recv_event};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WebEngineEvent {
    Started {
        view: u32,
        url: String,
    },
    Url {
        view: u32,
        url: String,
    },
    Title {
        view: u32,
        title: String,
    },
    Progress {
        view: u32,
        progress: i32,
    },
    Finished {
        view: u32,
        url: String,
    },
    Failed {
        view: u32,
        code: i32,
        message: String,
        url: String,
    },
    Frame {
        view: u32,
        width: u32,
        height: u32,
        png: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WebEngineCommand {
    LoadUrl {
        view: u32,
        url: String,
    },
    LoadData {
        view: u32,
        base: String,
        data: String,
        mime: String,
        encoding: String,
        history: String,
    },
    Reload {
        view: u32,
    },
    Stop {
        view: u32,
    },
    Back {
        view: u32,
    },
    Forward {
        view: u32,
    },
    Resize {
        view: u32,
        width: u32,
        height: u32,
    },
    Destroy {
        view: u32,
    },
}

#[cfg(target_family = "wasm")]
pub(crate) fn send_command(_command: &WebEngineCommand) -> bool {
    false
}

#[cfg(target_family = "wasm")]
pub(crate) fn try_recv_event() -> Option<WebEngineEvent> {
    None
}
