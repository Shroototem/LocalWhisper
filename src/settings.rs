//! The settings window. It runs as its own process, talks to the app over the command socket, and
//! applies every change at once.

use crate::capture::Capture;
use crate::config::{Config, Method};
use crate::daemon::{self, Choice, State};
use crate::hub::{self, Offer};
use crate::keys::Pressed;
use crate::look::{self, Palette, card};
use crate::models::Kind;
use crate::{audio, autostart, editor, keys, pick, stt};
use anyhow::{Result, anyhow};
use eframe::egui::{
    self, Button, ComboBox, DragValue, Event, Frame, Label, Margin, RichText, ScrollArea, Stroke,
    TextEdit, Ui, ViewportBuilder,
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::Thread;
use std::time::{Duration, Instant};

const SIZE: [f32; 2] = [800.0, 690.0];
const FIELD: f32 = 230.0;

pub fn run() -> Result<()> {
    let state = fetch()?;
    // The app says so when it quits. If it just disappears, it may have crashed and be back soon,
    // see `poll`.
    std::thread::spawn(|| {
        if std::io::stdin()
            .lines()
            .map_while(Result::ok)
            .any(|l| l == "quit")
        {
            crate::quit(0);
        }
    });
    let viewport = ViewportBuilder::default()
        .with_app_id("localwhisper")
        .with_inner_size(SIZE)
        .with_min_inner_size([620.0, 380.0]);
    // Linux takes it from the desktop entry.
    #[cfg(windows)]
    let viewport = {
        let size = 64;
        let pixels = crate::icon::draw(size, crate::icon::Look::Ready);
        viewport.with_icon(egui::IconData {
            rgba: pixels.straight().flatten().collect(),
            width: size,
            height: size,
        })
    };
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "LocalWhisper settings",
        options,
        Box::new(|cc| {
            let palette = look::apply(&cc.egui_ctx);
            Ok(Box::new(App::new(state, palette, &cc.egui_ctx)))
        }),
    )
    .map_err(|e| anyhow!("{e}"))
}

fn fetch() -> Result<State> {
    Ok(serde_json::from_str(&daemon::send("state")?)?)
}

/// Fresh news from the app, and how many changes had been sent when it was asked for.
type News = Arc<Mutex<Option<(u64, State)>>>;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    General,
    Models,
    Text,
}

/// Setting a new dictation key by pressing it.
enum Recording {
    Off,
    Asked,
    Listening(Capture),
    /// The key belongs to another program.
    Taken {
        key: String,
        holder: String,
    },
}

struct App {
    page: Page,
    palette: Palette,
    recording: Recording,
    state: State,
    /// What the widgets show. Differences from `state.config` are sent to the app.
    draft: Config,
    vocabulary: String,
    /// The system prompt as shown, also if it is the built-in one.
    prompt: String,
    replacements: Vec<(String, String)>,
    microphones: Arc<Mutex<Vec<String>>>,
    /// What went wrong in a background thread.
    trouble: Arc<Mutex<Option<String>>>,
    /// Asking whether to delete this model.
    deleting: Option<Choice>,
    /// Asking for the name of such a model on Hugging Face.
    pasting: Option<Kind>,
    pasted: String,
    looking: Arc<AtomicBool>,
    /// The files it has, to pick one from.
    offer: Arc<Mutex<Option<Offer>>>,
    languages: Vec<(String, String)>,
    error: Option<String>,
    news: News,
    changes: Arc<AtomicU64>,
    poller: Thread,
}

impl App {
    fn new(state: State, palette: Palette, ctx: &egui::Context) -> Self {
        let microphones = Arc::new(Mutex::new(Vec::new()));
        {
            let (found, ctx) = (microphones.clone(), ctx.clone());
            std::thread::spawn(move || {
                *found.lock().unwrap() = audio::input_names().unwrap_or_default();
                ctx.request_repaint();
            });
        }
        let news = News::default();
        let changes = Arc::new(AtomicU64::new(0));
        let poller = {
            let (news, changes, ctx) = (news.clone(), changes.clone(), ctx.clone());
            std::thread::spawn(move || poll(&news, &changes, &ctx))
        };
        let mut languages: Vec<_> = stt::languages()
            .map(|(code, name)| (code.to_string(), capitalized(name)))
            .collect();
        languages.sort_by(|a, b| a.1.cmp(&b.1));
        languages.insert(0, ("auto".into(), "Detect automatically".into()));
        let mut this = Self {
            page: Page::General,
            palette,
            recording: Recording::Off,
            draft: state.config.clone(),
            vocabulary: String::new(),
            prompt: String::new(),
            replacements: Vec::new(),
            microphones,
            trouble: Default::default(),
            deleting: None,
            pasting: None,
            pasted: String::new(),
            looking: Default::default(),
            offer: Default::default(),
            languages,
            error: None,
            news,
            changes,
            poller: poller.thread().clone(),
            state,
        };
        this.reset();
        this
    }

