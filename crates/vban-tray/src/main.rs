//! Tray icon (`vban-tray`) and configuration window (`vban-tray config`). Both only
//! talk to the daemon through its config and status files, so neither can stop audio
//! by crashing.

mod window;

use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use ksni::blocking::TrayMethods;
use ksni::menu::StandardItem;
use vban_common::{status_path, Status};

pub fn read_status() -> Option<Status> {
    let path = status_path();
    // The daemon rewrites it every second, so an old file means it is gone.
    let age = SystemTime::now().duration_since(std::fs::metadata(&path).ok()?.modified().ok()?);
    if age.unwrap_or_default() > Duration::from_secs(4) {
        return None;
    }
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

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
            let detail = if s.detail == "waiting" { "esperando" } else { &s.detail };
            format!("{kind} {name}: {detail} ({} paquetes, {} {bad})", s.packets, s.lost)
        })
        .collect()
}

enum Action {
    Configure,
    Quit,
}

struct Tray {
    lines: Vec<String>,
    actions: mpsc::Sender<Action>,
}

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
                label: "Configurar…".into(),
                activate: Box::new(|t: &mut Self| {
                    let _ = t.actions.send(Action::Configure);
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

fn sibling(name: &str) -> PathBuf {
    match std::env::current_exe() {
        Ok(exe) if exe.with_file_name(name).exists() => exe.with_file_name(name),
        _ => name.into(),
    }
}

fn tray() -> Result<(), String> {
    let (actions, inbox) = mpsc::channel();
    let handle = Tray { lines: status_lines(read_status().as_ref()), actions }
        .spawn()
        .map_err(|e| format!("no se pudo crear el icono de bandeja: {e}"))?;

    // Start the daemon unless one is already running (for example from systemd).
    let mut daemon: Option<Child> = match read_status() {
        Some(_) => None,
        None => Some(Command::new(sibling("vband")).spawn().map_err(|e| format!("no se pudo iniciar vband: {e}"))?),
    };
    let mut window: Option<Child> = None;

    loop {
        match inbox.recv_timeout(Duration::from_secs(1)) {
            Ok(Action::Configure) => {
                let open = window.as_mut().is_some_and(|w| matches!(w.try_wait(), Ok(None)));
                if !open {
                    match Command::new(sibling("vban-tray")).arg("config").spawn() {
                        Ok(child) => window = Some(child),
                        Err(e) => eprintln!("no se pudo abrir la configuración: {e}"),
                    }
                }
            }
            Ok(Action::Quit) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Collect finished children so they do not linger as zombies.
                if let Some(w) = &mut window {
                    let _ = w.try_wait();
                }
                if let Some(d) = &mut daemon {
                    let _ = d.try_wait();
                }
                let lines = status_lines(read_status().as_ref());
                if handle.update(|t| t.lines = lines).is_none() {
                    break;
                }
            }
        }
    }

    if let Some(mut d) = daemon {
        // SIGTERM, so the daemon removes its nodes and status file itself.
        if matches!(d.try_wait(), Ok(None)) {
            let _ = Command::new("kill").arg(d.id().to_string()).status();
        }
        let _ = d.wait();
    }
    handle.shutdown().wait();
    Ok(())
}

fn main() {
    let result = match std::env::args().nth(1).as_deref() {
        None => tray(),
        Some("config") => window::run(),
        _ => Err("uso: vban-tray [config]".into()),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
