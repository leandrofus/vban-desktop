//! Tray icon (`vban-tray`) and application window (`vban-tray window`). Both only
//! talk to the daemon through its config and status files, so neither can stop audio
//! by crashing.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod tray_win;
mod window;

use std::path::PathBuf;
use std::process::{Child, Command};
#[cfg(target_os = "linux")]
use std::sync::mpsc;
#[cfg(target_os = "linux")]
use std::time::Duration;

#[cfg(target_os = "linux")]
use ksni::blocking::TrayMethods;
#[cfg(target_os = "linux")]
use ksni::menu::StandardItem;
#[cfg(target_os = "linux")]
use vban_common::read_status;
use vban_common::Status;

pub fn status_lines(status: Option<&Status>) -> Vec<String> {
    let Some(status) = status else {
        return vec!["El servicio no está en marcha".into()];
    };
    if let Some(e) = &status.error {
        return vec![format!("Error: {e}")];
    }
    status
        .streams
        .iter()
        .map(|s| {
            let (kind, name) = s.label.split_once(' ').unwrap_or(("", &s.label));
            let (kind, bad) = if kind == "send" { ("Envío", "fallidos") } else { ("Recepción", "perdidos") };
            let detail = if s.detail == "waiting" { "esperando".into() } else { translate(&s.detail) };
            format!("{kind} {name}: {detail} ({} paquetes, {} {bad})", s.packets, s.lost)
        })
        .collect()
}

/// The service reports in English, for the command line.
pub fn translate(detail: &str) -> String {
    if detail == "waiting" {
        return String::new();
    }
    detail
        .replace(" ch, from ", " canales, desde ")
        .replace(" ch, to ", " canales, hacia ")
        .replace("cannot resolve ", "no se puede resolver ")
}

#[cfg(target_os = "linux")]
enum Action {
    Open,
    Quit,
}

#[cfg(target_os = "linux")]
struct Tray {
    lines: Vec<String>,
    actions: mpsc::Sender<Action>,
}

#[cfg(target_os = "linux")]
impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "vban-desktop".into()
    }

    fn title(&self) -> String {
        "VBAN".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        const SIZE: i32 = 32;
        let mut data = Vec::new();
        for y in 0..SIZE {
            for x in 0..SIZE {
                let d = ((x as f32 - 15.5).powi(2) + (y as f32 - 15.5).powi(2)).sqrt();
                // ARGB: a blue disc with gold rings.
                data.extend_from_slice(&match d {
                    d if d > 16.0 => [0, 0, 0, 0],
                    d if d < 4.0 || (8.0..10.0).contains(&d) || (13.0..15.0).contains(&d) => [255, 255, 215, 0],
                    _ => [255, 30, 144, 255],
                });
            }
        }
        vec![ksni::Icon { width: SIZE, height: SIZE, data }]
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let mut menu: Vec<ksni::MenuItem<Self>> = self
            .lines
            .iter()
            .map(|l| StandardItem { label: l.replace('_', "__"), enabled: false, ..Default::default() }.into())
            .collect();
        menu.push(ksni::MenuItem::Separator);
        menu.push(
            StandardItem {
                label: "Abrir VBAN…".into(),
                activate: Box::new(|t: &mut Self| {
                    let _ = t.actions.send(Action::Open);
                }),
                ..Default::default()
            }
            .into(),
        );
        menu.push(
            StandardItem {
                label: "Salir".into(),
                activate: Box::new(|t: &mut Self| {
                    let _ = t.actions.send(Action::Quit);
                }),
                ..Default::default()
            }
            .into(),
        );
        menu
    }
}

pub(crate) fn sibling(name: &str) -> PathBuf {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    match std::env::current_exe() {
        Ok(exe) if exe.with_file_name(&name).exists() => exe.with_file_name(&name),
        _ => name.into(),
    }
}

/// The service, when this process is the one that started it. Dropping stops it.
#[derive(Default)]
pub struct Daemon(Option<Child>);

impl Daemon {
    pub fn start(&mut self) {
        if self.running() {
            return;
        }
        let mut cmd = Command::new(sibling("vband"));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        match cmd.spawn() {
            Ok(child) => self.0 = Some(child),
            Err(e) => eprintln!("no se pudo iniciar vband: {e}"),
        }
    }

    /// Also collects a finished child so it does not linger as a zombie.
    pub(crate) fn running(&mut self) -> bool {
        self.0.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None)))
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        if self.running() {
            if let Some(child) = &mut self.0 {
                #[cfg(windows)]
                {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_file(vban_common::status_path());
                }
                #[cfg(not(windows))]
                {
                    // SIGTERM, so the daemon removes its nodes and status file itself.
                    let _ = Command::new("kill").arg(child.id().to_string()).status();
                    let _ = child.wait();
                }
            }
        }
    }
}

#[cfg(windows)]
fn tray(open_window: bool) -> Result<(), String> {
    tray_win::run(open_window)
}

#[cfg(target_os = "linux")]
fn tray(open_window: bool) -> Result<(), String> {
    let (actions, inbox) = mpsc::channel();
    let tray = Tray { lines: status_lines(read_status().as_ref()), actions };
    let handle = match tray.spawn() {
        Ok(handle) => handle,
        // Plain GNOME has no tray: the window alone is still a complete application.
        Err(e) => {
            eprintln!("sin icono de bandeja ({e}); abro la ventana");
            return window::run(true);
        }
    };

    // Start the service unless one is already running (for example from systemd).
    let mut daemon = Daemon::default();
    if read_status().is_none() {
        daemon.start();
    }
    let open = || Command::new(sibling("vban-tray")).args(["window", "--no-start"]).spawn();
    let mut window: Option<Child> = if open_window { open().ok() } else { None };

    loop {
        match inbox.recv_timeout(Duration::from_secs(1)) {
            Ok(Action::Open) => {
                if !window.as_mut().is_some_and(|w| matches!(w.try_wait(), Ok(None))) {
                    match open() {
                        Ok(child) => window = Some(child),
                        Err(e) => eprintln!("no se pudo abrir la ventana: {e}"),
                    }
                }
            }
            Ok(Action::Quit) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Some(w) = &mut window {
                    let _ = w.try_wait();
                }
                daemon.running();
                let lines = status_lines(read_status().as_ref());
                if handle.update(|t| t.lines = lines).is_none() {
                    break;
                }
            }
        }
    }

    handle.shutdown().wait();
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => tray(true),
        ["--minimized"] => tray(false),
        ["window"] => window::run(true),
        ["window", "--no-start"] => window::run(false),
        _ => Err("uso: vban-tray [--minimized | window]".into()),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
