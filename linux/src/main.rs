use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::Instant,
};

#[derive(Default, Serialize, Deserialize)]
struct SavedState {
    notes: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Translate,
    Clipboard,
    Media,
    Calculator,
    Notes,
}

struct CapyLinux {
    page: Page,
    source_text: String,
    translated_text: String,
    target_lang: String,
    translate_status: String,
    translate_tx: Sender<Result<String, String>>,
    translate_rx: Receiver<Result<String, String>>,
    clipboard: Option<arboard::Clipboard>,
    clipboard_enabled: bool,
    clipboard_history: Vec<String>,
    clipboard_next_poll: Instant,
    media_tx: Sender<MediaCommand>,
    media_rx: Receiver<MediaSnapshot>,
    media: MediaSnapshot,
    expression: String,
    calc_result: String,
    notes: String,
    notice: String,
}

impl CapyLinux {
    fn new() -> Self {
        let (translate_tx, translate_rx) = mpsc::channel();
        let (media_tx, media_rx) = create_media_worker();
        let notes = state_path()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<SavedState>(&bytes).ok())
            .map(|state| state.notes)
            .unwrap_or_default();
        Self {
            page: Page::Home,
            source_text: String::new(),
            translated_text: String::new(),
            target_lang: String::from("en"),
            translate_status: String::new(),
            translate_tx,
            translate_rx,
            clipboard: None,
            clipboard_enabled: false,
            clipboard_history: Vec::new(),
            clipboard_next_poll: Instant::now(),
            media_tx,
            media_rx,
            media: MediaSnapshot::default(),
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
            (Page::Translate, "文  Translate"),
            (Page::Clipboard, "▣  Clipboard"),
            (Page::Media, "♫  Media"),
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
            feature_card(ui, "Translate", "Translate text on demand");
            feature_card(ui, "Clipboard", "Opt-in, temporary text history");
            feature_card(ui, "Media", "Control MPRIS players");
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

    fn clipboard_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Clipboard history");
        ui.label("History stays in memory and is cleared when CapyOS closes.");
        ui.horizontal(|ui| {
            let label = if self.clipboard_enabled { "Stop watching" } else { "Start watching" };
            if ui.button(label).clicked() {
                if self.clipboard_enabled {
                    self.clipboard_enabled = false;
                } else {
                    match arboard::Clipboard::new() {
                        Ok(clipboard) => {
                            self.clipboard = Some(clipboard);
                            self.clipboard_enabled = true;
                            self.clipboard_next_poll = Instant::now();
                            self.notice = String::from("Clipboard history is on. Only new text is collected while enabled.");
                        }
                        Err(error) => self.notice = format!("Clipboard unavailable: {error}"),
                    }
                }
            }
            if ui.button("Clear history").clicked() {
                self.clipboard_history.clear();
            }
        });
        if self.clipboard_enabled && Instant::now() >= self.clipboard_next_poll {
            self.clipboard_next_poll = Instant::now() + std::time::Duration::from_millis(700);
            if let Some(clipboard) = &mut self.clipboard {
                if let Ok(text) = clipboard.get_text() {
                    if !text.trim().is_empty()
                        && self.clipboard_history.first() != Some(&text)
                        && text.chars().count() <= 10_000
                    {
                        self.clipboard_history.insert(0, text);
                        self.clipboard_history.truncate(30);
                    }
                }
            }
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(700));
        }
        ui.add_space(12.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            let mut selected = None;
            for (index, item) in self.clipboard_history.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(item.chars().take(180).collect::<String>()).monospace(),
                    );
                    if ui.button("Copy").clicked() {
                        selected = Some(index);
                    }
                });
                ui.separator();
            }
            if let Some(index) = selected {
                if let (Some(clipboard), Some(item)) =
                    (&mut self.clipboard, self.clipboard_history.get(index))
                {
                    self.notice = match clipboard.set_text(item.clone()) {
                        Ok(()) => String::from("Copied to clipboard."),
                        Err(error) => format!("Could not copy: {error}"),
                    };
                }
            }
        });
    }

    fn calculate(&mut self) {
        self.calc_result = match meval::eval_str(&self.expression) {
            Ok(value) if value.is_finite() => value.to_string(),
            Ok(_) => String::from("Result is not a finite number."),
            Err(error) => format!("Check the expression: {error}"),
        };
    }

    fn translate(&mut self, ui: &mut egui::Ui) {
        while let Ok(result) = self.translate_rx.try_recv() {
            self.translate_status = match result {
                Ok(text) => {
                    self.translated_text = text;
                    String::from("Translation complete.")
                }
                Err(error) => format!("Translation failed: {error}"),
            };
        }
        ui.heading("Translate");
        ui.label("Text is sent directly to Google Translate. CapyOS does not store or proxy it.");
        ui.horizontal(|ui| {
            ui.label("Translate to");
            ui.add(egui::TextEdit::singleline(&mut self.target_lang).desired_width(80.0));
            ui.label("language code, for example en, ru, zh-CN, kk");
        });
        ui.add(
            egui::TextEdit::multiline(&mut self.source_text)
                .desired_width(f32::INFINITY)
                .desired_rows(7)
                .hint_text("Text to translate…"),
        );
        if ui
            .add_enabled(
                !self.source_text.trim().is_empty()
                    && self.source_text.chars().count() <= 9_000
                    && self.translate_status != "Translating…",
                egui::Button::new("Translate"),
            )
            .clicked()
        {
            let source = self.source_text.clone();
            let lang = self.target_lang.trim().to_owned();
            let tx = self.translate_tx.clone();
            let ctx = ui.ctx().clone();
            self.translate_status = String::from("Translating…");
            thread::spawn(move || {
                let result = request_translation(&source, &lang);
                let _ = tx.send(result);
                ctx.request_repaint();
            });
        }
        if !self.translated_text.is_empty() {
            ui.add_space(12.0);
            ui.label(egui::RichText::new(&self.translated_text).size(18.0));
        }
        if !self.translate_status.is_empty() {
            ui.label(egui::RichText::new(&self.translate_status).small().weak());
        }
        if self.source_text.chars().count() > 9_000 {
            ui.colored_label(
                egui::Color32::LIGHT_RED,
                "Maximum input length is 9,000 characters.",
            );
        }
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

    fn media_page(&mut self, ui: &mut egui::Ui) {
        while let Ok(snapshot) = self.media_rx.try_recv() {
            self.media = snapshot;
        }
        ui.heading("Media controls");
        ui.label("Controls work with MPRIS-compatible players on your desktop D-Bus session.");
        ui.add_space(12.0);
        ui.label(egui::RichText::new(&self.media.title).size(22.0).strong());
        ui.label(&self.media.artist);
        ui.label(format!("{} · {}", self.media.player, self.media.playback));
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button("⏮ Previous").clicked() {
                let _ = self.media_tx.send(MediaCommand::Previous);
            }
            if ui.button("⏯ Play / pause").clicked() {
                let _ = self.media_tx.send(MediaCommand::PlayPause);
            }
            if ui.button("⏭ Next").clicked() {
                let _ = self.media_tx.send(MediaCommand::Next);
            }
            if ui.button("Refresh").clicked() {
                let _ = self.media_tx.send(MediaCommand::Refresh);
            }
        });
        if !self.media.error.is_empty() {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(&self.media.error).small().weak());
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(1));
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
                Page::Translate => self.translate(ui),
                Page::Clipboard => self.clipboard_page(ui),
                Page::Media => self.media_page(ui),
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

