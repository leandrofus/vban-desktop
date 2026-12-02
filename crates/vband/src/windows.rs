//! Windows backend: WASAPI playback, microphone capture and output loopback.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant, SystemTime};

use vban_common::discover::info;
use vban_common::{
    status_path, write_atomic, Capture, Config, Device, DeviceKind, Receive, ReceiveMode, Status, StreamStatus,
};
use vban_proto::jitter::DriftReader;
use vban_proto::{ping, stream_name};
use wasapi::{DeviceEnumerator, DeviceState, Direction, SampleType, StreamMode, WaveFormat};

use crate::net;

type Level = Arc<AtomicU32>;

fn meter(level: &Level, samples: impl Iterator<Item = f32>) {
    let peak = samples.fold(0f32, |m, s| m.max(s.abs()));
    if peak.is_finite() {
        level.fetch_max(peak.to_bits(), Relaxed);
    }
}

enum Exit {
    Quit,
    Reload,
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn publish(status: &Status) {
    if let Ok(json) = serde_json::to_vec(status) {
        let _ = write_atomic(&status_path(), &json);
    }
}

struct Stop {
    flag: Arc<AtomicBool>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl Drop for Stop {
    fn drop(&mut self) {
        self.flag.store(true, Relaxed);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

/// Dropping this stops the WASAPI stream and joins its thread.
struct Node {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn init_client(
    client: &mut wasapi::AudioClient,
    direction: Direction,
    mode: StreamMode,
    rate: u32,
    channels: u16,
) -> Result<(), String> {
    let fmt = WaveFormat::new(32, 32, SampleType::Float, rate as usize, channels as usize, None);
    match client.initialize_client(&fmt, direction, mode, None) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Some drivers reject the default channel mask; retry with an unspecified mask.
            let fmt = WaveFormat::new(32, 32, SampleType::Float, rate as usize, channels as usize, Some(0));
            client.initialize_client(&fmt, direction, mode, None).map_err(|e| format!("WASAPI: {e}"))
        }
    }
}

fn open_device(direction: Direction, id: &str) -> Result<wasapi::Device, String> {
    let enumerator = DeviceEnumerator::new().map_err(|e| format!("WASAPI: {e}"))?;
    if id.is_empty() {
        enumerator.get_default_device(direction).map_err(|e| format!("WASAPI default device: {e}"))
    } else {
        enumerator.get_device(id).map_err(|e| format!("WASAPI device {id:?}: {e}"))
    }
}

fn list_devices() -> Vec<Device> {
    let Ok(enumerator) = DeviceEnumerator::new() else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for (dir, kind) in [(Direction::Render, DeviceKind::Output), (Direction::Capture, DeviceKind::Input)] {
        let Ok(collection) = enumerator.get_device_collection(dir) else {
            continue;
        };
        let count = collection.get_nbr_devices().unwrap_or(0);
        for i in 0..count {
            let Ok(dev) = collection.get_device_at_index(i) else { continue };
            if dev.get_state().ok() != Some(DeviceState::Active) {
                continue;
            }
            let Ok(name) = dev.get_id() else { continue };
            let description = dev.get_friendlyname().unwrap_or_else(|_| name.clone());
            list.push(Device { kind, name, description });
        }
    }
    list.sort_by(|a, b| (a.kind, &a.description).cmp(&(b.kind, &b.description)));
    list
}

fn receive_node(
    cfg: &Receive,
    rate: u32,
    channels: u16,
    mut queue: rtrb::Consumer<f32>,
    level: Level,
) -> Result<Node, String> {
    if cfg.mode == ReceiveMode::Source {
        return Err(
            "Windows does not support virtual microphones natively; use playback mode with a virtual cable (e.g. VB-Cable)"
                .into(),
        );
    }
    let output_id = cfg.output.clone();
    let latency_ms = cfg.latency_ms;
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = stop.clone();
    let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), String>>(1);

    let thread = std::thread::spawn(move || {
        let _ = wasapi::initialize_mta();
        let setup = || -> Result<(wasapi::AudioClient, wasapi::AudioRenderClient, wasapi::Handle), String> {
            let device = open_device(Direction::Render, &output_id)?;
            let mut client = device.get_iaudioclient().map_err(|e| format!("WASAPI: {e}"))?;
            let (def_time, _) = client.get_device_period().map_err(|e| format!("WASAPI: {e}"))?;
            let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: def_time };
            init_client(&mut client, Direction::Render, mode, rate, channels)?;
            let event = client.set_get_eventhandle().map_err(|e| format!("WASAPI: {e}"))?;
            let render = client.get_audiorenderclient().map_err(|e| format!("WASAPI: {e}"))?;
            // Pre-fill buffer with silence before starting.
            let frames = client.get_available_space_in_frames().unwrap_or(0) as usize;
            if frames > 0 {
                let silence = vec![0u8; frames * channels as usize * 4];
                let _ = render.write_to_device(&silence, None);
            }
            client.start_stream().map_err(|e| format!("WASAPI: {e}"))?;
            Ok((client, render, event))
        };

        let (client, render, event) = match setup() {
            Ok(parts) => {
                let _ = ready_tx.send(Ok(()));
                parts
            }
            Err(e) => {
                let _ = ready_tx.send(Err(e));
                return;
            }
        };

        let ch = channels as usize;
        let mut reader = DriftReader::new(ch, (rate as usize * latency_ms as usize) / 1000);
        let mut samples = Vec::new();
        let mut bytes = Vec::new();

        while !thread_stop.load(Relaxed) {
            let _ = event.wait_for_event(50);
            if thread_stop.load(Relaxed) {
                break;
            }
            let Ok(avail) = client.get_available_space_in_frames() else {
                break;
            };
            let frames = avail as usize;
            if frames == 0 {
                continue;
            }
            samples.resize(frames * ch, 0.0);
            let queued = queue.slots();
            reader.read(&mut samples, queued, || queue.pop().unwrap_or(0.0));
            meter(&level, samples.iter().copied());
            bytes.clear();
            bytes.reserve(samples.len() * 4);
            for &s in &samples {
                bytes.extend_from_slice(&s.to_le_bytes());
            }
            if render.write_to_device(&bytes, None).is_err() {
                break;
            }
        }
        let _ = client.stop_stream();
    });

