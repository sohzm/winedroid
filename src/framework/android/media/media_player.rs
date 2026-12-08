use crate::audio::{shared_audio_engine, ProbedAudioStream};
use crate::dex::{DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::state::{MediaPlayerEntry, STREAM_MUSIC};
use crate::framework::vm::FrameworkVm;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
    ACC_STATIC,
};

use super::{
    dex_value_as_f32, probe_stream_from_slice, resolve_asset_fd_slice,
    resolve_file_descriptor_slice, resolve_path_slice, resolve_raw_resource_slice,
    throw_io_exception, unpack_two_longs,
};

// cite: frameworks-base MediaPlayer.java#MediaPlayer, OnCompletionListener, OnPreparedListener, OnErrorListener
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/media/MediaPlayer$OnCompletionListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/MediaPlayer$OnPreparedListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/MediaPlayer$OnErrorListener;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/media/MediaPlayer;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base MediaPlayer.java#MediaPlayer
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: media_player_init,
            },
            // cite: frameworks-base MediaPlayer.java#create
            MethodSpec {
                name: "create",
                proto: "(Landroid/content/Context;I)Landroid/media/MediaPlayer;",
                handler: media_player_create_res,
            },
            // cite: frameworks-base MediaPlayer.java#create
            MethodSpec {
                name: "create",
                proto: "(Landroid/content/Context;Landroid/net/Uri;)Landroid/media/MediaPlayer;",
                handler: media_player_create_uri,
            },
            // cite: frameworks-base MediaPlayer.java#setDataSource
            MethodSpec {
                name: "setDataSource",
                proto: "(Ljava/io/FileDescriptor;)V",
                handler: media_player_set_data_source_fd,
            },
            // cite: frameworks-base MediaPlayer.java#setDataSource
            MethodSpec {
                name: "setDataSource",
                proto: "(Ljava/io/FileDescriptor;JJ)V",
                handler: media_player_set_data_source_fd_range,
            },
            // cite: frameworks-base MediaPlayer.java#setDataSource
            MethodSpec {
                name: "setDataSource",
                proto: "(Landroid/content/res/AssetFileDescriptor;)V",
                handler: media_player_set_data_source_afd,
            },
            // cite: frameworks-base MediaPlayer.java#setDataSource
            MethodSpec {
                name: "setDataSource",
                proto: "(Ljava/lang/String;)V",
                handler: media_player_set_data_source_path,
            },
            // cite: frameworks-base MediaPlayer.java#setDataSource
            MethodSpec {
                name: "setDataSource",
                proto: "(Landroid/content/Context;Landroid/net/Uri;)V",
                handler: media_player_set_data_source_uri,
            },
            // cite: frameworks-base MediaPlayer.java#prepare
            MethodSpec {
                name: "prepare",
                proto: "()V",
                handler: media_player_prepare,
            },
            // cite: frameworks-base MediaPlayer.java#prepareAsync
            MethodSpec {
                name: "prepareAsync",
                proto: "()V",
                handler: media_player_prepare_async,
            },
            // cite: frameworks-base MediaPlayer.java#start
            MethodSpec {
                name: "start",
                proto: "()V",
                handler: media_player_start,
            },
            // cite: frameworks-base MediaPlayer.java#pause
            MethodSpec {
                name: "pause",
                proto: "()V",
                handler: media_player_pause,
            },
            // cite: frameworks-base MediaPlayer.java#stop
            MethodSpec {
                name: "stop",
                proto: "()V",
                handler: media_player_stop,
            },
            // cite: frameworks-base MediaPlayer.java#reset
            MethodSpec {
                name: "reset",
                proto: "()V",
                handler: media_player_reset,
            },
            // cite: frameworks-base MediaPlayer.java#release
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: media_player_release,
            },
            // cite: frameworks-base MediaPlayer.java#setLooping
            MethodSpec {
                name: "setLooping",
                proto: "(Z)V",
                handler: media_player_set_looping,
            },
            // cite: frameworks-base MediaPlayer.java#setNextMediaPlayer
            MethodSpec {
                name: "setNextMediaPlayer",
                proto: "(Landroid/media/MediaPlayer;)V",
                handler: media_player_set_next,
            },
            // cite: frameworks-base MediaPlayer.java#isLooping
            MethodSpec {
                name: "isLooping",
                proto: "()Z",
                handler: media_player_is_looping,
            },
            // cite: frameworks-base MediaPlayer.java#isPlaying
            MethodSpec {
                name: "isPlaying",
                proto: "()Z",
                handler: media_player_is_playing,
            },
            // cite: frameworks-base MediaPlayer.java#setVolume
            MethodSpec {
                name: "setVolume",
                proto: "(FF)V",
                handler: media_player_set_volume,
            },
            // cite: frameworks-base MediaPlayer.java#seekTo
            MethodSpec {
                name: "seekTo",
                proto: "(I)V",
                handler: media_player_seek_to,
            },
            // cite: frameworks-base MediaPlayer.java#getCurrentPosition
            MethodSpec {
                name: "getCurrentPosition",
                proto: "()I",
                handler: media_player_get_position,
            },
            // cite: frameworks-base MediaPlayer.java#getDuration
            MethodSpec {
                name: "getDuration",
                proto: "()I",
                handler: media_player_get_duration,
            },
            // cite: frameworks-base MediaPlayer.java#setAudioStreamType
            MethodSpec {
                name: "setAudioStreamType",
                proto: "(I)V",
                handler: media_player_set_audio_stream_type,
            },
            // cite: frameworks-base MediaPlayer.java#setAudioAttributes
            MethodSpec {
                name: "setAudioAttributes",
                proto: "(Landroid/media/AudioAttributes;)V",
                handler: media_player_set_audio_attributes,
            },
            // cite: frameworks-base MediaPlayer.java#setOnCompletionListener
            MethodSpec {
                name: "setOnCompletionListener",
                proto: "(Landroid/media/MediaPlayer$OnCompletionListener;)V",
                handler: media_player_set_on_completion_listener,
            },
            // cite: frameworks-base MediaPlayer.java#setOnPreparedListener
            MethodSpec {
                name: "setOnPreparedListener",
                proto: "(Landroid/media/MediaPlayer$OnPreparedListener;)V",
                handler: media_player_set_on_prepared_listener,
            },
            // cite: frameworks-base MediaPlayer.java#setOnErrorListener
            MethodSpec {
                name: "setOnErrorListener",
                proto: "(Landroid/media/MediaPlayer$OnErrorListener;)V",
                handler: media_player_set_on_error_listener,
            },
        ],
    },
];

