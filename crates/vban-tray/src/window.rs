//! The application window: "Enviar" and "Recibir".

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use eframe::egui;
use vban_common::discover::{discover, hostname};
use vban_common::{
    config_path, read_status, Config, DeviceKind, Receive, ReceiveMode, Send, Status, StreamStatus, MAX_CHANNELS,
};
use vban_proto::{SampleFormat, SAMPLE_RATES};

use crate::Daemon;

/// (address, host name) pairs.
type Found = Vec<(String, String)>;

#[derive(PartialEq)]
enum Tab {
    Send,
    Receive,
}

struct App {
    path: PathBuf,
    /// What is on disk, and what is being edited.
    saved: Config,
    config: Config,
    tab: Tab,
    message: String,
    daemon: Daemon,
    search: Option<mpsc::Receiver<Result<Found, String>>>,
    /// (address, host name) of devices that answered the last search.
    found: Found,
}

/// `start_service` is false when the tray opens us: it already takes care of that.
pub fn run(start_service: bool) -> Result<(), String> {
    let path = config_path();
    let (config, message) = match path.exists() {
        false => (Config::default(), String::new()),
        true => match Config::load(&path) {
            Ok(c) => (c, String::new()),
            Err(e) => (Config::default(), format!("No se pudo leer la configuración: {e}")),
        },
    };
    // Without a tray nobody else starts the service. It stops with the window.
    let mut daemon = Daemon::default();
    if start_service && read_status().is_none() {
        daemon.start();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 620.0]),
        ..Default::default()
    };
    let tab = if config.send.is_empty() { Tab::Receive } else { Tab::Send };
    let app = App { path, saved: config.clone(), config, tab, message, daemon, search: None, found: Vec::new() };
    eframe::run_native("VBAN", options, Box::new(|_| Ok(Box::new(app)))).map_err(|e| e.to_string())
}

fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.label(label);
    add(ui);
    ui.end_row();
}

/// Peak meter over a 60 dB range, plus the state of the stream.
fn meter(ui: &mut egui::Ui, status: Option<&StreamStatus>) {
    let Some(s) = status else {
        ui.weak("Sin datos del servicio");
        return;
    };
    let level = if s.level > 0.0 { ((20.0 * s.level.log10() + 60.0) / 60.0).clamp(0.0, 1.0) } else { 0.0 };
    ui.add(egui::ProgressBar::new(level).desired_width(360.0).desired_height(8.0));
    let state = match (s.active, level > 0.0) {
        (false, _) => "Esperando",
        (true, false) => "Activo, pero es silencio",
        (true, true) => "Activo, con audio",
    };
    let detail = crate::translate(&s.detail);
    ui.small(format!("{state}. {detail}  Paquetes: {}  Perdidos o fallidos: {}", s.packets, s.lost));
}

/// Choose one of `options` (value, label). A saved value that is not present stays selectable.
fn choose(ui: &mut egui::Ui, id: (&str, usize), value: &mut String, options: &[(String, String)]) {
    let shown = options.iter().find(|o| o.0 == *value).map(|o| o.1.clone());
    let shown = shown.unwrap_or_else(|| format!("No disponible: {value}"));
    egui::ComboBox::from_id_salt(id).width(300.0).selected_text(shown).show_ui(ui, |ui| {
        for (v, label) in options {
            ui.selectable_value(value, v.clone(), label);
        }
    });
}

fn capture_options(status: &Status) -> Vec<(String, String)> {
    #[cfg(windows)]
    let default_label = "Lo que suena (salida predeterminada)".to_string();
    #[cfg(not(windows))]
    let default_label = "Salida virtual VBAN (elígela en los ajustes de sonido)".to_string();
    let mut options = vec![(String::new(), default_label)];
    for d in &status.devices {
        options.push(match d.kind {
            DeviceKind::Output => (format!("monitor:{}", d.name), format!("Lo que suena en: {}", d.description)),
            DeviceKind::Input => (format!("source:{}", d.name), format!("Micrófono: {}", d.description)),
        });
    }
    options
}

fn output_options(status: &Status) -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Salida predeterminada".to_string())];
    let outputs = status.devices.iter().filter(|d| d.kind == DeviceKind::Output);
    options.extend(outputs.map(|d| (d.name.clone(), d.description.clone())));
    options
}

