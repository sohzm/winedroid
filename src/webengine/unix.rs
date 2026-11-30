use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Mutex, MutexGuard, OnceLock};

use super::{WebEngineCommand, WebEngineEvent};

struct EngineClient {
    stdin: ChildStdin,
    _child: Child,
    events: Receiver<WebEngineEvent>,
    dead: bool,
}

fn client_slot() -> MutexGuard<'static, Option<EngineClient>> {
    static CLIENT: OnceLock<Mutex<Option<EngineClient>>> = OnceLock::new();
    CLIENT
        .get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn helper_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("WINEDROID_WEBENGINE") {
        return Some(PathBuf::from(path));
    }
    let executable = std::env::current_exe().ok()?;
    let candidate = executable.parent()?.join("winedroid-webengine");
    candidate.is_file().then_some(candidate)
}

fn free_display() -> u32 {
    (90..=140)
        .find(|number| !Path::new(&format!("/tmp/.X11-unix/X{number}")).exists())
        .unwrap_or(90)
}

fn start_client() -> Option<EngineClient> {
    let path = helper_path()?;
    let display = free_display();
    let mut child = Command::new(&path)
        .arg("--display")
        .arg(format!(":{display}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .ok()?;
    let Some(stdin) = child.stdin.take() else {
        let _ = child.kill();
        return None;
    };
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        return None;
    };
    let (sender, events) = mpsc::channel();
    spawn_reader(stdout, sender);
    Some(EngineClient {
        stdin,
        _child: child,
        events,
        dead: false,
    })
}

fn spawn_reader(stdout: ChildStdout, sender: Sender<WebEngineEvent>) {
    let _ = std::thread::Builder::new()
        .name("webengine-events".to_owned())
        .spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut header = Vec::new();
                match reader.read_until(b'\n', &mut header) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                if header.last() == Some(&b'\n') {
                    header.pop();
                }
                let text = String::from_utf8_lossy(&header);
                let mut parts = text.split(' ');
                if parts.next() != Some("EVT") {
                    continue;
                }
                let Some(name) = parts.next() else {
                    continue;
                };
                let Some(view) = parts.next().and_then(|value| value.parse::<u32>().ok()) else {
                    continue;
                };
                let Some(argc) = parts.next().and_then(|value| value.parse::<usize>().ok()) else {
                    continue;
                };
                let mut args: Vec<Vec<u8>> = Vec::with_capacity(argc);
                let mut complete = true;
                for _ in 0..argc {
                    let Some(length) = parts.next().and_then(|value| value.parse::<usize>().ok())
                    else {
                        complete = false;
                        break;
                    };
                    let mut payload = vec![0u8; length];
                    if reader.read_exact(&mut payload).is_err() {
                        complete = false;
                        break;
                    }
                    args.push(payload);
                }
                if !complete {
                    break;
                }
                let Some(event) = decode_event(name, view, args) else {
                    continue;
                };
                if sender.send(event).is_err() {
                    break;
                }
            }
        });
}

fn decode_event(name: &str, view: u32, args: Vec<Vec<u8>>) -> Option<WebEngineEvent> {
    let text = |index: usize| {
        String::from_utf8_lossy(args.get(index).map(Vec::as_slice).unwrap_or_default()).into_owned()
    };
    let number = |index: usize| text(index).parse::<i64>().unwrap_or(0);
    let event = match name {
        "started" => WebEngineEvent::Started { view, url: text(0) },
        "url" => WebEngineEvent::Url { view, url: text(0) },
        "title" => WebEngineEvent::Title {
            view,
            title: text(0),
        },
        "progress" => WebEngineEvent::Progress {
            view,
            progress: number(0).clamp(0, 100) as i32,
        },
        "finished" => WebEngineEvent::Finished { view, url: text(0) },
        "failed" => WebEngineEvent::Failed {
            view,
            code: number(0) as i32,
            message: text(1),
            url: text(2),
        },
        "frame" => WebEngineEvent::Frame {
            view,
            width: number(0).max(0) as u32,
            height: number(1).max(0) as u32,
            png: args.get(2).cloned().unwrap_or_default(),
        },
        _ => return None,
    };
    Some(event)
}

fn encode_command(command: &WebEngineCommand) -> (&'static str, u32, Vec<Vec<u8>>) {
    match command {
        WebEngineCommand::LoadUrl { view, url } => {
            ("load_url", *view, vec![url.clone().into_bytes()])
        }
        WebEngineCommand::LoadData {
            view,
            base,
            data,
            mime,
            encoding,
            history,
        } => (
            "load_data",
            *view,
            vec![
                base.clone().into_bytes(),
                data.clone().into_bytes(),
                mime.clone().into_bytes(),
                encoding.clone().into_bytes(),
                history.clone().into_bytes(),
            ],
        ),
        WebEngineCommand::Reload { view } => ("reload", *view, Vec::new()),
        WebEngineCommand::Stop { view } => ("stop", *view, Vec::new()),
        WebEngineCommand::Back { view } => ("back", *view, Vec::new()),
        WebEngineCommand::Forward { view } => ("forward", *view, Vec::new()),
        WebEngineCommand::Resize {
            view,
            width,
            height,
        } => (
            "resize",
            *view,
            vec![
                width.to_string().into_bytes(),
                height.to_string().into_bytes(),
            ],
        ),
        WebEngineCommand::Destroy { view } => ("destroy", *view, Vec::new()),
    }
}

pub(crate) fn send_command(command: &WebEngineCommand) -> bool {
    if cfg!(test) {
        return false;
    }
    let mut slot = client_slot();
    if slot.is_none() {
        *slot = start_client();
        if slot.is_none() {
            crate::missing::record(
                "webview web engine helper (winedroid-webengine)",
                "the WebView web engine helper is unavailable; page content cannot load\nbuild webengine/webkitgtk/Makefile and place winedroid-webengine next to the winedroid binary or set WINEDROID_WEBENGINE",
            );
        }
    }
    let Some(client) = slot.as_mut() else {
        return false;
    };
    if client.dead {
        return false;
    }

    let (name, view, args) = encode_command(command);
    let mut message = format!("CMD {name} {view} {}", args.len()).into_bytes();
    for arg in &args {
        message.push(b' ');
        message.extend_from_slice(arg.len().to_string().as_bytes());
    }
    message.push(b'\n');
    for arg in &args {
        message.extend_from_slice(arg);
    }

    if client
        .stdin
        .write_all(&message)
        .and_then(|()| client.stdin.flush())
        .is_err()
    {
        client.dead = true;
        return false;
    }
    true
}

pub(crate) fn try_recv_event() -> Option<WebEngineEvent> {
    let mut slot = client_slot();
    let client = slot.as_mut()?;
    match client.events.try_recv() {
        Ok(event) => Some(event),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            client.dead = true;
            None
        }
    }
}