fn media_player_set_next(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#OnCompletionListener
pub(crate) fn pump_media_player_completions(vm: &dyn FrameworkVm, depth: usize) -> Result<usize> {
    if vm.framework().audio.borrow().media_players.is_empty() {
        return Ok(0);
    }
    let pending: Vec<(DexValue, DexValue)> = {
        let mut audio = vm.framework().audio.borrow_mut();
        let engine = shared_audio_engine();
        let mut out = Vec::new();
        for entry in audio.media_players.values_mut() {
            let Some(voice_id) = entry.voice_id else {
                continue;
            };
            if engine.take_completed(voice_id) {
                entry.playing = false;
                if let (Some(listener), Some(receiver)) =
                    (entry.on_completion_listener.clone(), entry.receiver.clone())
                {
                    out.push((listener, receiver));
                }
            }
        }
        out
    };

    let count = pending.len();
    for (listener, receiver) in pending {
        dispatch_on_completion(vm, listener, receiver, depth)?;
    }
    Ok(count)
}

fn dispatch_on_completion(
    vm: &dyn FrameworkVm,
    listener: DexValue,
    receiver: DexValue,
    depth: usize,
) -> Result<()> {
    let Some(listener_class) =
        crate::framework::helpers::value_class_descriptor(&listener).map(str::to_owned)
    else {
        return Ok(());
    };
    let method = DexMethodId {
        class_descriptor: listener_class.clone(),
        name: "onCompletion".to_owned(),
        proto: DexProto {
            shorty: "VL".to_owned(),
            return_type: "V".to_owned(),
            parameters: vec!["Landroid/media/MediaPlayer;".to_owned()],
        },
    };
    if let Some(resolved) = vm.resolve_exact_method_in_class_hierarchy(&listener_class, &method)? {
        let args = [listener, receiver];
        let _ = vm.execute_method(None, &resolved, Some(&args), depth + 1)?;
    }
    Ok(())
}

fn set_player_stream(
    call: &mut FrameworkCall<'_>,
    receiver: &DexValue,
    stream: Option<ProbedAudioStream>,
) {
    let key = call.value_identity_key(receiver);
    let mut audio = call.audio_mut();
    let entry = audio.media_players.entry(key).or_default();
    entry.receiver = Some(receiver.clone());
    if let Some(old_voice) = entry.voice_id.take() {
        shared_audio_engine().remove_voice(old_voice);
    }
    entry.stream = stream;
    entry.playing = false;
    entry.position_ms = 0;
}

fn ensure_player_voice(entry: &mut MediaPlayerEntry, start_playing: bool) {
    if let Some(voice_id) = entry.voice_id {
        let engine = shared_audio_engine();
        engine.set_voice_stream_type(voice_id, entry.stream_type);
        engine.set_loop(voice_id, if entry.looping { -1 } else { 0 });
        engine.set_volume(voice_id, entry.left_volume, entry.right_volume);
        if start_playing {
            crate::trace::event(
                "audio",
                format!(
                    "MediaPlayer.start voice_id={voice_id} looping={} vol=({:.2},{:.2})",
                    entry.looping, entry.left_volume, entry.right_volume
                ),
            );
            engine.set_playing(voice_id, true);
        }
        return;
    }
    let Some(probed) = entry.stream.clone() else {
        return;
    };
    crate::trace::event(
        "audio",
        format!(
            "MediaPlayer stream rate={}Hz ch={} duration={}ms looping={} playing={start_playing}",
            probed.sample_rate, probed.channels, probed.duration_ms, entry.looping
        ),
    );
    let Some(voice_id) = shared_audio_engine().spawn_media_stream(
        probed,
        entry.stream_type,
        entry.left_volume,
        entry.right_volume,
        entry.looping,
        start_playing,
    ) else {
        return;
    };
    if entry.position_ms > 0 {
        shared_audio_engine().seek_ms(voice_id, entry.position_ms);
    }
    entry.voice_id = Some(voice_id);
}

fn media_player_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let key = call.value_identity_key(&receiver);
    call.audio_mut().media_players.insert(
        key,
        MediaPlayerEntry {
            receiver: Some(receiver),
            ..MediaPlayerEntry::default()
        },
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#create
fn media_player_create_res(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Int(res_id)) = call.arg(1) else {
        return Ok(None);
    };
    let stream = resolve_raw_resource_slice(call, *res_id)?
        .and_then(|(slice, hint)| probe_stream_from_slice(slice, hint.as_deref()).ok());
    let Some(stream) = stream else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let player = call.alloc_object("Landroid/media/MediaPlayer;");
    set_player_stream(call, &player, Some(stream));
    let key = call.value_identity_key(&player);
    if let Some(entry) = call.audio_mut().media_players.get_mut(&key) {
        ensure_player_voice(entry, false);
    }
    Ok(Some(DexExecutionResult::Value(player)))
}

// cite: frameworks-base MediaPlayer.java#create
fn media_player_create_uri(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let stream = call
        .arg(1)
        .and_then(|uri| resolve_uri_stream(call, uri).ok());
    let Some(stream) = stream else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let player = call.alloc_object("Landroid/media/MediaPlayer;");
    set_player_stream(call, &player, Some(stream));
    let key = call.value_identity_key(&player);
    if let Some(entry) = call.audio_mut().media_players.get_mut(&key) {
        ensure_player_voice(entry, false);
    }
    Ok(Some(DexExecutionResult::Value(player)))
}

fn resolve_uri_stream(
    call: &FrameworkCall<'_>,
    uri: &DexValue,
) -> std::result::Result<ProbedAudioStream, String> {
    let text = call
        .vm()
        .string_text(uri)
        .ok_or_else(|| "invalid audio uri".to_owned())?;
    let path = text.strip_prefix("file://").unwrap_or(&text);
    let (slice, hint) =
        resolve_path_slice(call, path).ok_or_else(|| format!("audio source not found: {path}"))?;
    probe_stream_from_slice(slice, hint.as_deref()).map_err(|err| err.to_string())
}

// cite: frameworks-base MediaPlayer.java#setDataSource
fn media_player_set_data_source_fd(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, fd_arg]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let Some((slice, hint)) = resolve_file_descriptor_slice(call, fd_arg, 0, -1) else {
        return Ok(Some(throw_io_exception(call, "invalid FileDescriptor")));
    };
    match probe_stream_from_slice(slice, hint.as_deref()) {
        Ok(stream) => {
            set_player_stream(call, &receiver, Some(stream));
            Ok(Some(DexExecutionResult::Void))
        }
        Err(err) => Ok(Some(throw_io_exception(call, &err.to_string()))),
    }
}