    /// Show the settings as the app has them.
    fn reset(&mut self) {
        self.draft = self.state.config.clone();
        self.vocabulary = self.draft.model.vocabulary.join("\n");
        let text = &self.draft.text;
        self.prompt = match text.prompt.trim() {
            "" => editor::instructions(&text.model).system,
            _ => text.prompt.clone(),
        };
        self.replacements = self.draft.text.replacements.clone().into_iter().collect();
    }

    fn take_news(&mut self) {
        if let Some(trouble) = self.trouble.lock().unwrap().take() {
            self.error = Some(trouble);
        }
        let Some((changes, state)) = self.news.lock().unwrap().take() else {
            return;
        };
        if changes != self.changes.load(Ordering::SeqCst) {
            return; // From before our latest change.
        }
        let changed_elsewhere =
            state.config != self.state.config && self.draft == self.state.config;
        self.state = state;
        if changed_elsewhere {
            self.reset();
        }
    }

    /// Send a command and look at the result right away.
    fn tell(&mut self, command: &str) -> bool {
        let result = daemon::send(command);
        self.changes.fetch_add(1, Ordering::SeqCst);
        self.poller.unpark();
        self.error = result.err().map(|e| format!("{e:#}"));
        self.error.is_none()
    }

    /// Not while typing or dragging, unless the user went to another window.
    fn commit_when_settled(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if !focused || !(ctx.text_edit_focused() || ctx.egui_is_using_pointer()) {
            self.commit();
        } else {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    /// Apply whatever is different from what the app has.
    fn commit(&mut self) {
        self.draft.model.vocabulary = lines(&self.vocabulary);
        let built_in = |model: &str| {
            let original = editor::instructions(model).system;
            self.prompt.trim() == original.trim() || self.prompt.trim().is_empty()
        };
        // Another model may have another built-in prompt.
        let text = &self.draft.text;
        if built_in(&self.state.config.text.model) || built_in(&text.model) {
            self.prompt = editor::instructions(&text.model).system;
            self.draft.text.prompt.clear();
        } else {
            self.draft.text.prompt.clone_from(&self.prompt);
        }
        self.draft.text.replacements = self
            .replacements
            .iter()
            .map(|(from, to)| (from.trim().to_string(), to.trim().to_string()))
            .filter(|(from, _)| !from.is_empty())
            .collect();
        if self.draft == self.state.config {
            return;
        }
        for (setting, value) in differences(&self.state.config, &self.draft) {
            if !self.tell(&format!("set {setting} {value}")) {
                self.reset();
                return;
            }
        }
        self.state.config = self.draft.clone();
    }
}

impl eframe::App for App {
    /// While a key is being recorded, the window itself must not react to it.
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        if matches!(self.recording, Recording::Listening(_)) {
            input.events.retain(|e| {
                !matches!(
                    e,
                    Event::Key { .. }
                        | Event::Text(_)
                        | Event::Copy
                        | Event::Cut
                        | Event::Paste(_)
                        | Event::PointerButton { .. }
                )
            });
        }
    }

    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.take_news();
        self.commit_when_settled(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        self.record(ui.ctx(), frame);
        let p = self.palette;
        let side = Frame::new().fill(p.side).inner_margin(Margin::same(12));
        egui::Panel::left("pages")
            .exact_size(172.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(side)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(RichText::new("LocalWhisper").size(16.0));
                });
                ui.add_space(10.0);
                for (page, name) in [
                    (Page::General, "General"),
                    (Page::Models, "Models"),
                    (Page::Text, "Text"),
                ] {
                    if look::tab(ui, p, name, self.page == page) {
                        self.page = page;
                    }
                }
            });
        let body = Frame::new().fill(p.back).inner_margin(Margin::same(20));
        egui::CentralPanel::default().frame(body).show(ui, |ui| {
            if let Some(error) = self.error.clone()
                && self.pasting.is_none()
            {
                self.error_bar(ui, &error);
            }
            let area = ScrollArea::vertical().auto_shrink(false);
            area.id_salt(self.page as u8)
                .show(ui, |ui| match self.page {
                    Page::General => self.general(ui),
                    Page::Models => self.models(ui),
                    Page::Text => self.text(ui),
                });
        });
        self.delete_window(ui.ctx());
        self.paste_window(ui.ctx());
        self.offer_window(ui.ctx());
        self.commit_when_settled(ui.ctx());
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.commit();
    }
}

