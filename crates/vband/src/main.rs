//! vband: VBAN audio daemon (PipeWire on Linux, WASAPI on Windows).

#[cfg(target_os = "linux")]
mod audio;
mod cli;
#[cfg(target_os = "linux")]
mod devices;
mod net;
#[cfg(windows)]
mod windows;

use std::path::PathBuf;
use vban_common::config_path;

#[cfg(target_os = "linux")]
use std::cell::{Cell, RefCell};
#[cfg(target_os = "linux")]
use std::path::Path;
#[cfg(target_os = "linux")]
use std::rc::Rc;
#[cfg(target_os = "linux")]
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
#[cfg(target_os = "linux")]
use std::sync::Arc;
#[cfg(target_os = "linux")]
use std::time::{Duration, SystemTime};

#[cfg(target_os = "linux")]
use pipewire as pw;
#[cfg(target_os = "linux")]
use vban_common::discover::info;
#[cfg(target_os = "linux")]
use vban_common::{status_path, write_atomic, Config, Status, StreamStatus};
#[cfg(target_os = "linux")]
use vban_proto::{ping, stream_name};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        [] => run_service(config_path()),
        ["--config", path] => run_service(PathBuf::from(path)),
        _ => cli::command(&args),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
fn run_service(path: PathBuf) -> Result<(), String> {
    windows::run(path)
}

#[cfg(target_os = "linux")]
fn run_service(path: PathBuf) -> Result<(), String> {
    run(path)
}

#[cfg(target_os = "linux")]
enum Exit {
    Quit,
    Reload,
}

#[cfg(target_os = "linux")]
fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

#[cfg(target_os = "linux")]
fn publish(status: &Status) {
    if let Ok(json) = serde_json::to_vec(status) {
        let _ = write_atomic(&status_path(), &json);
    }
}

#[cfg(target_os = "linux")]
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
                publish(&Status { error: Some(e), ..Default::default() });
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
#[cfg(target_os = "linux")]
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

#[cfg(target_os = "linux")]
struct Stop {
    flag: Arc<AtomicBool>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

#[cfg(target_os = "linux")]
impl Drop for Stop {
    fn drop(&mut self) {
        self.flag.store(true, Relaxed);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

/// Run until the config changes, a signal arrives or PipeWire goes away.
#[cfg(target_os = "linux")]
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

    let status = net::Shared::default();
    // One meter per status entry, same order.
    let mut levels: Vec<audio::Level> = Vec::new();
    let new_level = || Arc::new(AtomicU32::new(0));
    let mut stop = Stop { flag: Arc::new(AtomicBool::new(false)), threads: Vec::new() };
    let add_status = |label: String, enabled: bool| {
        let mut s = status.lock().unwrap_or_else(|e| e.into_inner());
        let detail = if enabled { "waiting" } else { "disabled" }.into();
        s.streams.push(StreamStatus { label, detail, enabled, ..Default::default() });
        s.streams.len() - 1
    };

    // Receive streams come first so their status index equals their config index.
    let nodes = Rc::new(RefCell::new(Vec::new()));
    let mut rx = Vec::new();
    for (idx, r) in cfg.receive.iter().enumerate() {
        let level = new_level();
        add_status(format!("receive {}", r.stream), r.enabled);
        if r.enabled {
            let (producer, consumer) = net::queue_for(48000, 2, r.latency_ms);
            rx.push(net::RxStream::new(idx, r, producer, (48000, 2))?);
            let node = audio::receive_node(&core, r, 48000, 2, consumer, level.clone()).map_err(pwerr)?;
            nodes.borrow_mut().push(Some(node));
        } else {
            nodes.borrow_mut().push(None);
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
            let node = audio::send_node(
                &core,
                &s.stream,
                s.capture()?,
                format.rate,
                format.channels,
                producer,
                handle,
                level.clone(),
            );
            send_nodes.push(node.map_err(pwerr)?);
        }
        levels.push(level);
    }

    let (formats_tx, formats_rx) = pw::channel::channel::<net::NewFormat>();
    let _formats = formats_rx.attach(mainloop.loop_(), {
        let (core, nodes, receive) = (core.clone(), nodes.clone(), cfg.receive.clone());
        let levels = levels.clone();
        move |f: net::NewFormat| {
            let r = &receive[f.index];
            let mut nodes = nodes.borrow_mut();
            nodes[f.index] = None; // remove the old node before reusing its name
            match audio::receive_node(&core, r, f.rate, f.channels, f.queue, levels[f.index].clone()) {
                Ok(n) => nodes[f.index] = Some(n),
                Err(e) => eprintln!("cannot create node for {}: {e}", r.stream),
            }
        }
    });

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

    let registry = core.get_registry().map_err(pwerr)?;
    let devices = devices::Devices::default();
    let _registry_listener = devices.watch(&registry);

    let timer = mainloop.loop_().add_timer({
        let (finish, status, path) = (finish.clone(), status.clone(), path.to_path_buf());
        let devices = devices.clone();
        move |_| {
            let mut now = status.lock().unwrap_or_else(|e| e.into_inner()).clone();
            for (s, level) in now.streams.iter_mut().zip(&levels) {
                s.level = f32::from_bits(level.swap(0, Relaxed));
            }
            now.devices = devices.list();
            publish(&now);
            if modified(&path) != stamp {
                finish(Ok(Exit::Reload));
            }
        }
    });
    let tick = Duration::from_millis(200);
    timer.update_timer(Some(tick), Some(tick)).into_result().map_err(|e| e.to_string())?;

    eprintln!("listening on UDP {}:{}", cfg.bind, cfg.port);
    mainloop.run();

    drop(send_nodes);
    nodes.borrow_mut().clear();
    outcome.replace(Ok(Exit::Quit))
}
