//! Configuration editor.

use std::path::PathBuf;
use std::time::Duration;

use eframe::egui;
use vban_common::{config_path, Config, Receive, ReceiveMode, Send, MAX_CHANNELS};
use vban_proto::{SampleFormat, SAMPLE_RATES};

use crate::{read_status, status_lines};

struct Editor {
    path: PathBuf,
    config: Config,
    message: String,
}

pub fn run() -> Result<(), String> {
    let path = config_path();
    let (config, message) = match path.exists() {
        false => (Config::default(), String::new()),
        true => match Config::load(&path) {
            Ok(c) => (c, String::new()),
            Err(e) => (Config::default(), format!("No se pudo leer la configuración: {e}")),
        },
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 560.0]),
        ..Default::default()
    };
    let editor = Editor { path, config, message };
    eframe::run_native("VBAN - Configuración", options, Box::new(|_| Ok(Box::new(editor)))).map_err(|e| e.to_string())
}

fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.label(label);
    add(ui);
    ui.end_row();
}

fn receive_form(ui: &mut egui::Ui, r: &mut Receive) {
    row(ui, "Nombre del stream", |ui| {
        ui.add(egui::TextEdit::singleline(&mut r.stream).char_limit(16));
    });
    row(ui, "Solo desde (IP o host)", |ui| {
        ui.add(egui::TextEdit::singleline(&mut r.from).hint_text("cualquiera"));
    });
    row(ui, "Salida", |ui| {
        ui.horizontal(|ui| {
            ui.radio_value(&mut r.mode, ReceiveMode::Source, "Micrófono virtual");
            ui.radio_value(&mut r.mode, ReceiveMode::Playback, "Altavoces");
        });
    });
    row(ui, "Búfer", |ui| {
        ui.add(egui::Slider::new(&mut r.latency_ms, 5..=2000).logarithmic(true).suffix(" ms"));
    });
}

fn send_form(ui: &mut egui::Ui, s: &mut Send, id: usize) {
    row(ui, "Nombre del stream", |ui| {
        ui.add(egui::TextEdit::singleline(&mut s.stream).char_limit(16));
    });
    row(ui, "Destino", |ui| {
        ui.add(egui::TextEdit::singleline(&mut s.to).hint_text("host o host:puerto"));
    });
    row(ui, "Frecuencia", |ui| {
        egui::ComboBox::from_id_salt(("rate", id)).selected_text(format!("{} Hz", s.rate)).show_ui(ui, |ui| {
            let mut rates = SAMPLE_RATES;
            rates.sort_unstable();
            for rate in rates {
                ui.selectable_value(&mut s.rate, rate, format!("{rate} Hz"));
            }
        });
    });
    row(ui, "Canales", |ui| {
        ui.add(egui::DragValue::new(&mut s.channels).range(1..=MAX_CHANNELS));
    });
    row(ui, "Formato", |ui| {
        egui::ComboBox::from_id_salt(("format", id)).selected_text(s.format.as_str()).show_ui(ui, |ui| {
            for f in SampleFormat::ALL {
                let name = format!("{f:?}").to_lowercase();
                ui.selectable_value(&mut s.format, name.clone(), name);
            }
        });
    });
}

/// A list of removable stream cards followed by an "add" button.
fn list<T: Default>(ui: &mut egui::Ui, title: &str, items: &mut Vec<T>, form: impl Fn(&mut egui::Ui, &mut T, usize)) {
    ui.separator();
    ui.heading(title);
    let mut remove = None;
    for (i, item) in items.iter_mut().enumerate() {
        ui.push_id((title, i), |ui| {
            ui.group(|ui| {
                egui::Grid::new("fields").num_columns(2).show(ui, |ui| form(ui, item, i));
                if ui.button("Quitar").clicked() {
                    remove = Some(i);
                }
            });
        });
    }
    if let Some(i) = remove {
        items.remove(i);
    }
    if ui.button(format!("Añadir {}", title.to_lowercase())).clicked() {
        items.push(T::default());
    }
}

impl eframe::App for Editor {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for line in status_lines(read_status().as_ref()) {
                    ui.label(line);
                }
                ui.separator();
                let c = &mut self.config;
                egui::Grid::new("general").num_columns(2).show(ui, |ui| {
                    row(ui, "Nombre del equipo", |ui| {
                        ui.text_edit_singleline(&mut c.name);
                    });
                    row(ui, "Puerto UDP", |ui| {
                        ui.add(egui::DragValue::new(&mut c.port).range(1..=65535));
                    });
                    row(ui, "Visible en la red", |ui| {
                        ui.checkbox(&mut c.discoverable, "responder a ping VBAN");
                    });
                });
                list(ui, "Recepción", &mut c.receive, |ui, r, _| receive_form(ui, r));
                list(ui, "Envío", &mut c.send, send_form);
                ui.separator();
                if ui.button("Guardar y aplicar").clicked() {
                    self.message = match self.config.save(&self.path) {
                        Ok(()) => "Guardado. El servicio aplica los cambios solo.".into(),
                        Err(e) => e,
                    };
                }
                ui.label(&self.message);
            });
        });
    }
}
