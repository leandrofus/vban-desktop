//! Tauri v2 GUI and cross-platform system tray for VBAN Desktop.
//! Talks to `vband` only through config and status files so UI crashes never stop audio.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State, WindowEvent};
use vban_common::discover::{discover, hostname};
use vban_common::{config_path, read_status, Config, Status, MAX_CHANNELS};
use vban_proto::{SampleFormat, SAMPLE_RATES};

const TRAY_ID: &str = "vban-desktop-tray";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    En,
    Es,
    Ru,
}

fn system_lang() -> Lang {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(key) {
            let lower = val.to_ascii_lowercase();
            if !lower.is_empty() && lower != "c" && lower != "posix" {
                if lower.starts_with("es") {
                    return Lang::Es;
                }
                if lower.starts_with("ru") {
                    return Lang::Ru;
                }
                return Lang::En;
            }
        }
    }
    Lang::En
}

fn resolve_lang(cfg: &Config) -> Lang {
    match cfg.language.trim().to_ascii_lowercase().as_str() {
        "es" => Lang::Es,
        "ru" => Lang::Ru,
        "en" => Lang::En,
        _ => system_lang(),
    }
}

fn sibling(name: &str) -> PathBuf {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    match std::env::current_exe() {
        Ok(exe) if exe.with_file_name(&name).exists() => exe.with_file_name(&name),
        _ => name.into(),
    }
}

/// The `vband` service, when this process started it. Dropping stops it.
#[derive(Default)]
struct Daemon(Option<Child>);

impl Daemon {
    fn start(&mut self) -> Result<(), String> {
        if self.running() {
            return Ok(());
        }
        let mut cmd = Command::new(sibling("vband"));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let child = cmd.spawn().map_err(|e| match system_lang() {
            Lang::Es => format!("No se pudo iniciar vband: {e}"),
            Lang::Ru => format!("Не удалось запустить vband: {e}"),
            Lang::En => format!("Could not start vband: {e}"),
        })?;
        self.0 = Some(child);
        Ok(())
    }

    fn running(&mut self) -> bool {
        self.0.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None)))
    }

    fn stop(&mut self) {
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
                    let _ = Command::new("kill").arg(child.id().to_string()).status();
                    let _ = child.wait();
                }
            }
        }
        self.0 = None;
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        self.stop();
    }
}

struct ManagedDaemon(Mutex<Daemon>);

#[derive(Serialize)]
struct FoundDevice {
    ip: String,
    host: String,
    application: String,
    device: String,
}

#[derive(Serialize)]
struct AppState {
    config: Config,
    config_error: Option<String>,
    status: Option<Status>,
    platform: &'static str,
    hostname: String,
    sample_rates: Vec<u32>,
    sample_formats: Vec<String>,
    max_channels: u16,
}

fn load_config() -> (Config, Option<String>) {
    let path = config_path();
    if !path.exists() {
        return (Config::default(), None);
    }
    match Config::load(&path) {
        Ok(c) => (c, None),
        Err(e) => {
            let msg = match system_lang() {
                Lang::Es => format!("No se pudo leer la configuración: {e}"),
                Lang::Ru => format!("Не удалось прочитать конфигурацию: {e}"),
                Lang::En => format!("Could not read configuration: {e}"),
            };
            (Config::default(), Some(msg))
        }
    }
}

#[tauri::command]
fn get_state() -> AppState {
    let (config, config_error) = load_config();
    let mut rates = SAMPLE_RATES.to_vec();
    rates.sort_unstable();
    let formats = SampleFormat::ALL.iter().map(|f| format!("{f:?}").to_lowercase()).collect();
    AppState {
        config,
        config_error,
        status: read_status(),
        platform: std::env::consts::OS,
        hostname: hostname(),
        sample_rates: rates,
        sample_formats: formats,
        max_channels: MAX_CHANNELS,
    }
}

#[tauri::command]
fn save_config(app: AppHandle, config: Config) -> Result<(), String> {
    config.save(&config_path())?;
    refresh_tray_menu(&app);
    Ok(())
}

#[tauri::command]
fn start_daemon(daemon: State<'_, ManagedDaemon>) -> Result<(), String> {
    let mut d = daemon.0.lock().unwrap_or_else(|e| e.into_inner());
    d.start()
}