// ---- the pages

impl App {
    fn error_bar(&mut self, ui: &mut Ui, error: &str) {
        let danger = self.palette.danger;
        Frame::new()
            .fill(danger.gamma_multiply(0.15))
            .corner_radius(10.0)
            .inner_margin(Margin::symmetric(14, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let width = ui.available_width() - 80.0;
                    ui.scope(|ui| {
                        ui.set_max_width(width);
                        ui.add(Label::new(RichText::new(error).color(danger)).wrap());
                    });
                    let right = egui::Layout::right_to_left(egui::Align::Center);
                    ui.with_layout(right, |ui| {
                        if ui.button("Close").clicked() {
                            self.error = None;
                        }
                    });
                });
            });
        ui.add_space(6.0);
    }

    fn general(&mut self, ui: &mut Ui) {
        let p = self.palette;
        card(ui, p, |card| {
            let hint = match &self.recording {
                Recording::Listening(_) => "Press any key or mouse button. Esc cancels.",
                _ => "Hold it and speak, let go to insert the text.",
            };
            card.row("Dictation key", hint, |ui| self.key_button(ui));
            if let Recording::Taken { key, holder } = &self.recording {
                let question = format!("{} belongs to {holder}", keys::label(key).join(" + "));
                let hint = "It gets the key back when LocalWhisper quits.";
                let mut answer = None;
                card.row(&question, hint, |ui| {
                    let take = Button::new(RichText::new("Use it here").color(p.on_accent));
                    if ui.add(take.fill(p.accent)).clicked() {
                        answer = Some(key.clone());
                    }
                    if ui.button("Cancel").clicked() {
                        answer = Some(String::new());
                    }
                });
                if let Some(key) = answer {
                    self.recording = Recording::Off;
                    if !key.is_empty() {
                        self.draft.hotkey.key = key;
                    }
                }
            }
            let key = &mut self.draft.hotkey;
            let mut locks = key.tap_ms > 0;
            card.switch(
                "Hands-free with a quick tap",
                "Tap to start, tap again to finish.",
                &mut locks,
            );
            if locks != (key.tap_ms > 0) {
                key.tap_ms = if locks { 300 } else { 0 };
            }
            if locks {
                card.row(
                    "Length of a quick tap",
                    "Anything longer is a hold.",
                    |ui| {
                        let length = DragValue::new(&mut key.tap_ms);
                        ui.add(length.range(50..=2000).suffix(" ms"));
                    },
                );
            }
            card.switch(
                "Esc cancels",
                "Throws the recording away.",
                &mut key.escape_cancels,
            );
        });
        card(ui, p, |card| {
            let found = self.microphones.lock().unwrap().clone();
            let device = &mut self.draft.audio.device;
            card.row("Microphone", "", |ui| {
                let default = "System default";
                let shown = match device.as_str() {
                    "" => default.to_string(),
                    name => name.to_string(),
                };
                combo("device", &shown).show_ui(ui, |ui| {
                    ui.selectable_value(device, String::new(), default);
                    for name in found {
                        ui.selectable_value(device, name.clone(), name);
                    }
                });
            });
            card.switch(
                "Microphone only for LocalWhisper",
                "While you speak, other apps using it hear silence.",
                &mut self.draft.audio.exclusive,
            );
            let minutes = &mut self.draft.audio.max_minutes;
            card.row("Longest recording", "In case you forget to stop.", |ui| {
                ui.add(DragValue::new(minutes).range(1..=600).suffix(" min"));
            });
            card.switch(
                "Bars while recording",
                "A small indicator at the bottom of the screen.",
                &mut self.draft.overlay.enabled,
            );
            card.switch(
                "Sounds",
                "When recording starts and stops.",
                &mut self.draft.audio.sounds,
            );
        });
        card(ui, p, |card| {
            let mut on = self.state.autostart;
            card.switch("Start at login", "", &mut on);
            if on != self.state.autostart {
                self.error = autostart::set(on).err().map(|e| format!("{e:#}"));
                self.state.autostart = autostart::enabled();
                self.changes.fetch_add(1, Ordering::SeqCst);
            }
            card.switch(
                "Keep a history",
                "In history.jsonl, in the app's folder.",
                &mut self.draft.history.enabled,
            );
        });
    }

    fn key_button(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let (text, active) = match &mut self.recording {
            Recording::Asked => ("Press a key...".to_string(), true),
            Recording::Listening(capture) => match capture.poll() {
                Pressed::Waiting(held) if held.is_empty() => ("Press a key...".into(), true),
                Pressed::Waiting(held) if held.ends_with('+') => {
                    let held = keys::label(held.trim_end_matches('+')).join(" + ");
                    (format!("{held} + ..."), true)
                }
                Pressed::Waiting(key) | Pressed::Done(key) => (keys::label(&key).join(" + "), true),
                Pressed::Unusable => ("That key cannot be used".into(), true),
                Pressed::Cancelled => (String::new(), true),
            },
            Recording::Taken { key, .. } => (keys::label(key).join(" + "), false),
            Recording::Off => (keys::label(&self.draft.hotkey.key).join(" + "), false),
        };
        let mut button = Button::new(text).min_size(egui::vec2(170.0, 34.0));
        if active {
            button = button
                .stroke(Stroke::new(1.5, p.accent))
                .fill(p.accent.gamma_multiply(0.15));
        }
        let hint = "Click, then press the new key or mouse button.";
        if ui.add(button).on_hover_text(hint).clicked() && !active {
            self.recording = Recording::Asked;
        }
    }

    /// Follow the recording of a new dictation key.
    fn record(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let takes_focus = matches!(&self.recording, Recording::Listening(c) if c.takes_focus());
        let pressed = match &mut self.recording {
            Recording::Asked => {
                // The click that started it must not be part of it.
                if !ctx.input(|i| i.pointer.any_down()) {
                    self.recording = match Capture::start(frame) {
                        Ok(capture) => Recording::Listening(capture),
                        Err(e) => {
                            self.error = Some(format!("{e:#}"));
                            Recording::Off
                        }
                    };
                }
                ctx.request_repaint();
                return;
            }
            Recording::Listening(capture) => capture.poll(),
            _ => return,
        };
        ctx.request_repaint_after(Duration::from_millis(30));
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        match pressed {
            Pressed::Done(key) => {
                // The current mouse button arrives as the key it was turned into.
                let now = &self.draft.hotkey.key;
                let key = match now.rsplit('+').next() {
                    Some(button) if button.starts_with("Button") => key.replace("F19", button),
                    _ => key,
                };
                self.recording = Recording::Off;
                if key == *now {
                    return;
                }
                match daemon::send(&format!("holder {key}")) {
                    Ok(holder) if !holder.is_empty() => {
                        self.recording = Recording::Taken { key, holder };
                    }
                    _ => self.draft.hotkey.key = key,
                }
            }
            Pressed::Cancelled => self.recording = Recording::Off,
            _ if !focused && !takes_focus => self.recording = Recording::Off,
            _ => {}
        }
    }

    /// Choose one of the known models or bring your own.
    fn model_card(&mut self, ui: &mut Ui, kind: Kind) {
        let p = self.palette;
        let (title, hint) = match kind {
            Kind::Voice => ("Voice model", "Turns speech into text."),
            Kind::Text if !self.draft.text.ai_editing => {
                ("Text model", "Not in use, because AI editing is off.")
            }
            Kind::Text => ("Text model", "Tidies and corrects that text."),
        };
        card(ui, p, |card| {
            card.row(title, hint, |ui| {
                ui.menu_button("Add your own...", |ui| {
                    if ui.button("Choose a file...").clicked() {
                        self.add_model(ui.ctx(), kind);
                    }
                    if ui.button("Paste a Hugging Face name...").clicked() {
                        self.error = None;
                        self.pasted.clear();
                        self.pasting = Some(kind);
                    }
                });
            });
            card.wide(|ui| {
                let models = self.state.models.iter().filter(|m| m.kind == kind);
                let file = match kind {
                    Kind::Voice => &mut self.draft.model.file,
                    Kind::Text => &mut self.draft.text.model,
                };
                let shown = models.clone().find(|m| m.file == *file);
                let shown = shown.map_or(file.as_str(), |m| &m.label).to_string();
                let width = ui.available_width();
                let list = combo(title, &shown).width(width);
                list.show_ui(ui, |ui| {
                    ui.set_max_width(width - ui.spacing().menu_margin.sum().x);
                    for m in models {
                        let label = match m.installed {
                            true => m.label.clone(),
                            false => format!("{} - will be downloaded", m.label),
                        };
                        ui.horizontal(|ui| {
                            let chosen = m.file == *file;
                            // The empty text on the right puts the label on the left.
                            let row = Button::selectable(chosen, label).truncate().right_text("");
                            let trash = if m.installed { 40.0 } else { 0.0 };
                            let width = ui.available_width() - trash;
                            if ui.add_sized([width, 30.0], row).clicked() {
                                file.clone_from(&m.file);
                            }
                            if m.installed {
                                let trash = look::trash(ui, p, !chosen);
                                let hint = "In use. Pick another model first.";
                                if trash
                                    .on_hover_text("Delete")
                                    .on_disabled_hover_text(hint)
                                    .clicked()
                                {
                                    self.deleting = Some(m.clone());
                                }
                            }
                        });
                    }
                });
            });
            if kind == Kind::Text && self.draft.text.ai_editing {
                let original = editor::instructions(&self.draft.text.model).system;
                let edited = self.prompt.trim() != original.trim();
                card.row(
                    "System prompt",
                    "What the text model is told to do.",
                    |ui| {
                        if ui.add_enabled(edited, Button::new("Reset")).clicked() {
                            self.prompt = original;
                        }
                    },
                );
                card.wide(|ui| {
                    let prompt = TextEdit::multiline(&mut self.prompt)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(10, 8));
                    egui::ScrollArea::vertical()
                        .max_height(220.0)
                        .show(ui, |ui| ui.add(prompt));
                });
            }
        });
    }

    /// Do something that takes time without holding up the window.
    fn background(&self, ctx: &egui::Context, work: impl FnOnce() -> Result<()> + Send + 'static) {
        let (trouble, ctx) = (self.trouble.clone(), ctx.clone());
        std::thread::spawn(move || {
            if let Err(e) = work() {
                *trouble.lock().unwrap() = Some(format!("{e:#}"));
            }
            ctx.request_repaint();
        });
    }

    fn add_model(&self, ctx: &egui::Context, kind: Kind) {
        self.background(ctx, move || {
            let title = match kind {
                Kind::Voice => "Add a voice model",
                Kind::Text => "Add a text model",
            };
            let formats = ["*.gguf", "*.safetensors", "*.bin"];
            match pick::file(title, "Model files", &formats)? {
                Some(path) => {
                    daemon::send(&format!("add-model {} {}", kind.name(), path.display())).map(drop)
                }
                None => Ok(()),
            }
        });
    }

    /// A window on top of the settings. `false` when it is to be closed.
    fn on_top(&self, ctx: &egui::Context, title: &str, add: impl FnOnce(&mut Ui)) -> bool {
        let p = self.palette;
        let frame = Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, p.hover))
            .corner_radius(12.0)
            .inner_margin(Margin::same(20));
        let window = egui::Modal::new(egui::Id::unique("on top")).frame(frame);
        let shown = window.show(ctx, |ui| {
            ui.set_width(480.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(RichText::new(title).size(16.0));
            add(ui);
        });
        !shown.should_close()
    }

    /// "Cancel" and one other button. Says which was clicked.
    fn answer(&self, ui: &mut Ui, label: &str, ready: bool) -> Option<bool> {
        let p = self.palette;
        ui.add_space(6.0);
        let row = egui::vec2(ui.available_width(), 34.0);
        let right = egui::Layout::right_to_left(egui::Align::Center);
        let buttons = ui.allocate_ui_with_layout(row, right, |ui| {
            let go = Button::new(RichText::new(label).color(p.on_accent)).fill(p.accent);
            let go = ui.add_enabled(ready, go).clicked();
            let cancel = ui.button("Cancel").clicked();
            (go || cancel).then_some(go)
        });
        buttons.inner
    }

    fn delete_window(&mut self, ctx: &egui::Context) {
        let Some(model) = self.deleting.take() else {
            return;
        };
        let mut answer = None;
        let open = self.on_top(ctx, "Are you sure?", |ui| {
            ui.add(Label::new(format!("This deletes {}.", model.label)).wrap());
            let hint = match model.own {
                true => "You added this one yourself. This cannot be undone.",
                false => "You can download it again later.",
            };
            ui.label(RichText::new(hint).small().color(self.palette.weak));
            answer = self.answer(ui, "Delete", true);
        });
        match answer {
            Some(true) => drop(self.tell(&format!("delete-model {}", model.file))),
            None if open => self.deleting = Some(model),
            _ => {}
        }
    }

    fn paste_window(&mut self, ctx: &egui::Context) {
        let Some(kind) = self.pasting else { return };
        if self.offer.lock().unwrap().is_some() {
            return;
        }
        let (title, example) = match kind {
            Kind::Voice => ("Add a voice model", "nvidia/parakeet-tdt-0.6b-v3"),
            Kind::Text => ("Add a text model", "Qwen/Qwen3-4B-GGUF"),
        };
        let p = self.palette;
        let looking = self.looking.load(Ordering::SeqCst);
        let mut pasted = std::mem::take(&mut self.pasted);
        let mut answer = None;
        let open = self.on_top(ctx, title, |ui| {
            let hint = "Paste its name from Hugging Face.";
            ui.label(RichText::new(hint).small().color(p.weak));
            ui.add_space(6.0);
            let name = TextEdit::singleline(&mut pasted)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 6))
                .hint_text(example);
            let name = ui.add_enabled(!looking, name);
            let enter = name.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if !looking && ui.memory(|memory| memory.focused().is_none()) {
                name.request_focus();
            }
            if let Some(error) = &self.error {
                ui.add(Label::new(RichText::new(error).small().color(p.danger)).wrap());
            }
            let ready = !looking && !pasted.trim().is_empty();
            let label = if looking { "Looking..." } else { "Show files" };
            answer = self.answer(ui, label, ready);
            if enter && ready {
                answer = Some(true);
            }
        });
        self.pasted = pasted;
        match answer {
            Some(true) => self.look(ctx, kind),
            None if open => {}
            _ => {
                self.pasting = None;
                self.error = None;
            }
        }
    }

    fn look(&mut self, ctx: &egui::Context, kind: Kind) {
        self.error = None;
        self.looking.store(true, Ordering::SeqCst);
        let (looking, offer) = (self.looking.clone(), self.offer.clone());
        let pasted = self.pasted.clone();
        self.background(ctx, move || {
            let found = hub::look(&pasted, Some(kind));
            looking.store(false, Ordering::SeqCst);
            *offer.lock().unwrap() = Some(found?);
            Ok(())
        });
    }

    /// The files of the model that was pasted, to pick one.
    fn offer_window(&mut self, ctx: &egui::Context) {
        let Some(mut offer) = self.offer.lock().unwrap().take() else {
            return;
        };
        // Cancelled while it was still looking.
        let Some(kind) = self.pasting else {
            return;
        };
        let p = self.palette;
        let mut answer = None;
        let open = self.on_top(ctx, "Pick a file", |ui| {
            let hint = match &offer.instead_of {
                Some(page) => format!("From {}. {page} has none that work here.", offer.repo),
                None => format!("From {}", offer.repo),
            };
            ui.label(RichText::new(hint).small().color(p.weak));
            ui.add_space(6.0);
            let height = ctx.content_rect().height() - 220.0;
            ScrollArea::vertical().max_height(height).show(ui, |ui| {
                ui.set_width(ui.available_width());
                for (i, model) in offer.files.iter().enumerate() {
                    let row = [ui.available_width(), 28.0];
                    let chosen = i == offer.best;
                    let file = Button::selectable(chosen, model.source()).right_text("");
                    if ui.add_sized(row, file).clicked() {
                        offer.best = i;
                    }
                }
            });
            ui.add_space(6.0);
            let name = &offer.files[offer.best].file;
            let converts = offer.files[offer.best].converts();
            let how = if converts { "converted and " } else { "" };
            let hint = format!("It will be {how}saved as {name}");
            ui.label(RichText::new(hint).small().color(p.weak));
            answer = self.answer(ui, "Download", true);
        });
        match answer {
            Some(true) => {
                let model = &offer.files[offer.best];
                let model = serde_json::to_string(model).expect("plain data");
                self.pasting = None;
                self.tell(&format!("download {} {model}", kind.name()));
            }
            None if open => *self.offer.lock().unwrap() = Some(offer),
            _ => self.pasting = None,
        }
    }

    fn models(&mut self, ui: &mut Ui) {
        let p = self.palette;
        self.model_card(ui, Kind::Voice);
        self.model_card(ui, Kind::Text);
        card(ui, p, |card| {
            let languages = &self.languages;
            let model = &mut self.draft.model;
            card.row("Language", "", |ui| {
                let shown = languages.iter().find(|(code, _)| *code == model.language);
                let shown = shown.map_or(model.language.as_str(), |(_, name)| name);
                combo("language", shown).show_ui(ui, |ui| {
                    for (code, name) in languages {
                        ui.selectable_value(&mut model.language, code.clone(), name);
                    }
                });
            });
        });
        card(ui, p, |card| {
            if let Some((label, percent)) = self.state.download.clone() {
                let hint = match percent {
                    100 => "Almost done...".to_string(),
                    _ => format!("{percent}%  {}", self.state.speed),
                };
                card.row(&format!("Downloading {label}"), &hint, |ui| {
                    if ui.button("Cancel").clicked() {
                        self.tell("cancel-download");
                    }
                    let bar = egui::ProgressBar::new(f32::from(percent) / 100.0);
                    ui.add(bar.desired_width(140.0).desired_height(6.0));
                });
            }
            let message = match self.state.message.as_str() {
                "" => "Only checked when you ask.".to_string(),
                message => message.replace('\n', " "),
            };
            card.row("Model updates", &message, |ui| {
                let (label, command) = match (&self.state.updates, self.state.checking) {
                    (Some(size), _) => (format!("Install ({size})"), "install-updates"),
                    (None, true) => ("Checking...".into(), ""),
                    (None, false) => ("Check now".into(), "check-updates"),
                };
                let button = Button::new(label);
                if ui.add_enabled(!command.is_empty(), button).clicked() {
                    self.tell(command);
                }
            });
        });
        card(ui, p, |card| {
            let model = &mut self.draft.model;
            card.switch(
                "Use the graphics card",
                "Much slower without it.",
                &mut model.use_gpu,
            );
            card.switch(
                "Keep the models loaded",
                "Off: load them for each dictation, then unload them.",
                &mut model.keep_loaded,
            );
            if !model.keep_loaded {
                return;
            }
            let mut frees = model.unload_after_minutes > 0;
            card.row(
                "Unload both models",
                "After this many idle minutes.",
                |ui| {
                    if look::switch(ui, p, "Unload both models", &mut frees).changed() {
                        model.unload_after_minutes = if frees { 5 } else { 0 };
                    }
                    if frees {
                        let minutes = DragValue::new(&mut model.unload_after_minutes);
                        ui.add(minutes.range(1..=100_000).suffix(" min"));
                    }
                },
            );
        });
    }

    fn text(&mut self, ui: &mut Ui) {
        let p = self.palette;
        card(ui, p, |card| {
            let text = &mut self.draft.text;
            card.switch(
                "AI editing",
                "Understands \"actually scratch that\". English only.",
                &mut text.ai_editing,
            );
            if !text.ai_editing {
                card.switch(
                    "Drop \"um\" and stuttered words",
                    "Simple rules, in place of AI editing.",
                    &mut text.remove_fillers,
                );
            }
            card.switch(
                "Voice commands",
                "\"New line\", \"new paragraph\", \"scratch that\".",
                &mut text.voice_commands,
            );
        });
        card(ui, p, |card| {
            let insert = &mut self.draft.insert;
            card.row("Finished text", "", |ui| {
                let name = |method| match method {
                    Method::Paste => "Paste into the window",
                    Method::Copy => "Only copy it",
                };
                combo("method", name(insert.method)).show_ui(ui, |ui| {
                    for method in [Method::Paste, Method::Copy] {
                        ui.selectable_value(&mut insert.method, method, name(method));
                    }
                });
            });
            if insert.method == Method::Copy {
                return;
            }
            card.switch(
                "Space after the text",
                "So the next dictation follows on.",
                &mut self.draft.text.trailing_space,
            );
            card.row(
                "Paste with",
                if cfg!(windows) {
                    "Ctrl+V works nearly everywhere."
                } else {
                    "Shift+Insert also works in terminals."
                },
                |ui| {
                    combo("paste_keys", &insert.paste_keys).show_ui(ui, |ui| {
                        for keys in ["Shift+Insert", "Ctrl+V", "Ctrl+Shift+V"] {
                            ui.selectable_value(&mut insert.paste_keys, keys.into(), keys);
                        }
                    });
                },
            );
            card.switch(
                "Restore the clipboard",
                "Puts back what you had copied.",
                &mut insert.restore_clipboard,
            );
        });
        card(ui, p, |card| {
            card.wide(|ui| {
                ui.label("Names and words to spell correctly");
                let hint = "Whisper models use this. Cohere Transcribe cannot.";
                ui.label(RichText::new(hint).small().color(p.weak));
                let words = TextEdit::multiline(&mut self.vocabulary)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(10, 8))
                    .hint_text("One per line");
                ui.add(words);
            });
        });
        card(ui, p, |card| {
            card.row("Always replace", "Whole words, in any case.", |ui| {
                if ui.button("Add").clicked() {
                    self.replacements.push(Default::default());
                }
            });
            if self.replacements.is_empty() {
                return;
            }
            let mut remove = None;
            card.wide(|ui| {
                for (i, (from, to)) in self.replacements.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 150.0) / 2.0;
                        for (text, hint) in [(from, "my email"), (to, "me@example.com")] {
                            let field = TextEdit::singleline(text)
                                .desired_width(width)
                                .margin(Margin::symmetric(10, 6))
                                .hint_text(hint);
                            ui.add(field);
                        }
                        if ui.button("Remove").clicked() {
                            remove = Some(i);
                        }
                    });
                }
            });
            if let Some(i) = remove {
                self.replacements.remove(i);
            }
        });
    }
}

