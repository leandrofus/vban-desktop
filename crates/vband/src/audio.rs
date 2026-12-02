//! PipeWire nodes. The process callbacks run on the realtime thread: they never
//! lock or allocate, and talk to the network threads only through ring buffers.

use pipewire as pw;
use pw::core::CoreRc;
use pw::properties::properties;
use pw::spa;
use pw::stream::{StreamFlags, StreamListener, StreamRc};
use vban_common::ReceiveMode;
use vban_proto::jitter::DriftReader;

/// Dropping this removes the node.
pub struct Node {
    // Field order matters: the listener must be dropped before the stream.
    _listener: Box<dyn std::any::Any>,
    _stream: StreamRc,
}

fn format_param(rate: u32, channels: u16) -> Result<Vec<u8>, pw::Error> {
    use spa::sys::*;
    let mut info = spa::param::audio::AudioInfoRaw::new();
    info.set_format(spa::param::audio::AudioFormat::F32LE);
    info.set_rate(rate);
    info.set_channels(channels as u32);
    let surround = [
        SPA_AUDIO_CHANNEL_FL,
        SPA_AUDIO_CHANNEL_FR,
        SPA_AUDIO_CHANNEL_FC,
        SPA_AUDIO_CHANNEL_LFE,
        SPA_AUDIO_CHANNEL_RL,
        SPA_AUDIO_CHANNEL_RR,
        SPA_AUDIO_CHANNEL_SL,
        SPA_AUDIO_CHANNEL_SR,
    ];
    let mut position = [0; spa::param::audio::MAX_CHANNELS];
    for (i, p) in position.iter_mut().take(channels as usize).enumerate() {
        *p = match channels {
            1 => SPA_AUDIO_CHANNEL_MONO,
            2 | 6 | 8 => surround[i],
            _ => SPA_AUDIO_CHANNEL_AUX0 + i as u32,
        };
    }
    info.set_position(position);
    let object = spa::pod::Value::Object(spa::pod::Object {
        type_: SPA_TYPE_OBJECT_Format,
        id: SPA_PARAM_EnumFormat,
        properties: info.into(),
    });
    spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &object)
        .map(|r| r.0.into_inner())
        .map_err(|_| pw::Error::CreationFailed)
}

fn connect(
    stream: &StreamRc,
    direction: spa::utils::Direction,
    autoconnect: bool,
    rate: u32,
    channels: u16,
) -> Result<(), pw::Error> {
    let bytes = format_param(rate, channels)?;
    let mut params = [spa::pod::Pod::from_bytes(&bytes).ok_or(pw::Error::CreationFailed)?];
    let mut flags = StreamFlags::MAP_BUFFERS | StreamFlags::RT_PROCESS;
    if autoconnect {
        flags |= StreamFlags::AUTOCONNECT;
    }
    stream.connect(direction, None, flags, &mut params)
}

fn node_name(kind: &str, stream: &str) -> String {
    let safe: String = stream.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    format!("vban.{kind}.{safe}")
}

/// Node that plays the audio arriving from the network.
pub fn receive_node(
    core: &CoreRc,
    stream_name: &str,
    mode: ReceiveMode,
    rate: u32,
    channels: u16,
    latency_ms: u32,
    mut queue: rtrb::Consumer<f32>,
) -> Result<Node, pw::Error> {
    let name = node_name("receive", stream_name);
    let description = format!("VBAN {stream_name} (receive)");
    let mut props = properties! {
        "media.type" => "Audio",
        "node.name" => name.as_str(),
        "node.description" => description.as_str(),
        "node.latency" => format!("{}/{rate}", rate / 200),
    };
    match mode {
        ReceiveMode::Source => props.insert("media.class", "Audio/Source"),
        ReceiveMode::Playback => props.insert("media.category", "Playback"),
    }
    let stream = StreamRc::new(core.clone(), &name, props)?;

    let ch = channels as usize;
    let reader = DriftReader::new(ch, (rate as usize * latency_ms as usize) / 1000);
    let scratch = vec![0f32; 8192 * ch];
    let listener = stream
        .add_local_listener_with_user_data((reader, scratch))
        .process(move |stream, (reader, scratch)| {
            let Some(mut buffer) = stream.dequeue_buffer() else {
                return;
            };
            let requested = buffer.requested() as usize;
            let Some(data) = buffer.datas_mut().first_mut() else {
                return;
            };
            let stride = 4 * ch;
            let Some(bytes) = data.data() else { return };
            let mut frames = (bytes.len() / stride).min(scratch.len() / ch);
            if requested > 0 {
                frames = frames.min(requested);
            }
            let out = &mut scratch[..frames * ch];
            let available = queue.slots();
            reader.read(out, available, || queue.pop().unwrap_or(0.0));
            for (dst, s) in bytes.chunks_exact_mut(4).zip(out.iter()) {
                dst.copy_from_slice(&s.to_le_bytes());
            }
            let chunk = data.chunk_mut();
            *chunk.offset_mut() = 0;
            *chunk.stride_mut() = stride as i32;
            *chunk.size_mut() = (frames * stride) as u32;
        })
        .register()?;

    connect(&stream, spa::utils::Direction::Output, mode == ReceiveMode::Playback, rate, channels)?;
    Ok(Node { _listener: Box::new(listener) as Box<StreamListener<_>>, _stream: stream })
}

/// Virtual speaker: whatever applications play into it is sent to the network.
pub fn send_node(
    core: &CoreRc,
    stream_name: &str,
    rate: u32,
    channels: u16,
    mut queue: rtrb::Producer<f32>,
    sender: std::thread::Thread,
) -> Result<Node, pw::Error> {
    let name = node_name("send", stream_name);
    let description = format!("VBAN {stream_name} (send)");
    let stream = StreamRc::new(
        core.clone(),
        &name,
        properties! {
            "media.type" => "Audio",
            "media.class" => "Audio/Sink",
            "node.name" => name.as_str(),
            "node.description" => description.as_str(),
            "node.latency" => format!("{}/{rate}", rate / 200),
        },
    )?;
    let ch = channels as usize;
    let listener = stream
        .add_local_listener_with_user_data(())
        .process(move |stream, _| {
            let Some(mut buffer) = stream.dequeue_buffer() else {
                return;
            };
            let Some(data) = buffer.datas_mut().first_mut() else {
                return;
            };
            let offset = data.chunk().offset() as usize;
            let size = data.chunk().size() as usize;
            let Some(bytes) = data.data() else { return };
            let start = offset.min(bytes.len());
            let valid = &bytes[start..start + size.min(bytes.len() - start)];
            // Whole frames only; drop them if the network thread is stuck.
            for frame in valid.chunks_exact(4 * ch) {
                if queue.slots() < ch {
                    break;
                }
                for s in frame.chunks_exact(4) {
                    let _ = queue.push(f32::from_le_bytes([s[0], s[1], s[2], s[3]]));
                }
            }
            sender.unpark();
        })
        .register()?;

    connect(&stream, spa::utils::Direction::Input, false, rate, channels)?;
    Ok(Node { _listener: Box::new(listener), _stream: stream })
}