#[tauri::command]
async fn discover_devices() -> Result<Vec<FoundDevice>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        discover("").map(|found| {
            found
                .into_iter()
                .map(|(addr, info)| FoundDevice {
                    ip: addr.ip().to_string(),
                    host: info.host,
                    application: info.application,
                    device: info.device,
                })
                .collect()
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

fn tray_signature(cfg: &Config, status: Option<&Status>) -> String {
    let mut sig = String::new();
    sig.push_str(match resolve_lang(cfg) {
        Lang::Es => "lang:es;",
        Lang::Ru => "lang:ru;",
        Lang::En => "lang:en;",
    });
    match status {
        None => sig.push_str("stopped;"),
        Some(s) if s.error.is_some() => {
            sig.push_str("err:");
            sig.push_str(s.error.as_deref().unwrap_or(""));
            sig.push(';');
        }
        Some(_) => sig.push_str(&format!("ok:{};", cfg.port)),
    }
    for (i, r) in cfg.receive.iter().enumerate() {
        let active = status.and_then(|s| s.streams.get(i)).is_some_and(|st| st.active);
        sig.push_str(&format!("r:{}:{}:{};", r.stream, r.enabled, active));
    }
    for (i, s) in cfg.send.iter().enumerate() {
        let active = status.and_then(|st| st.streams.get(cfg.receive.len() + i)).is_some_and(|st| st.active);
        sig.push_str(&format!("s:{}:{}:{};", s.stream, s.enabled, active));
    }
    sig
}

fn build_tray_menu(app: &AppHandle, cfg: &Config, status: Option<&Status>) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    let lang = resolve_lang(cfg);

    let header_text = match (status, lang) {
        (None, Lang::Es) => "Servicio detenido".to_string(),
        (None, Lang::Ru) => "Служба остановлена".to_string(),
        (None, Lang::En) => "Service stopped".to_string(),
        (Some(s), _) if s.error.is_some() => format!("Error: {}", s.error.as_deref().unwrap_or("")),
        (Some(_), Lang::Es) => format!("Servicio activo · UDP {}", cfg.port),
        (Some(_), Lang::Ru) => format!("Служба активна · UDP {}", cfg.port),
        (Some(_), Lang::En) => format!("Service running · UDP {}", cfg.port),
    };
    menu.append(&MenuItem::with_id(app, "status", header_text, false, None::<&str>)?)?;

    if !cfg.receive.is_empty() || !cfg.send.is_empty() {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }

    for (i, r) in cfg.receive.iter().enumerate() {
        let active = status.and_then(|s| s.streams.get(i)).is_some_and(|st| st.active);
        let (prefix, state) = match lang {
            Lang::Es => (
                "Recibir",
                if !r.enabled {
                    "apagado"
                } else if active {
                    "activo"
                } else {
                    "esperando"
                },
            ),
            Lang::Ru => (
                "Приём",
                if !r.enabled {
                    "выкл."
                } else if active {
                    "активен"
                } else {
                    "ожидание"
                },
            ),
            Lang::En => (
                "Receive",
                if !r.enabled {
                    "off"
                } else if active {
                    "active"
                } else {
                    "waiting"
                },
            ),
        };
        let label = format!("{prefix} · {} ({state})", r.stream);
        let item = CheckMenuItem::with_id(app, format!("toggle:receive:{i}"), label, true, r.enabled, None::<&str>)?;
        menu.append(&item)?;
    }

    for (i, s) in cfg.send.iter().enumerate() {
        let active = status.and_then(|st| st.streams.get(cfg.receive.len() + i)).is_some_and(|st| st.active);
        let (prefix, state) = match lang {
            Lang::Es => (
                "Enviar",
                if !s.enabled {
                    "apagado"
                } else if active {
                    "enviando"
                } else {
                    "esperando"
                },
            ),
            Lang::Ru => (
                "Отправка",
                if !s.enabled {
                    "выкл."
                } else if active {
                    "передача"
                } else {
                    "ожидание"
                },
            ),
            Lang::En => (
                "Send",
                if !s.enabled {
                    "off"
                } else if active {
                    "sending"
                } else {
                    "waiting"
                },
            ),
        };
        let label = format!("{prefix} · {} ({state})", s.stream);
        let item = CheckMenuItem::with_id(app, format!("toggle:send:{i}"), label, true, s.enabled, None::<&str>)?;
        menu.append(&item)?;
    }

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    let (open_label, quit_label) = match lang {
        Lang::Es => ("Abrir VBAN Desktop…", "Salir"),
        Lang::Ru => ("Открыть VBAN Desktop…", "Выход"),
        Lang::En => ("Open VBAN Desktop…", "Quit"),
    };
    menu.append(&MenuItem::with_id(app, "open", open_label, true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "quit", quit_label, true, None::<&str>)?)?;
    Ok(menu)
}

fn refresh_tray_menu(app: &AppHandle) {
    let (cfg, _) = load_config();
    let status = read_status();
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_tray_menu(app, &cfg, status.as_ref()) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn toggle_stream_from_tray(app: &AppHandle, id: &str) {
    let mut parts = id.split(':');
    let (Some("toggle"), Some(kind), Some(idx_str)) = (parts.next(), parts.next(), parts.next()) else {
        return;
    };
    let Ok(idx) = idx_str.parse::<usize>() else {
        return;
    };
    let path = config_path();
    let (mut cfg, err) = load_config();
    if err.is_some() {
        return;
    }
    match kind {
        "receive" => {
            if let Some(r) = cfg.receive.get_mut(idx) {
                r.enabled = !r.enabled;
            }
        }
        "send" => {
            if let Some(s) = cfg.send.get_mut(idx) {
                s.enabled = !s.enabled;
            }
        }
        _ => return,
    }
    if cfg.save(&path).is_ok() {
        refresh_tray_menu(app);
    }
}

/// WebKitGTK fails on some Wayland setups ("Error 71", "Failed to create GBM
/// buffer"), so run through XWayland without the DMA-BUF renderer. Variables the
/// user already set win. Must run before GTK starts.
#[cfg(target_os = "linux")]
fn apply_wayland_workarounds() {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return;
    }
    for (key, value) in [("GDK_BACKEND", "x11"), ("WEBKIT_DISABLE_DMABUF_RENDERER", "1")] {
        if std::env::var_os(key).is_none() {
            std::env::set_var(key, value);
        }
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    apply_wayland_workarounds();

    let minimized = std::env::args().any(|a| a == "--minimized");

    let mut initial_daemon = Daemon::default();
    if read_status().is_none() {
        let _ = initial_daemon.start();
    }

    let app = tauri::Builder::default()
        .manage(ManagedDaemon(Mutex::new(initial_daemon)))
        .invoke_handler(tauri::generate_handler![get_state, save_config, start_daemon, discover_devices])
        .setup(move |app| {
            let handle = app.handle().clone();
            let (cfg, _) = load_config();
            let status = read_status();
            let menu = build_tray_menu(&handle, &cfg, status.as_ref())?;
            let icon = Image::from_bytes(include_bytes!("../icons/32x32.png"))?;

            let _tray = TrayIconBuilder::with_id(TRAY_ID)
                .icon(icon)
                .tooltip("VBAN Desktop")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    let id = event.id().as_ref();
                    if id == "open" {
                        show_main_window(app);
                    } else if id == "quit" {
                        if let Some(daemon) = app.try_state::<ManagedDaemon>() {
                            daemon.0.lock().unwrap_or_else(|e| e.into_inner()).stop();
                        }
                        app.exit(0);
                    } else if id.starts_with("toggle:") {
                        toggle_stream_from_tray(app, id);
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if matches!(
                        event,
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } | TrayIconEvent::DoubleClick { button: MouseButton::Left, .. }
                    ) {
                        show_main_window(tray.app_handle());
                    }
                })
                .build(app)?;

            // Keep tray menu checkboxes and service status synced with config/status files.
            let poll_handle = handle.clone();
            std::thread::spawn(move || {
                let mut last_sig = tray_signature(&cfg, status.as_ref());
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                    let (c, _) = load_config();
                    let st = read_status();
                    let sig = tray_signature(&c, st.as_ref());
                    if sig != last_sig {
                        last_sig = sig;
                        if let Some(tray) = poll_handle.tray_by_id(TRAY_ID) {
                            if let Ok(menu) = build_tray_menu(&poll_handle, &c, st.as_ref()) {
                                let _ = tray.set_menu(Some(menu));
                            }
                        }
                    }
                }
            });

            if !minimized {
                show_main_window(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building VBAN Desktop");

    app.run(|_app_handle, _event| {});
}
