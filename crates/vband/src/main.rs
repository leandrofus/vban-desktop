//! vband: VBAN streams as PipeWire virtual devices.

mod audio;
mod net;

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use pipewire as pw;
use vban_common::{config_path, status_path, write_atomic, Config, Status, StreamStatus};
use vban_proto::{ping, stream_name, Header, DEFAULT_PORT};

const USAGE: &str = "usage:
  vband [--config FILE]      run the daemon
  vband discover [HOST[:PORT]]   list VBAN devices (default: LAN broadcast)";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        [] => run(config_path()),
        ["--config", path] => run(PathBuf::from(path)),
        ["discover"] => discover(&format!("255.255.255.255:{DEFAULT_PORT}")),
        ["discover", to] => discover(&vban_common::Send { to: to.to_string(), ..Default::default() }.target()),
        _ => Err(USAGE.into()),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn hostname() -> String {
    std::fs::read_to_string("/etc/hostname").unwrap_or_default().trim().to_string()
}

fn info(name: &str, bit_type: u32) -> ping::Info {
    ping::Info {
        bit_type: bit_type | ping::TYPE_VIRTUAL_DEVICE,
        features: ping::FEATURE_AUDIO,
        preferred_rate: 48000,
        version: [0, 2, 0, 0],
        device: name.into(),
        manufacturer: "vban-desktop".into(),
        application: "vband".into(),
        host: hostname(),
        user: std::env::var("USER").unwrap_or_default(),
    }
}