// cite: frameworks-base MediaPlayer.java#setDataSource
fn media_player_set_data_source_fd_range(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let Some((receiver, rest)) = args.split_first() else {
        return Ok(None);
    };
    let Some((fd_arg, long_args)) = rest.split_first() else {
        return Ok(None);
    };
    let Some((offset, length)) = unpack_two_longs(long_args) else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let Some((slice, hint)) = resolve_file_descriptor_slice(call, fd_arg, offset, length) else {
        return Ok(Some(throw_io_exception(call, "invalid FileDescriptor")));
    };
    match probe_stream_from_slice(slice, hint.as_deref()) {
        Ok(stream) => {
            set_player_stream(call, &receiver, Some(stream));
            Ok(Some(DexExecutionResult::Void))
        }
        Err(err) => Ok(Some(throw_io_exception(call, &err.to_string()))),
    }
}

// cite: frameworks-base MediaPlayer.java#setDataSource
fn media_player_set_data_source_afd(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, afd_arg]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let Some((slice, hint)) = resolve_asset_fd_slice(call, afd_arg) else {
        return Ok(Some(throw_io_exception(
            call,
            "invalid AssetFileDescriptor",
        )));
    };
    match probe_stream_from_slice(slice, hint.as_deref()) {
        Ok(stream) => {
            set_player_stream(call, &receiver, Some(stream));
            Ok(Some(DexExecutionResult::Void))
        }
        Err(err) => Ok(Some(throw_io_exception(call, &err.to_string()))),
    }
}

