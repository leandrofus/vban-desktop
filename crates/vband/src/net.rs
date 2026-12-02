//! UDP side: one receive thread for the shared socket and one thread per send stream.

use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::net::{IpAddr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
pub type FormatSender = pipewire::channel::Sender<NewFormat>;
#[cfg(not(target_os = "linux"))]
pub type FormatSender = std::sync::mpsc::Sender<NewFormat>;

use vban_common::{Config, Incoming, Receive, Status, MAX_CHANNELS};
use vban_proto::jitter::Reorder;
use vban_proto::{decode_audio, encode_audio, ping, AudioFormat, Header, SubProtocol, MAX_PACKET_LEN, SAMPLE_RATES};

/// A source that is silent this long loses its claim on a stream.
const SOURCE_TIMEOUT: Duration = Duration::from_secs(2);

pub type Shared = Arc<Mutex<Status>>;

const PUBLISH: Duration = Duration::from_millis(200);

/// Asks the audio loop to (re)create the node of one receive stream.
pub struct NewFormat {
    pub index: usize,
    pub rate: u32,
    pub channels: u16,
    pub queue: rtrb::Consumer<f32>,
}

pub fn queue_for(rate: u32, channels: u16, latency_ms: u32) -> (rtrb::Producer<f32>, rtrb::Consumer<f32>) {
    let ms = (latency_ms as usize * 4).max(500);
    rtrb::RingBuffer::new(rate as usize * channels as usize * ms / 1000)
}

pub fn bind(cfg: &Config) -> Result<UdpSocket, String> {
    let addr = (cfg.bind.as_str(), cfg.port)
        .to_socket_addrs()
        .map_err(|e| format!("bind address {:?}: {e}", cfg.bind))?
        .next()
        .ok_or("bind address resolves to nothing")?;
    let fail = |e: std::io::Error| format!("cannot listen on UDP {addr}: {e}");
    let socket = socket2::Socket::new(socket2::Domain::for_address(addr), socket2::Type::DGRAM, None).map_err(fail)?;
    // Best effort: a deeper kernel queue and "expedited forwarding" marking.
    let _ = socket.set_recv_buffer_size(1 << 20);
    if addr.is_ipv4() {
        let _ = socket.set_tos_v4(0xB8);
    }
    socket.bind(&addr.into()).map_err(fail)?;
    let socket: UdpSocket = socket.into();
    socket.set_broadcast(true).map_err(fail)?;
    socket.set_read_timeout(Some(Duration::from_millis(5))).map_err(fail)?;
    Ok(socket)
}

fn resolve(host: &str) -> Result<Vec<IpAddr>, String> {
    (host, 0)
        .to_socket_addrs()
        .map(|a| a.map(|a| a.ip()).collect())
        .map_err(|e| format!("cannot resolve {host:?}: {e}"))
}

pub struct RxStream {
    pub index: usize,
    cfg: Receive,
    allowed: Vec<IpAddr>,
    source: Option<(SocketAddr, Instant)>,
    format: (u32, u16),
    format_changed: Option<Instant>,
    reorder: Reorder,
    queue: rtrb::Producer<f32>,
    /// Counters from before the last reset of `reorder`.
    base: (u64, u64),
}

impl RxStream {
    pub fn new(index: usize, cfg: &Receive, queue: rtrb::Producer<f32>, format: (u32, u16)) -> Result<Self, String> {
        let allowed = if cfg.from.is_empty() { Vec::new() } else { resolve(&cfg.from)? };
        Ok(Self {
            index,
            reorder: new_reorder(cfg),
            cfg: cfg.clone(),
            allowed,
            source: None,
            format,
            format_changed: None,
            queue,
            base: (0, 0),
        })
    }

    fn accepts(&self, name: &str, from: SocketAddr, now: Instant) -> bool {
        let ip = from.ip().to_canonical();
        name == self.cfg.stream
            && (self.cfg.from.is_empty() || self.allowed.contains(&ip))
            // One sender at a time, otherwise two streams would be interleaved.
            && self.source.is_none_or(|(s, t)| s == from || now.duration_since(t) > SOURCE_TIMEOUT)
    }

    fn reset(&mut self) {
        self.base.0 += self.reorder.stats.received;
        self.base.1 += self.reorder.stats.lost;
        self.reorder = new_reorder(&self.cfg);
    }
}

fn new_reorder(cfg: &Receive) -> Reorder {
    Reorder::new(128, Duration::from_millis(cfg.latency_ms as u64 / 2))
}

/// Never split a packet: that would shift the channel alignment.
fn enqueue(queue: &mut rtrb::Producer<f32>, samples: &[f32]) {
    if queue.slots() >= samples.len() {
        for &s in samples {
            let _ = queue.push(s);
        }
    }
}

pub fn receive_loop(
    socket: UdpSocket,
    mut streams: Vec<RxStream>,
    pong: Option<ping::Info>,
    formats: FormatSender,
    status: Shared,
    stop: Arc<AtomicBool>,
) {
    // One byte larger than the maximum, so oversized datagrams are detected.
    let mut buf = [0u8; MAX_PACKET_LEN + 1];
    let mut unknown = HashSet::new();
    let mut seen: HashMap<(String, IpAddr), (Incoming, Instant)> = HashMap::new();
    let mut published = Instant::now();
    let mut last_pong = Instant::now() - Duration::from_secs(1);

    while !stop.load(Relaxed) {
        let received = match socket.recv_from(&mut buf) {
            Ok(r) => Some(r),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => None,
            Err(e) => {
                eprintln!("receive error: {e}");
                std::thread::sleep(Duration::from_millis(100));
                None
            }
        };
        let now = Instant::now();

        if let Some((len, from)) = received {
            if let Ok((header, data)) = Header::parse(&buf[..len]) {
                match header.sub_protocol() {
                    SubProtocol::Service => {
                        let request = ping::parse(&header, data).filter(|p| !p.reply);
                        // At most 20 replies a second.
                        if let (Some(p), Some(info)) = (request, &pong) {
                            if now.duration_since(last_pong) >= Duration::from_millis(50) {
                                last_pong = now;
                                let _ = socket.send_to(&ping::encode(true, p.id, info), from);
                            }
                        }
                    }
                    SubProtocol::Audio => {
                        let name = header.name_str();
                        let accepted = streams.iter().any(|s| s.accepts(&name, from, now));
                        let key = (name.clone(), from.ip().to_canonical());
                        // Bounded: anyone on the network can invent stream names.
                        if seen.len() < 32 || seen.contains_key(&key) {
                            if let Some(&rate) = SAMPLE_RATES.get((header.format_sr & 0x1F) as usize) {
                                let entry = Incoming {
                                    stream: key.0.clone(),
                                    from: key.1.to_string(),
                                    rate,
                                    channels: header.format_nbc as u16 + 1,
                                    accepted,
                                };
                                seen.insert(key, (entry, now));
                            }
                        }
                        match streams.iter().position(|s| s.accepts(&name, from, now)) {
                            Some(i) => on_audio(&mut streams[i], &header, data, from, now, &formats),
                            None => {
                                if unknown.len() < 32 && unknown.insert((name.clone(), from.ip())) {
                                    eprintln!("ignoring stream {name:?} from {}", from.ip());
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        for s in &mut streams {
            let queue = &mut s.queue;
            s.reorder.poll(now, &mut |x| enqueue(queue, x));
        }

        if now.duration_since(published) >= PUBLISH {
            published = now;
            seen.retain(|_, (_, t)| now.duration_since(*t) <= SOURCE_TIMEOUT);
            let mut status = status.lock().unwrap_or_else(|e| e.into_inner());
            status.incoming = seen.values().map(|(i, _)| i.clone()).collect();
            status.incoming.sort_by(|a, b| (&a.stream, &a.from).cmp(&(&b.stream, &b.from)));
            for s in &streams {
                if let Some(out) = status.streams.get_mut(s.index) {
                    out.packets = s.base.0 + s.reorder.stats.received;
                    out.lost = s.base.1 + s.reorder.stats.lost;
                    out.active = s.source.is_some_and(|(_, t)| now.duration_since(t) <= SOURCE_TIMEOUT);
                    out.detail = match s.source {
                        Some((from, t)) if now.duration_since(t) <= SOURCE_TIMEOUT => {
                            format!("{} Hz, {} ch, from {}", s.format.0, s.format.1, from.ip())
                        }
                        _ => "waiting".into(),
                    };
                }
            }
        }
    }
}

fn on_audio(
    s: &mut RxStream,
    header: &Header,
    data: &[u8],
    from: SocketAddr,
    now: Instant,
    formats: &FormatSender,
) {
    let mut samples = Vec::with_capacity(data.len());
    let Ok(fmt) = decode_audio(header, data, &mut samples) else {
        return;
    };
    if fmt.channels > MAX_CHANNELS {
        return;
    }
    // A new sender, or one back after a pause, may have restarted its frame counter.
    let pause = Duration::from_millis(500).max(Duration::from_millis(s.cfg.latency_ms as u64));
    if s.source.is_none_or(|(old, t)| old != from || now.duration_since(t) > pause) {
        s.reset();
    }
    s.source = Some((from, now));
    if s.format != (fmt.rate, fmt.channels) {
        // Each change creates a PipeWire node; do not let a hostile or broken sender spam them.
        if s.format_changed.is_some_and(|t| now.duration_since(t) < Duration::from_millis(500)) {
            return;
        }
        s.format_changed = Some(now);
        let (producer, consumer) = queue_for(fmt.rate, fmt.channels, s.cfg.latency_ms);
        let msg = NewFormat { index: s.index, rate: fmt.rate, channels: fmt.channels, queue: consumer };
        if formats.send(msg).is_err() {
            return;
        }
        s.queue = producer;
        s.format = (fmt.rate, fmt.channels);
        s.reset();
    }
    let queue = &mut s.queue;
    s.reorder.push(header.frame, samples, now, &mut |x| enqueue(queue, x));
}

pub struct TxStream {
    pub name: [u8; 16],
    pub target: String,
    pub format: AudioFormat,
    pub queue: rtrb::Consumer<f32>,
    /// Position of this stream in the shared status list.
    pub index: usize,
}

pub fn send_loop(socket: UdpSocket, mut tx: TxStream, status: Shared, stop: Arc<AtomicBool>) {
    let v4 = socket.local_addr().map(|a| a.is_ipv4()).unwrap_or(true);
    let samples_per_packet = tx.format.max_frames() * tx.format.channels as usize;
    let mut samples = vec![0.0; samples_per_packet];
    let mut packet = Vec::with_capacity(MAX_PACKET_LEN);
    let (mut frame, mut sent, mut failed) = (0u32, 0u64, 0u64);
    let mut addr: Option<SocketAddr> = None;
    let mut resolved: Option<Instant> = None;
    let mut published = Instant::now();
    let mut last_sent = 0;

    while !stop.load(Relaxed) {
        // Resolve again periodically so dynamic DNS keeps working.
        let every = Duration::from_secs(if addr.is_some() { 30 } else { 2 });
        if resolved.is_none_or(|t| t.elapsed() >= every) {
            resolved = Some(Instant::now());
            if let Ok(mut found) = tx.target.to_socket_addrs() {
                addr = found.find(|a| a.is_ipv4() == v4).or(addr);
            }
        }
        while tx.queue.slots() >= samples_per_packet {
            for s in &mut samples {
                *s = tx.queue.pop().unwrap_or(0.0);
            }
            if let (Some(addr), Ok(())) = (addr, encode_audio(tx.format, tx.name, frame, &samples, &mut packet)) {
                match socket.send_to(&packet, addr) {
                    Ok(_) => sent += 1,
                    Err(_) => failed += 1,
                }
            }
            frame = frame.wrapping_add(1);
        }
        if published.elapsed() >= PUBLISH {
            published = Instant::now();
            if let Some(out) = status.lock().unwrap_or_else(|e| e.into_inner()).streams.get_mut(tx.index) {
                out.active = sent > last_sent;
                last_sent = sent;
                out.packets = sent;
                out.lost = failed;
                out.detail = match addr {
                    Some(a) => format!("{} Hz, {} ch, to {a}", tx.format.rate, tx.format.channels),
                    None => format!("cannot resolve {}", tx.target),
                };
            }
        }
        std::thread::park_timeout(Duration::from_millis(2));
    }
}