fn discover(to: &str) -> Result<(), String> {
    let err = |e: std::io::Error| e.to_string();
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").map_err(err)?;
    socket.set_broadcast(true).map_err(err)?;
    socket.set_read_timeout(Some(Duration::from_millis(100))).map_err(err)?;
    let request = ping::encode(false, std::process::id(), &info("discover", 0));
    socket.send_to(&request, to).map_err(err)?;
    let end = Instant::now() + Duration::from_secs(2);
    let mut buf = [0u8; 1500];
    let mut found = 0;
    while Instant::now() < end {
        let Ok((len, from)) = socket.recv_from(&mut buf) else {
            continue;
        };
        let Ok((h, d)) = Header::parse(&buf[..len]) else {
            continue;
        };
        if let Some(p) = ping::parse(&h, d).filter(|p| p.reply && p.id == std::process::id()) {
            found += 1;
            println!("{from}\t{}\t{}\t{}", p.info.host, p.info.application, p.info.device);
        }
    }
    eprintln!("{found} device(s) answered");
    Ok(())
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

fn run(path: PathBuf) -> Result<(), String> {
    if !path.exists() {
        Config::default().save(&path)?;
        eprintln!("created {}", path.display());
    }
    pw::init();
    loop {
        let stamp = modified(&path);
        let exit = Config::load(&path).and_then(|cfg| session(&cfg, &path, stamp));
        match exit {
            Ok(Exit::Quit) => break,
            Ok(Exit::Reload) => {}
            // Wait for the problem to go away (bad config, port taken, no PipeWire).
            Err(e) => {
                eprintln!("{e}");
                publish(&Status { error: Some(e), streams: Vec::new() });
                if wait_for_retry()? {
                    break;
                }
            }
        }
    }
    let _ = std::fs::remove_file(status_path());
    Ok(())
}

/// Sleeps two seconds while still honouring SIGINT/SIGTERM. True means quit.
fn wait_for_retry() -> Result<bool, String> {
    let mainloop = pw::main_loop::MainLoopRc::new(None).map_err(|e| e.to_string())?;
    let quit = Rc::new(Cell::new(false));
    let _signals = [pw::loop_::Signal::INT, pw::loop_::Signal::TERM].map(|s| {
        let (ml, q) = (mainloop.clone(), quit.clone());
        mainloop.loop_().add_signal_local(s, move || {
            q.set(true);
            ml.quit();
        })
    });
    let ml = mainloop.clone();
    let timer = mainloop.loop_().add_timer(move |_| ml.quit());
    timer.update_timer(Some(Duration::from_secs(2)), None).into_result().map_err(|e| e.to_string())?;
    mainloop.run();
    Ok(quit.get())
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

/// Run until the config changes, a signal arrives or PipeWire goes away.
fn session(cfg: &Config, path: &Path, stamp: Option<SystemTime>) -> Result<Exit, String> {
    let pwerr = |e: pw::Error| format!("PipeWire: {e}");
    let mainloop = pw::main_loop::MainLoopRc::new(None).map_err(pwerr)?;
    // Signals are blocked per thread, so this must happen before any thread exists
    // (PipeWire's realtime thread included) for them all to inherit the mask.
    let outcome: Rc<RefCell<Result<Exit, String>>> = Rc::new(RefCell::new(Ok(Exit::Quit)));
    let finish = {
        let (ml, outcome) = (mainloop.clone(), outcome.clone());
        move |r: Result<Exit, String>| {
            *outcome.borrow_mut() = r;
            ml.quit();
        }
    };

    let _signals = [pw::loop_::Signal::INT, pw::loop_::Signal::TERM].map(|s| {
        let finish = finish.clone();
        mainloop.loop_().add_signal_local(s, move || finish(Ok(Exit::Quit)))
    });

    let context = pw::context::ContextRc::new(&mainloop, None).map_err(pwerr)?;
    let core = context.connect_rc(None).map_err(pwerr)?;
    let socket = net::bind(cfg)?;

    let status: net::Shared = Arc::new(Mutex::new(Vec::new()));
    let mut stop = Stop { flag: Arc::new(AtomicBool::new(false)), threads: Vec::new() };
    let add_status = |label: String| {
        let mut s = status.lock().unwrap_or_else(|e| e.into_inner());
        s.push(StreamStatus { label, detail: "waiting".into(), ..Default::default() });
        s.len() - 1
    };

    // Receive streams come first so their status index equals their config index.
    let nodes = Rc::new(RefCell::new(Vec::new()));
    let mut rx = Vec::new();
    for r in &cfg.receive {
        let (producer, consumer) = net::queue_for(48000, 2, r.latency_ms);
        rx.push(net::RxStream::new(r, producer, (48000, 2))?);
        let node = audio::receive_node(&core, &r.stream, r.mode, 48000, 2, r.latency_ms, consumer).map_err(pwerr)?;
        nodes.borrow_mut().push(Some(node));
        add_status(format!("receive {}", r.stream));
    }

    let mut send_nodes = Vec::new();
    for s in &cfg.send {
        let format = s.audio_format()?;
        let (producer, consumer) = rtrb::RingBuffer::new(format.rate as usize / 2 * format.channels as usize);
        let tx = net::TxStream {
            name: stream_name(&s.stream),
            target: s.target(),
            format,
            queue: consumer,
            index: add_status(format!("send {}", s.stream)),
        };
        let sock = socket.try_clone().map_err(|e| e.to_string())?;
        let (st, flag) = (status.clone(), stop.flag.clone());
        let thread = std::thread::spawn(move || net::send_loop(sock, tx, st, flag));
        let handle = thread.thread().clone();
        stop.threads.push(thread);
        send_nodes
            .push(audio::send_node(&core, &s.stream, format.rate, format.channels, producer, handle).map_err(pwerr)?);
    }

    let (formats_tx, formats_rx) = pw::channel::channel::<net::NewFormat>();
    let _formats = formats_rx.attach(mainloop.loop_(), {
        let (core, nodes, receive) = (core.clone(), nodes.clone(), cfg.receive.clone());
        move |f: net::NewFormat| {
            let r = &receive[f.index];
            let mut nodes = nodes.borrow_mut();
            nodes[f.index] = None; // remove the old node before reusing its name
            match audio::receive_node(&core, &r.stream, r.mode, f.rate, f.channels, r.latency_ms, f.queue) {
                Ok(n) => nodes[f.index] = Some(n),
                Err(e) => eprintln!("cannot create node for {}: {e}", r.stream),
            }
        }
    });

    let pong = cfg.discoverable.then(|| {
        let mut bits = 0;
        if !cfg.receive.is_empty() {
            bits |= ping::TYPE_RECEPTOR;
        }
        if !cfg.send.is_empty() {
            bits |= ping::TYPE_TRANSMITTER;
        }
        info(&cfg.name, bits)
    });
    {
        let sock = socket.try_clone().map_err(|e| e.to_string())?;
        let (st, flag) = (status.clone(), stop.flag.clone());
        stop.threads.push(std::thread::spawn(move || net::receive_loop(sock, rx, pong, formats_tx, st, flag)));
    }

    let _core_listener = core
        .add_listener_local()
        .error({
            let finish = finish.clone();
            move |id, _seq, res, message| {
                // id 0 is the connection itself.
                if id == 0 {
                    finish(Err(format!("PipeWire connection lost ({res}): {message}")));
                }
            }
        })
        .register();

    let timer = mainloop.loop_().add_timer({
        let (finish, status, path) = (finish.clone(), status.clone(), path.to_path_buf());
        move |_| {
            let streams = status.lock().unwrap_or_else(|e| e.into_inner()).clone();
            publish(&Status { error: None, streams });
            if modified(&path) != stamp {
                finish(Ok(Exit::Reload));
            }
        }
    });
    let second = Duration::from_secs(1);
    timer.update_timer(Some(second), Some(second)).into_result().map_err(|e| e.to_string())?;

    eprintln!("listening on UDP {}:{}", cfg.bind, cfg.port);
    mainloop.run();

    drop(send_nodes);
    nodes.borrow_mut().clear();
    outcome.replace(Ok(Exit::Quit))
}
