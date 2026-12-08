use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Default, Serialize, Deserialize)]
struct SavedState {
    notes: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Calculator,
    Notes,
}

struct CapyLinux {
    page: Page,
    expression: String,
    calc_result: String,
    notes: String,
    notice: String,
}

impl CapyLinux {
    fn new() -> Self {
        let notes = state_path()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<SavedState>(&bytes).ok())
            .map(|state| state.notes)
            .unwrap_or_default();
        Self {
            page: Page::Home,
            expression: String::new(),
            calc_result: String::new(),
            notes,
            notice: String::from("Ready"),
        }
    }

    fn save_notes(&mut self) {
        let Some(path) = state_path() else {
            self.notice = String::from("Could not find a home directory for app data.");
            return;
        };
        let Some(parent) = path.parent() else { return };
        let result = fs::create_dir_all(parent).and_then(|()| {
            let data = serde_json::to_vec_pretty(&SavedState {
                notes: self.notes.clone(),
            })
            .map_err(std::io::Error::other)?;
            fs::write(path, data)
        });
        self.notice = match result {
            Ok(()) => String::from("Notes saved on this device."),
            Err(error) => format!("Could not save notes: {error}"),
        };
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.heading("🦫 CapyOS");
        ui.label(egui::RichText::new("LINUX · PREVIEW").small().weak());
        ui.add_space(22.0);
        for (page, label) in [
            (Page::Home, "⌂  Home"),
            (Page::Calculator, "＋  Calculator"),
            (Page::Notes, "▤  Notes"),
        ] {
            if ui.selectable_label(self.page == page, label).clicked() {
                self.page = page;
            }
            ui.add_space(5.0);
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.label(egui::RichText::new(&self.notice).small().weak());
        });
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        ui.heading("A small island for your Linux desktop.");
        ui.label("The native Linux edition is being built as a separate desktop app.");
        ui.add_space(20.0);
        ui.horizontal_wrapped(|ui| {
            feature_card(ui, "Calculator", "Fast local calculations");
            feature_card(ui, "Notes", "Private notes stored on this device");
        });
        ui.add_space(20.0);
        ui.label(egui::RichText::new("Linux support status").strong());
        ui.label(
            "This preview does not use Wine. It runs as a native Linux window on X11 and Wayland.",
        );
        ui.label("More Windows edition features will appear here as their Linux replacements are implemented.");
    }

    fn calculator(&mut self, ui: &mut egui::Ui) {
        ui.heading("Calculator");
        ui.label("Calculations run locally; no network connection is used.");
        ui.add_space(12.0);
        let response = ui.add(
            egui::TextEdit::singleline(&mut self.expression)
                .hint_text("Example: (12 + 8) * 3 / 2")
                .desired_width(f32::INFINITY),
        );
        if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
            self.calculate();
        }
        ui.horizontal(|ui| {
            if ui.button("Calculate").clicked() {
                self.calculate();
            }
            if ui.button("Clear").clicked() {
                self.expression.clear();
                self.calc_result.clear();
            }
        });
        if !self.calc_result.is_empty() {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(&self.calc_result).size(24.0).strong());
        }
    }

    fn calculate(&mut self) {
        self.calc_result = match meval::eval_str(&self.expression) {
            Ok(value) if value.is_finite() => value.to_string(),
            Ok(_) => String::from("Result is not a finite number."),
            Err(error) => format!("Check the expression: {error}"),
        };
    }

    fn notes(&mut self, ui: &mut egui::Ui) {
        ui.heading("Notes");
        ui.label("Saved locally in your CapyOS app data folder.");
        ui.add_space(10.0);
        ui.add(
            egui::TextEdit::multiline(&mut self.notes)
                .desired_width(f32::INFINITY)
                .desired_rows(18)
                .hint_text("Write something down…"),
        );
        if ui.button("Save notes").clicked() {
            self.save_notes();
        }
    }
}

impl eframe::App for CapyLinux {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.horizontal(|ui| {
            let height = ui.available_height();
            ui.allocate_ui_with_layout(
                egui::vec2(188.0, height),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| self.sidebar(ui),
            );
            ui.separator();
            ui.vertical(|ui| match self.page {
                Page::Home => self.home(ui),
                Page::Calculator => self.calculator(ui),
                Page::Notes => self.notes(ui),
            });
        });
    }
}

fn feature_card(ui: &mut egui::Ui, title: &str, description: &str) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(210.0);
        ui.label(egui::RichText::new(title).strong());
        ui.label(description);
    });
}

fn state_path() -> Option<PathBuf> {
    dirs::data_dir().map(|directory| directory.join("capyos").join("state.json"))
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 620.0])
            .with_min_inner_size([680.0, 480.0])
            .with_title("CapyOS for Linux"),
        ..Default::default()
    };
    eframe::run_native(
        "CapyOS for Linux",
        options,
        Box::new(|_creation_context| Ok(Box::new(CapyLinux::new()))),
    )
}
