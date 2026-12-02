//! Windows system tray icon using `tray-icon` and a hidden `winit` message loop.

use std::process::{Child, Command};
use std::time::{Duration, Instant};

use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use vban_common::read_status;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

use crate::{sibling, status_lines, window, Daemon};

const OPEN_ID: &str = "open";
const QUIT_ID: &str = "quit";

fn build_icon() -> Result<Icon, String> {
    const SIZE: u32 = 32;
    let mut data = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let d = ((x as f32 - 15.5).powi(2) + (y as f32 - 15.5).powi(2)).sqrt();
            // RGBA: a blue disc with gold rings.
            data.extend_from_slice(&match d {
                d if d > 16.0 => [0, 0, 0, 0],
                d if d < 4.0 || (8.0..10.0).contains(&d) || (13.0..15.0).contains(&d) => [255, 215, 0, 255],
                _ => [30, 144, 255, 255],
            });
        }
    }
    Icon::from_rgba(data, SIZE, SIZE).map_err(|e| e.to_string())
}

fn build_menu(lines: &[String]) -> Menu {
    let menu = Menu::new();
    for line in lines {
        let item = MenuItem::new(line, false, None);
        let _ = menu.append(&item);
    }
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&MenuItem::with_id(MenuId::new(OPEN_ID), "Abrir VBAN…", true, None));
    let _ = menu.append(&MenuItem::with_id(MenuId::new(QUIT_ID), "Salir", true, None));
    menu
}

struct TrayApp {
    tray: Option<TrayIcon>,
    lines: Vec<String>,
    daemon: Daemon,
    child_window: Option<Child>,
    last_poll: Instant,
}

impl TrayApp {
    fn open_window(&mut self) {
        if !self.child_window.as_mut().is_some_and(|w| matches!(w.try_wait(), Ok(None))) {
            match Command::new(sibling("vban-tray")).args(["window", "--no-start"]).spawn() {
                Ok(child) => self.child_window = Some(child),
                Err(e) => eprintln!("no se pudo abrir la ventana: {e}"),
            }
        }
    }
}

impl ApplicationHandler for TrayApp {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

    fn window_event(&mut self, _event_loop: &ActiveEventLoop, _id: WindowId, _event: WindowEvent) {}

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id.0 == OPEN_ID {
                self.open_window();
            } else if ev.id.0 == QUIT_ID {
                self.tray = None;
                event_loop.exit();
                return;
            }
        }
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if matches!(
                ev,
                TrayIconEvent::DoubleClick { button: MouseButton::Left, .. }
                    | TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
            ) {
                self.open_window();
            }
        }
        if self.last_poll.elapsed() >= Duration::from_secs(1) {
            self.last_poll = Instant::now();
            if let Some(w) = &mut self.child_window {
                let _ = w.try_wait();
            }
            self.daemon.running();
            let lines = status_lines(read_status().as_ref());
            if lines != self.lines {
                if let Some(tray) = &self.tray {
                    tray.set_menu(Some(Box::new(build_menu(&lines))));
                }
                self.lines = lines;
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(100)));
    }
}

pub fn run(open_window: bool) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    let lines = status_lines(read_status().as_ref());
    let icon = build_icon()?;
    let tray = match TrayIconBuilder::new()
        .with_id("vban-desktop")
        .with_tooltip("VBAN")
        .with_icon(icon)
        .with_menu(Box::new(build_menu(&lines)))
        .with_menu_on_left_click(false)
        .build()
    {
        Ok(tray) => tray,
        Err(e) => {
            eprintln!("sin icono de bandeja ({e}); abro la ventana");
            return window::run(true);
        }
    };

    let mut daemon = Daemon::default();
    if read_status().is_none() {
        daemon.start();
    }
    let mut app = TrayApp { tray: Some(tray), lines, daemon, child_window: None, last_poll: Instant::now() };
    if open_window {
        app.open_window();
    }
    event_loop.run_app(&mut app).map_err(|e| e.to_string())
}