    match ready_rx.recv() {
        Ok(Ok(())) => Ok(Node { stop, thread: Some(thread) }),
        Ok(Err(e)) => {
            let _ = thread.join();
            Err(e)
        }
        Err(_) => {
            let _ = thread.join();
            Err("WASAPI playback thread exited unexpectedly".into())
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn send_node(
    capture: Capture<'_>,
    rate: u32,
    channels: u16,
    mut queue: rtrb::Producer<f32>,
    sender: std::thread::Thread,
    level: Level,
) -> Result<Node, String> {
    let (dev_dir, dev_id, is_loopback) = match capture {
        Capture::VirtualSink => (Direction::Render, String::new(), true),
        Capture::Monitor(id) => (Direction::Render, id.to_string(), true),
        Capture::Source(id) => (Direction::Capture, id.to_string(), false),
    };
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = stop.clone();
    let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), String>>(1);

    let thread = std::thread::spawn(move || {
        let _ = wasapi::initialize_mta();
        let setup = || -> Result<(wasapi::AudioClient, wasapi::AudioCaptureClient, Option<wasapi::Handle>), String> {
            let device = open_device(dev_dir, &dev_id)?;
            let mut client = device.get_iaudioclient().map_err(|e| format!("WASAPI: {e}"))?;
            let (def_time, _) = client.get_device_period().map_err(|e| format!("WASAPI: {e}"))?;
            // WASAPI loopback does not support EVENTCALLBACK on all Windows versions; use polling.
            let (mode, use_event) = if is_loopback {
                let buf = (def_time * 2).max(200_000);
                (StreamMode::PollingShared { autoconvert: true, buffer_duration_hns: buf }, false)
            } else {
                (StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: def_time }, true)
            };
            init_client(&mut client, Direction::Capture, mode, rate, channels)?;
            let event = if use_event {
                Some(client.set_get_eventhandle().map_err(|e| format!("WASAPI: {e}"))?)
            } else {
                None
            };
            let cap = client.get_audiocaptureclient().map_err(|e| format!("WASAPI: {e}"))?;
            client.start_stream().map_err(|e| format!("WASAPI: {e}"))?;
            Ok((client, cap, event))
        };

        let (client, cap, event) = match setup() {
            Ok(parts) => {
                let _ = ready_tx.send(Ok(()));
                parts
            }
            Err(e) => {
                let _ = ready_tx.send(Err(e));
                return;
            }
        };

        let ch = channels as usize;
        let frame_bytes = 4 * ch;
        let mut buf = Vec::new();

        while !thread_stop.load(Relaxed) {
            if let Some(ev) = &event {
                let _ = ev.wait_for_event(50);
            } else {
                std::thread::sleep(Duration::from_millis(5));
            }
            if thread_stop.load(Relaxed) {
                break;
            }
            loop {
                let next_frames = match cap.get_next_packet_size() {
                    Ok(Some(n)) if n > 0 => n as usize,
                    Ok(_) => break,
                    Err(_) => {
                        let _ = client.stop_stream();
                        return;
                    }
                };
                buf.resize(next_frames * frame_bytes, 0);
                let Ok((read_frames, _info)) = cap.read_from_device(&mut buf) else {
                    let _ = client.stop_stream();
                    return;
                };
                let valid = &buf[..(read_frames as usize * frame_bytes).min(buf.len())];
                let sample = |s: &[u8; 4]| f32::from_le_bytes(*s);
                meter(&level, valid.as_chunks::<4>().0.iter().map(sample));
                for frame in valid.chunks_exact(frame_bytes) {
                    if queue.slots() < ch {
                        break;
                    }
                    for s in frame.as_chunks::<4>().0 {
                        let _ = queue.push(sample(s));
                    }
                }
                sender.unpark();
            }
        }
        let _ = client.stop_stream();
    });

    match ready_rx.recv() {
        Ok(Ok(())) => Ok(Node { stop, thread: Some(thread) }),
        Ok(Err(e)) => {
            let _ = thread.join();
            Err(e)
        }
        Err(_) => {
            let _ = thread.join();
            Err("WASAPI capture thread exited unexpectedly".into())
        }
    }
}

pub fn run(path: PathBuf) -> Result<(), String> {
    if !path.exists() {
        Config::default().save(&path)?;
        eprintln!("created {}", path.display());
    }
    let _ = wasapi::initialize_mta();
    let quit = Arc::new(AtomicBool::new(false));
    {
        let q = quit.clone();
        let _ = ctrlc::set_handler(move || q.store(true, Relaxed));
    }
    loop {
        if quit.load(Relaxed) {
            break;
        }
        let stamp = modified(&path);
        let exit = Config::load(&path).and_then(|cfg| session(&cfg, &path, stamp, &quit));
        match exit {
            Ok(Exit::Quit) => break,
            Ok(Exit::Reload) => {}
            Err(e) => {
                eprintln!("{e}");
                publish(&Status { error: Some(e), devices: list_devices(), ..Default::default() });
                for _ in 0..20 {
                    if quit.load(Relaxed) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }
    }
    let _ = std::fs::remove_file(status_path());
    Ok(())
}

fn session(cfg: &Config, path: &Path, stamp: Option<SystemTime>, quit: &Arc<AtomicBool>) -> Result<Exit, String> {
    let socket = net::bind(cfg)?;
    let status = net::Shared::default();
    let mut levels: Vec<Level> = Vec::new();
    let new_level = || Arc::new(AtomicU32::new(0));
    let mut stop = Stop { flag: Arc::new(AtomicBool::new(false)), threads: Vec::new() };
    let add_status = |label: String, enabled: bool| {
        let mut s = status.lock().unwrap_or_else(|e| e.into_inner());
        let detail = if enabled { "waiting" } else { "disabled" }.into();
        s.streams.push(StreamStatus { label, detail, enabled, ..Default::default() });
        s.streams.len() - 1
    };

    let mut nodes: Vec<Option<Node>> = Vec::new();
    let mut rx = Vec::new();
    for (idx, r) in cfg.receive.iter().enumerate() {
        let level = new_level();
        add_status(format!("receive {}", r.stream), r.enabled);
        if r.enabled {
            let (producer, consumer) = net::queue_for(48000, 2, r.latency_ms);
            rx.push(net::RxStream::new(idx, r, producer, (48000, 2))?);
            let node = receive_node(r, 48000, 2, consumer, level.clone())?;
            nodes.push(Some(node));
        } else {
            nodes.push(None);
        }
        levels.push(level);
    }

    let mut send_nodes = Vec::new();
    for s in &cfg.send {
        let level = new_level();
        let index = add_status(format!("send {}", s.stream), s.enabled);
        if s.enabled {
            let format = s.audio_format()?;
            let (producer, consumer) = rtrb::RingBuffer::new(format.rate as usize / 2 * format.channels as usize);
            let tx = net::TxStream {
                name: stream_name(&s.stream),
                target: s.target(),
                format,
                queue: consumer,
                index,
            };
            let sock = socket.try_clone().map_err(|e| e.to_string())?;
            let (st, flag) = (status.clone(), stop.flag.clone());
            let thread = std::thread::spawn(move || net::send_loop(sock, tx, st, flag));
            let handle = thread.thread().clone();
            stop.threads.push(thread);
            let node = send_node(s.capture()?, format.rate, format.channels, producer, handle, level.clone())?;
            send_nodes.push(node);
        }
        levels.push(level);
    }

    let (formats_tx, formats_rx) = mpsc::channel::<net::NewFormat>();
    let pong = cfg.discoverable.then(|| {
        let mut bits = 0;
        if cfg.receive.iter().any(|r| r.enabled) {
            bits |= ping::TYPE_RECEPTOR;
        }
        if cfg.send.iter().any(|s| s.enabled) {
            bits |= ping::TYPE_TRANSMITTER;
        }
        info(&cfg.name, bits)
    });
    {
        let sock = socket.try_clone().map_err(|e| e.to_string())?;
        let (st, flag) = (status.clone(), stop.flag.clone());
        stop.threads.push(std::thread::spawn(move || net::receive_loop(sock, rx, pong, formats_tx, st, flag)));
    }

    eprintln!("listening on UDP {}:{}", cfg.bind, cfg.port);

    let mut cached_devices = list_devices();
    let mut last_devices = Instant::now();
    let mut last_publish = Instant::now() - Duration::from_secs(1);

    let exit = loop {
        if quit.load(Relaxed) {
            break Exit::Quit;
        }
        while let Ok(f) = formats_rx.try_recv() {
            let r = &cfg.receive[f.index];
            nodes[f.index] = None;
            match receive_node(r, f.rate, f.channels, f.queue, levels[f.index].clone()) {
                Ok(n) => nodes[f.index] = Some(n),
                Err(e) => eprintln!("cannot open output for {}: {e}", r.stream),
            }
        }
        if last_devices.elapsed() >= Duration::from_secs(2) {
            cached_devices = list_devices();
            last_devices = Instant::now();
        }
        if last_publish.elapsed() >= Duration::from_millis(200) {
            last_publish = Instant::now();
            let mut now = status.lock().unwrap_or_else(|e| e.into_inner()).clone();
            for (s, level) in now.streams.iter_mut().zip(&levels) {
                s.level = f32::from_bits(level.swap(0, Relaxed));
            }
            now.devices = cached_devices.clone();
            publish(&now);
            if modified(path) != stamp {
                break Exit::Reload;
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    };

    drop(send_nodes);
    nodes.clear();
    Ok(exit)
}