#[derive(Clone, Copy)]
enum MediaCommand {
    PlayPause,
    Previous,
    Next,
    Refresh,
}

#[derive(Clone, Default)]
struct MediaSnapshot {
    title: String,
    artist: String,
    player: String,
    playback: String,
    error: String,
}

fn create_media_worker() -> (Sender<MediaCommand>, Receiver<MediaSnapshot>) {
    let (commands_tx, commands_rx) = mpsc::channel();
    let (events_tx, events_rx) = mpsc::channel();
    #[cfg(target_os = "linux")]
    thread::spawn(move || media_worker(commands_rx, events_tx));
    #[cfg(not(target_os = "linux"))]
    {
        drop(commands_rx);
        drop(events_tx);
    }
    (commands_tx, events_rx)
}

#[cfg(target_os = "linux")]
fn media_worker(commands: Receiver<MediaCommand>, events: Sender<MediaSnapshot>) {
    loop {
        match commands.recv_timeout(std::time::Duration::from_secs(1)) {
            Ok(command) => {
                if !matches!(command, MediaCommand::Refresh) {
                    if let Ok(mut finder) = mpris::PlayerFinder::new() {
                        finder.set_player_timeout_ms(1_000);
                        if let Ok(player) = finder.find_active() {
                            let result = match command {
                                MediaCommand::PlayPause => player.play_pause(),
                                MediaCommand::Previous => player.previous(),
                                MediaCommand::Next => player.next(),
                                MediaCommand::Refresh => Ok(()),
                            };
                            if let Err(error) = result {
                                let _ = events.send(MediaSnapshot {
                                    error: format!("Media control failed: {error}"),
                                    ..Default::default()
                                });
                            }
                        }
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if events.send(query_media()).is_err() {
            return;
        }
    }
}

#[cfg(target_os = "linux")]
fn query_media() -> MediaSnapshot {
    let Ok(mut finder) = mpris::PlayerFinder::new() else {
        return MediaSnapshot {
            error: String::from("Desktop D-Bus unavailable."),
            ..Default::default()
        };
    };
    finder.set_player_timeout_ms(1_000);
    let Ok(player) = finder.find_active() else {
        return MediaSnapshot {
            error: String::from("No MPRIS player found. Start a compatible player and refresh."),
            ..Default::default()
        };
    };
    let metadata = player.get_metadata().ok();
    MediaSnapshot {
        title: metadata
            .as_ref()
            .and_then(|metadata| metadata.title())
            .unwrap_or("Nothing playing")
            .to_owned(),
        artist: metadata
            .as_ref()
            .and_then(|metadata| metadata.artists())
            .map(|artists| artists.join(", "))
            .unwrap_or_default(),
        player: player
            .identity()
            .unwrap_or_else(|_| String::from("Media player")),
        playback: player
            .get_playback_status()
            .map(|status| format!("{status:?}"))
            .unwrap_or_default(),
        error: String::new(),
    }
}

fn request_translation(source: &str, target: &str) -> Result<String, String> {
    if target.is_empty()
        || target.len() > 16
        || !target
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
    {
        return Err(String::from("use a language code such as en or zh-CN"));
    }
    if source.chars().count() > 9_000 {
        return Err(String::from("maximum input length is 9,000 characters"));
    }
    let response = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("CapyOS Linux")
        .build()
        .map_err(|error| error.to_string())?
        .post("https://translate.googleapis.com/translate_a/single")
        .query(&[
            ("client", "gtx"),
            ("sl", "auto"),
            ("tl", target),
            ("dt", "t"),
        ])
        .form(&[("q", source)])
        .send()
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json::<serde_json::Value>()
        .map_err(|error| error.to_string())?;
    let segments = response
        .get(0)
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| String::from("unexpected response from Google Translate"))?;
    let translated = segments
        .iter()
        .filter_map(|segment| segment.get(0).and_then(serde_json::Value::as_str))
        .collect::<String>();
    if translated.is_empty() {
        Err(String::from("Google Translate returned no text"))
    } else {
        Ok(translated)
    }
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