fn combo(id: &str, shown: &str) -> ComboBox<'static> {
    ComboBox::from_id_salt(id)
        .selected_text(shown.to_string())
        .width(FIELD)
        .truncate()
}

// ---- helpers

/// Ask the app for news until it is gone or another settings window took over.
fn poll(news: &Mutex<Option<(u64, State)>>, changes: &AtomicU64, ctx: &egui::Context) {
    let mut last = None;
    let mut seen = Instant::now();
    loop {
        let asked = changes.load(Ordering::SeqCst);
        match fetch() {
            Ok(state) => {
                seen = Instant::now();
                if state.window.is_some_and(|id| id != std::process::id()) {
                    crate::quit(0);
                }
                let fresh = Some((asked, state));
                if fresh != last {
                    last = fresh.clone();
                    *news.lock().unwrap() = fresh;
                    ctx.request_repaint();
                }
            }
            // Long enough for a restart after a crash.
            Err(_) if seen.elapsed() > Duration::from_secs(3) => crate::quit(0),
            Err(_) => {}
        }
        std::thread::park_timeout(Duration::from_millis(500));
    }
}

/// Settings that differ, as "section.key" and the new value in JSON.
fn differences(old: &Config, new: &Config) -> Vec<(String, String)> {
    let json = |c| serde_json::to_value(c).expect("settings are plain data");
    let (old, new) = (json(old), json(new));
    let mut found = Vec::new();
    for (section, keys) in new.as_object().into_iter().flatten() {
        for (key, value) in keys.as_object().into_iter().flatten() {
            if old[section][key] != *value {
                found.push((format!("{section}.{key}"), value.to_string()));
            }
        }
    }
    found
}

fn lines(text: &str) -> Vec<String> {
    let lines = text.lines().map(str::trim);
    lines.filter(|l| !l.is_empty()).map(String::from).collect()
}

fn capitalized(name: &str) -> String {
    let mut chars = name.chars();
    let first = chars.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + chars.as_str()
}