impl App {
    fn save(&mut self) {
        self.message = match self.config.save(&self.path) {
            Ok(()) => {
                self.saved = self.config.clone();
                String::new()
            }
            Err(e) => e,
        };
    }

    fn send_tab(&mut self, ui: &mut egui::Ui, status: &Status) {
        let captures = capture_options(status);
        let mut remove = None;
        let mut search = false;
        for (i, s) in self.config.send.iter_mut().enumerate() {
            ui.group(|ui| {
                egui::Grid::new(("send", i)).num_columns(2).show(ui, |ui| {
                    row(ui, "Capturar", |ui| choose(ui, ("capture", i), &mut s.capture, &captures));
                    row(ui, "Destino", |ui| {
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut s.to).hint_text("IP o nombre[:puerto]"));
                            if !self.found.is_empty() {
                                ui.menu_button("Encontrados", |ui| {
                                    for (ip, host) in &self.found {
                                        if ui.button(format!("{host} ({ip})")).clicked() {
                                            s.to = ip.clone();
                                            ui.close();
                                        }
                                    }
                                });
                            }
                            search |= ui.add_enabled(self.search.is_none(), egui::Button::new("Buscar")).clicked();
                        });
                    });
                    row(ui, "Nombre", |ui| {
                        ui.add(egui::TextEdit::singleline(&mut s.stream).char_limit(16));
                    });
                });
                ui.push_id(("advanced", i), |ui| {
                    ui.collapsing("Formato", |ui| {
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("rate").selected_text(format!("{} Hz", s.rate)).show_ui(
                                ui,
                                |ui| {
                                    let mut rates = SAMPLE_RATES;
                                    rates.sort_unstable();
                                    for r in rates {
                                        ui.selectable_value(&mut s.rate, r, format!("{r} Hz"));
                                    }
                                },
                            );
                            ui.add(egui::DragValue::new(&mut s.channels).range(1..=MAX_CHANNELS).suffix(" canales"));
                            let formats: Vec<_> = SampleFormat::ALL
                                .iter()
                                .map(|f| format!("{f:?}").to_lowercase())
                                .map(|f| (f.clone(), f))
                                .collect();
                            choose(ui, ("format", i), &mut s.format, &formats);
                        });
                    });
                });
                // The service lists the saved receive streams first, then the saved sends.
                let saved = self.saved.send.iter().position(|x| x.stream == s.stream);
                meter(ui, saved.and_then(|n| status.streams.get(self.saved.receive.len() + n)));
                if ui.button("Dejar de enviar").clicked() {
                    remove = Some(i);
                }
            });
        }
        if search {
            let (tx, rx) = mpsc::channel();
            self.search = Some(rx);
            self.message = "Buscando en la red local…".into();
            std::thread::spawn(move || {
                let result = discover("")
                    .map(|found| found.into_iter().map(|(addr, i)| (addr.ip().to_string(), i.host)).collect());
                let _ = tx.send(result);
            });
        }
        if let Some(i) = remove {
            self.config.send.remove(i);
            self.save();
        }
        if ui.button("Añadir envío").clicked() {
            let mut name = hostname();
            name.retain(|c| c.is_ascii_graphic());
            name.truncate(14);
            if name.is_empty() {
                name = "Stream".into();
            }
            if self.config.send.iter().any(|s| s.stream == name) {
                name = format!("{name}-{}", self.config.send.len() + 1);
            }
            self.config.send.push(Send { stream: name, ..Default::default() });
        }
    }

    fn receive_tab(&mut self, ui: &mut egui::Ui, status: &Status) {
        ui.strong("Llegando ahora");
        let waiting: Vec<_> = status.incoming.iter().filter(|i| !i.accepted).collect();
        if waiting.is_empty() {
            ui.weak("Ningún stream nuevo. Envía a la IP de este equipo.");
        }
        for i in waiting {
            ui.horizontal(|ui| {
                ui.label(format!("{} desde {} ({} Hz, {} canales)", i.stream, i.from, i.rate, i.channels));
                if ui.button("Recibir este").clicked() {
                    self.config.receive.retain(|r| r.stream != i.stream);
                    let r = Receive { stream: i.stream.clone(), from: i.from.clone(), ..Default::default() };
                    self.config.receive.push(r);
                    self.save();
                }
            });
        }
        ui.separator();
        let outputs = output_options(status);
        let mut remove = None;
        for (i, r) in self.config.receive.iter_mut().enumerate() {
            ui.group(|ui| {
                egui::Grid::new(("receive", i)).num_columns(2).show(ui, |ui| {
                    row(ui, "Nombre", |ui| {
                        ui.add(egui::TextEdit::singleline(&mut r.stream).char_limit(16));
                    });
                    row(ui, "Solo desde", |ui| {
                        ui.add(egui::TextEdit::singleline(&mut r.from).hint_text("cualquiera"));
                    });
                    #[cfg(not(windows))]
                    row(ui, "Entregar como", |ui| {
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut r.mode, ReceiveMode::Playback, "Sonido en una salida");
                            ui.radio_value(&mut r.mode, ReceiveMode::Source, "Micrófono virtual");
                        });
                    });
                    if cfg!(windows) || r.mode == ReceiveMode::Playback {
                        row(ui, "Salida", |ui| choose(ui, ("output", i), &mut r.output, &outputs));
                    }
                    row(ui, "Búfer", |ui| {
                        ui.add(egui::Slider::new(&mut r.latency_ms, 5..=2000).logarithmic(true).suffix(" ms"));
                    });
                });
                let saved = self.saved.receive.iter().position(|x| x.stream == r.stream && x.from == r.from);
                meter(ui, saved.and_then(|n| status.streams.get(n)));
                if ui.button("Dejar de recibir").clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            self.config.receive.remove(i);
            self.save();
        }
        if ui.button("Añadir a mano").clicked() {
            let stream = format!("Stream{}", self.config.receive.len() + 1);
            self.config.receive.push(Receive { stream, ..Default::default() });
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().request_repaint_after(Duration::from_millis(200));
        if let Some(result) = self.search.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.search = None;
            self.message = match result {
                Ok(found) => {
                    self.found = found;
                    match self.found.len() {
                        0 => "Nadie respondió. Por VPN o internet escribe la IP a mano.".into(),
                        n => format!("Respondieron {n}: elígelo en \"Encontrados\"."),
                    }
                }
                Err(e) => e,
            };
        }
        let status = read_status();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Send, "Enviar");
                ui.selectable_value(&mut self.tab, Tab::Receive, "Recibir");
                ui.separator();
                match &status {
                    Some(s) if s.error.is_none() => {
                        ui.label(format!("Servicio activo, puerto UDP {}", self.saved.port));
                    }
                    Some(_) => {
                        ui.colored_label(ui.visuals().error_fg_color, "Servicio con error");
                    }
                    None => {
                        ui.label("Servicio detenido");
                        if ui.button("Iniciar").clicked() {
                            self.daemon.start();
                        }
                    }
                }
            });
            if let Some(e) = status.as_ref().and_then(|s| s.error.as_ref()) {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
            ui.separator();
            let status = status.clone().unwrap_or_default();
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.tab {
                    Tab::Send => self.send_tab(ui, &status),
                    Tab::Receive => self.receive_tab(ui, &status),
                }
                ui.separator();
                ui.collapsing("Ajustes", |ui| {
                    egui::Grid::new("general").num_columns(2).show(ui, |ui| {
                        row(ui, "Nombre del equipo", |ui| {
                            ui.text_edit_singleline(&mut self.config.name);
                        });
                        row(ui, "Puerto UDP", |ui| {
                            ui.add(egui::DragValue::new(&mut self.config.port).range(1..=65535));
                        });
                        row(ui, "Visible en la red", |ui| {
                            ui.checkbox(&mut self.config.discoverable, "responder a búsquedas");
                        });
                    });
                });
                if self.config != self.saved {
                    ui.horizontal(|ui| {
                        if ui.button("Aplicar cambios").clicked() {
                            self.save();
                        }
                        if ui.button("Descartar").clicked() {
                            self.config = self.saved.clone();
                            self.message.clear();
                        }
                    });
                }
                ui.label(&self.message);
            });
        });
    }
}