// cite: frameworks-base MediaPlayer.java#setDataSource
fn media_player_set_data_source_path(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, path_arg]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let Some(path) = call.vm().string_text(path_arg) else {
        return Ok(Some(throw_io_exception(call, "null data source path")));
    };
    let Some((slice, hint)) = resolve_path_slice(call, &path) else {
        return Ok(Some(throw_io_exception(
            call,
            &format!("data source not found: {path}"),
        )));
    };
    match probe_stream_from_slice(slice, hint.as_deref()) {
        Ok(stream) => {
            set_player_stream(call, &receiver, Some(stream));
            Ok(Some(DexExecutionResult::Void))
        }
        Err(err) => Ok(Some(throw_io_exception(call, &err.to_string()))),
    }
}

// cite: frameworks-base MediaPlayer.java#setDataSource
fn media_player_set_data_source_uri(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, _, uri_arg]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    match resolve_uri_stream(call, uri_arg) {
        Ok(stream) => {
            set_player_stream(call, &receiver, Some(stream));
            Ok(Some(DexExecutionResult::Void))
        }
        Err(err) => Ok(Some(throw_io_exception(call, &err))),
    }
}

// cite: frameworks-base MediaPlayer.java#prepare
fn media_player_prepare(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().media_players.get_mut(&key) {
        ensure_player_voice(entry, false);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#prepareAsync
fn media_player_prepare_async(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let key = call.value_identity_key(&receiver);
    let listener = {
        let mut audio = call.audio_mut();
        let entry = audio.media_players.entry(key).or_default();
        entry.receiver = Some(receiver.clone());
        ensure_player_voice(entry, false);
        entry.on_prepared_listener.clone()
    };
    if let Some(listener) = listener {
        if let Some(listener_class) = call.value_class_descriptor(&listener).map(str::to_owned) {
            let method = DexMethodId {
                class_descriptor: listener_class.clone(),
                name: "onPrepared".to_owned(),
                proto: DexProto {
                    shorty: "VL".to_owned(),
                    return_type: "V".to_owned(),
                    parameters: vec!["Landroid/media/MediaPlayer;".to_owned()],
                },
            };
            if let Some(resolved) = call
                .vm()
                .resolve_exact_method_in_class_hierarchy(&listener_class, &method)?
            {
                let args = [listener, receiver];
                let _ = call
                    .vm()
                    .execute_method(None, &resolved, Some(&args), call.depth() + 1)?;
            }
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#start
fn media_player_start(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let key = call.value_identity_key(&receiver);
    let mut audio = call.audio_mut();
    let entry = audio.media_players.entry(key).or_default();
    entry.receiver = Some(receiver);
    entry.playing = true;
    ensure_player_voice(entry, true);
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#pause
fn media_player_pause(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().media_players.get_mut(&key) {
        entry.playing = false;
        if let Some(voice_id) = entry.voice_id {
            entry.position_ms = shared_audio_engine().position_ms(voice_id);
            shared_audio_engine().set_playing(voice_id, false);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#stop
fn media_player_stop(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().media_players.get_mut(&key) {
        entry.playing = false;
        entry.position_ms = 0;
        if let Some(voice_id) = entry.voice_id {
            shared_audio_engine().set_playing(voice_id, false);
            shared_audio_engine().seek_ms(voice_id, 0);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#reset
fn media_player_reset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().media_players.get_mut(&key) {
        if let Some(voice_id) = entry.voice_id.take() {
            shared_audio_engine().remove_voice(voice_id);
        }
        entry.stream = None;
        entry.playing = false;
        entry.looping = false;
        entry.position_ms = 0;
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#release
fn media_player_release(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    if let Some(entry) = call.audio_mut().media_players.remove(&key) {
        if let Some(voice_id) = entry.voice_id {
            shared_audio_engine().remove_voice(voice_id);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#setLooping
fn media_player_set_looping(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(looping)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mut audio = call.audio_mut();
    let entry = audio.media_players.entry(key).or_default();
    entry.looping = *looping != 0;
    if let Some(voice_id) = entry.voice_id {
        shared_audio_engine().set_loop(voice_id, if entry.looping { -1 } else { 0 });
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#isLooping
fn media_player_is_looping(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let val = call
        .audio()
        .media_players
        .get(&key)
        .map(|e| i32::from(e.looping))
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(val)))
}

// cite: frameworks-base MediaPlayer.java#isPlaying, OnCompletionListener
fn media_player_is_playing(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let key = call.value_identity_key(&receiver);
    let (playing, completion_listener) = {
        let mut audio = call.audio_mut();
        match audio.media_players.get_mut(&key) {
            Some(entry) => {
                if let Some(voice_id) = entry.voice_id {
                    let engine = shared_audio_engine();
                    let active = engine.is_playing(voice_id);
                    let completed = engine.take_completed(voice_id);
                    if completed {
                        entry.playing = false;
                    }
                    let listener = if completed {
                        entry.on_completion_listener.clone()
                    } else {
                        None
                    };
                    (active, listener)
                } else {
                    (entry.playing, None)
                }
            }
            None => (false, None),
        }
    };
    if let Some(listener) = completion_listener {
        dispatch_on_completion(call.vm(), listener, receiver, call.depth())?;
    }
    Ok(Some(DexExecutionResult::Int(i32::from(playing))))
}

// cite: frameworks-base MediaPlayer.java#setVolume
fn media_player_set_volume(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, left_v, right_v]) = call.args() else {
        return Ok(None);
    };
    let left = dex_value_as_f32(left_v, 1.0);
    let right = dex_value_as_f32(right_v, 1.0);
    let key = call.value_identity_key(receiver);
    let mut audio = call.audio_mut();
    let entry = audio.media_players.entry(key).or_default();
    entry.left_volume = left.clamp(0.0, 1.0);
    entry.right_volume = right.clamp(0.0, 1.0);
    if let Some(voice_id) = entry.voice_id {
        shared_audio_engine().set_volume(voice_id, entry.left_volume, entry.right_volume);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#seekTo
fn media_player_seek_to(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(pos)]) = call.args() else {
        return Ok(None);
    };
    let pos_ms = (*pos).max(0) as u32;
    let key = call.value_identity_key(receiver);
    let mut audio = call.audio_mut();
    let entry = audio.media_players.entry(key).or_default();
    entry.position_ms = pos_ms;
    if let Some(voice_id) = entry.voice_id {
        shared_audio_engine().seek_ms(voice_id, pos_ms);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#getCurrentPosition
fn media_player_get_position(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let pos = match call.audio().media_players.get(&key) {
        Some(entry) => {
            if let Some(voice_id) = entry.voice_id {
                shared_audio_engine().position_ms(voice_id) as i32
            } else {
                entry.position_ms as i32
            }
        }
        None => 0,
    };
    Ok(Some(DexExecutionResult::Int(pos)))
}

// cite: frameworks-base MediaPlayer.java#getDuration
fn media_player_get_duration(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let duration = call
        .audio()
        .media_players
        .get(&key)
        .and_then(|e| e.stream.as_ref())
        .map(|s| s.duration_ms as i32)
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(duration)))
}

// cite: frameworks-base MediaPlayer.java#setAudioStreamType
fn media_player_set_audio_stream_type(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(stream_type)]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let mut audio = call.audio_mut();
    let entry = audio.media_players.entry(key).or_default();
    entry.stream_type = *stream_type;
    if let Some(voice_id) = entry.voice_id {
        shared_audio_engine().set_voice_stream_type(voice_id, *stream_type);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#setAudioAttributes
fn media_player_set_audio_attributes(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, attrs]) = call.args() else {
        return Ok(None);
    };
    let attrs_key = call.value_identity_key(attrs);
    let stream_type = call
        .audio()
        .attributes_streams
        .get(&attrs_key)
        .copied()
        .unwrap_or(STREAM_MUSIC);
    let key = call.value_identity_key(receiver);
    let mut audio = call.audio_mut();
    let entry = audio.media_players.entry(key).or_default();
    entry.stream_type = stream_type;
    if let Some(voice_id) = entry.voice_id {
        shared_audio_engine().set_voice_stream_type(voice_id, stream_type);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#setOnPreparedListener
fn media_player_set_on_prepared_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, listener]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let listener = if matches!(listener, DexValue::Null) {
        None
    } else {
        Some(listener.clone())
    };
    call.audio_mut()
        .media_players
        .entry(key)
        .or_default()
        .on_prepared_listener = listener;
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#setOnCompletionListener
fn media_player_set_on_completion_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, listener]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let listener = if matches!(listener, DexValue::Null) {
        None
    } else {
        Some(listener.clone())
    };
    call.audio_mut()
        .media_players
        .entry(key)
        .or_default()
        .on_completion_listener = listener;
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base MediaPlayer.java#setOnErrorListener
fn media_player_set_on_error_listener(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, listener]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let listener = if matches!(listener, DexValue::Null) {
        None
    } else {
        Some(listener.clone())
    };
    call.audio_mut()
        .media_players
        .entry(key)
        .or_default()
        .on_error_listener = listener;
    Ok(Some(DexExecutionResult::Void))
}
