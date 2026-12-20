//! The running app: reacts to the hotkey, tray, commands and finished work.

use crate::audio::{self, Cue, Level, Recorder};
use crate::config::{self, Config};
use crate::hotkey::{Hotkeys, Key};
use crate::hush::Hush;
use crate::models::{self, Kind, Model, Updates, VAD_FILE};
use crate::overlay::{Overlay, Show};
use crate::tray::{self, Action, Tray, View};
use crate::worker::{Job, KeyState, Outcome, Report, Worker};
use crate::{autostart, history, insert, paths, stt, x11};
use anyhow::{Context, Result, bail};
use ksni::blocking::Handle;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{ChildStdin, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

struct Pending {
    model: Model,
    kind: Option<Kind>,
}

enum Event {
    Key(Key),
    Tray(Action),
    /// A line from the command socket, and where to answer.
    Command(String, Sender<String>),
    Worker(Report),
    Progress(u8),
    Downloaded(Pending, Result<()>),
    Checked(Result<Updates>),
    /// A model of the user's own was copied into the folder.
    Added(Result<Model>),
    Quit,
}

/// Everything the settings window shows.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct State {
    pub config: Config,
    pub models: Vec<Choice>,
    pub autostart: bool,
    pub download: Option<(String, u8)>,
    /// Of the download, such as "25.3 MB/s". Empty for the first second.
    pub speed: String,
    pub checking: bool,
    /// Size of waiting model updates, if the last check found any.
    pub updates: Option<String>,
    /// What the last update check or model switch had to say.
    pub message: String,
    /// Process id of the settings window opened last.
    pub window: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Choice {
    pub kind: Kind,
    pub file: String,
    pub label: String,
    pub installed: bool,
    /// One the user added, so the app cannot download it again.
    pub own: bool,
}

struct Recording {
    recorder: Recorder,
    /// Other apps hear silence from the microphone meanwhile.
    hush: Option<Hush>,
    started: Instant,
    locked: bool,
}

struct Download {
    label: String,
    percent: u8,
    cancel: Arc<AtomicBool>,
    /// Bytes that arrived so far, and how many there were at the last look.
    received: Arc<AtomicU64>,
    before: u64,
    looked: Instant,
    speed: String,
}

impl Download {
    /// Once a second, also when nothing arrives.
    fn measure(&mut self) {
        let seconds = self.looked.elapsed().as_secs_f64();
        if seconds >= 1.0 {
            let received = self.received.load(Ordering::Relaxed);
            let speed = (received - self.before) as f64 / seconds / 1e6;
            self.speed = format!("{speed:.1} MB/s");
            self.before = received;
            self.looked = Instant::now();
        }
    }
}

struct Daemon {
    cfg: Config,
    tx: Sender<Event>,
    keys: KeyState,
    key_down: bool,
    level: Level,
    overlay: Overlay,
    tray: Option<Handle<Tray>>,
    shown: View,
    hotkeys: Option<Hotkeys>,
    worker: Worker,
    recording: Option<Recording>,
    jobs: usize,
    last_text: Option<String>,
    queue: VecDeque<Pending>,
    download: Option<Download>,
    /// Voice model being switched to, which may have to be downloaded first.
    wanted: Option<String>,
    /// Text model being switched to, which may have to be downloaded first.
    wanted_text: Option<String>,
    checking: bool,
    updates: Vec<Model>,
    message: String,
    program: PathBuf,
    window: Option<u32>,
    /// Its standard input, to tell it to close.
    window_input: Option<ChildStdin>,
}

/// Run until asked to quit.
pub fn run(cfg: Config) -> Result<()> {
    // Resolved once: after a rebuild this path leads to the new program.
    let program = std::env::current_exe()?;
    let (tx, rx) = channel();
    let listener = listen()?;
    serve(listener, tx.clone());
    {
        let tx = tx.clone();
        let mut signals = signal_hook::iterator::Signals::new([
            signal_hook::consts::SIGINT,
            signal_hook::consts::SIGTERM,
        ])?;
        std::thread::spawn(move || {
            for _ in signals.forever() {
                let _ = tx.send(Event::Quit);
            }
        });
    }

    let keys = KeyState::default();
    let level = Level::default();
    let overlay = Overlay::start(cfg.overlay.enabled, level.clone());
    let worker = {
        let tx = tx.clone();
        Worker::start(&cfg, keys.clone(), move |report| {
            let _ = tx.send(Event::Worker(report));
        })
    };
    let hotkeys = {
        let tx = tx.clone();
        Hotkeys::register(&cfg.hotkey.key, may_take(&cfg.hotkey.key), move |key| {
            let _ = tx.send(Event::Key(key));
        })
    };
    let hotkeys = match hotkeys {
        Ok(h) => Some(h),
        Err(e) => {
            notify("The dictation key is not active", &format!("{e:#}"));
            None
        }
    };

    let mut daemon = Daemon {
        tx: tx.clone(),
        keys,
        key_down: false,
        level,
        overlay,
        tray: None,
        shown: View::default(),
        hotkeys,
        worker,
        recording: None,
        jobs: 0,
        last_text: None,
        queue: VecDeque::new(),
        download: None,
        wanted: None,
        wanted_text: None,
        checking: false,
        updates: Vec::new(),
        message: String::new(),
        program,
        window: None,
        window_input: None,
        cfg,
    };
    daemon.shown = daemon.view();
    daemon.tray = tray::start(daemon.shown.clone(), move |action| {
        let _ = tx.send(Event::Tray(action));
    });
    daemon.fetch_missing();
    if daemon.can_transcribe() {
        daemon.worker.send(Job::Start);
    }
    eprintln!("ready: hold {} and speak", daemon.cfg.hotkey.key);
    daemon.run(rx);

    if let Some(mut input) = daemon.window_input.take() {
        let _ = writeln!(input, "quit");
    }
    if let Some(r) = daemon.recording.take() {
        r.recorder.stop();
    }
    if let Some(h) = &daemon.hotkeys {
        h.release();
    }
    if let Some(d) = &daemon.download {
        d.cancel.store(true, Ordering::Relaxed);
    }
    // A dictation that is still being worked on is dropped: quitting does not wait.
    x11::keyboard::let_go();
    let _ = std::fs::remove_file(paths::socket());
    Ok(())
}

impl Daemon {
    fn run(&mut self, rx: Receiver<Event>) {
        loop {
            if let Some(download) = &mut self.download {
                download.measure();
            }
            let event = match rx.recv_timeout(Duration::from_secs(1)) {
                Ok(event) => event,
                Err(RecvTimeoutError::Timeout) => {
                    let limit = Duration::from_secs(self.cfg.audio.max_minutes.max(1) * 60);
                    if self
                        .recording
                        .as_ref()
                        .is_some_and(|r| r.started.elapsed() > limit)
                    {
                        notify(
                            "Recording stopped",
                            "It reached the time limit from the settings.",
                        );
                        self.finish();
                    }
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return,
            };
            match event {
                Event::Key(key) => self.key(key),
                Event::Tray(Action::Quit) | Event::Quit => return,
                Event::Tray(action) => self.act(action),
                Event::Command(line, reply) => {
                    if line == "quit" {
                        let _ = reply.send("ok".into());
                        return;
                    }
                    let _ = reply.send(match self.command(&line) {
                        Ok(text) => text,
                        Err(e) => format!("error: {e:#}"),
                    });
                }
                Event::Worker(report) => self.report(report),
                Event::Progress(percent) => {
                    if let Some(d) = &mut self.download {
                        d.percent = percent;
                    }
                }
                Event::Downloaded(pending, result) => self.downloaded(pending, result),
                Event::Checked(result) => self.checked(result),
                Event::Added(result) => self.added(result),
            }
            self.refresh_tray();
        }
    }

    // ---- dictation

    fn key(&mut self, key: Key) {
        let tap = Duration::from_millis(self.cfg.hotkey.tap_ms);
        match key {
            Key::Down if self.key_down => {}
            Key::Down => {
                self.key_down = true;
                self.keys.set(true);
                match &self.recording {
                    Some(_) => self.finish(),
                    None => self.begin(false),
                }
            }
            Key::Up => {
                self.key_down = false;
                self.keys.set(false);
                match &mut self.recording {
                    Some(r) if !r.locked && r.started.elapsed() < tap => {
                        r.locked = true;
                        self.overlay.show(Show::Locked);
                    }
                    Some(r) if !r.locked => self.finish(),
                    _ => {}
                }
            }
            Key::Cancel => self.cancel(),
        }
    }

    fn begin(&mut self, locked: bool) {
        if self.recording.is_some() {
            return;
        }
        if !self.can_transcribe() {
            self.overlay.show(Show::Error);
            self.fetch_missing();
            notify("Not ready yet", "The speech model is still downloading.");
            return;
        }
        let started = Instant::now();
        match Recorder::start(&self.cfg.audio.device, self.level.clone()) {
            Ok(recorder) => {
                self.recording = Some(Recording {
                    recorder,
                    hush: self.cfg.audio.exclusive.then(Hush::start).flatten(),
                    started,
                    locked,
                });
                self.overlay.show(if locked {
                    Show::Locked
                } else {
                    Show::Recording
                });
                self.cue(Cue::Start);
                self.worker.send(Job::Listen);
                self.grab_escape(true);
            }
            Err(e) => {
                self.overlay.show(Show::Error);
                self.cue(Cue::Error);
                notify("The microphone did not start", &format!("{e:#}"));
            }
        }
    }

    fn finish(&mut self) {
        let Some(r) = self.recording.take() else {
            return;
        };
        self.grab_escape(false);
        let audio = r.recorder.finish();
        drop(r.hush);
        self.cue(Cue::Stop);
        if audio.len() < audio::RATE as usize / 4 {
            self.worker.send(Job::Nothing);
            self.settle();
            return;
        }
        self.jobs += 1;
        self.settle();
        self.worker.send(Job::Transcribe(audio));
    }

    fn cancel(&mut self) {
        if let Some(r) = self.recording.take() {
            self.grab_escape(false);
            r.recorder.stop();
            self.worker.send(Job::Nothing);
            self.cue(Cue::Cancel);
            self.settle();
        }
    }

    /// Show whatever is still going on.
    fn settle(&self) {
        if self.recording.is_none() {
            self.overlay.show(if self.jobs > 0 {
                Show::Busy
            } else {
                Show::Hidden
            });
        }
    }

    fn grab_escape(&self, on: bool) {
        if (self.cfg.hotkey.escape_cancels || !on)
            && let Some(h) = &self.hotkeys
            && let Err(e) = h.grab_escape(on)
        {
            eprintln!("Esc shortcut: {e:#}");
        }
    }

    fn cue(&self, cue: Cue) {
        if self.cfg.audio.sounds {
            audio::play(cue);
        }
    }

    fn report(&mut self, report: Report) {
        match report {
            Report::Job(outcome) => {
                self.jobs = self.jobs.saturating_sub(1);
                self.settle();
                let failed = match outcome {
                    Outcome::Inserted(text) => {
                        self.last_text = Some(text);
                        false
                    }
                    Outcome::Undone => false,
                    Outcome::Silent { muted } => {
                        if muted {
                            notify(
                                "No sound from the microphone",
                                "Check that it is not muted.",
                            );
                        }
                        true
                    }
                    Outcome::Copied(text, why) => {
                        self.last_text = Some(text);
                        notify("Text copied, press Ctrl+V to paste it", &why);
                        true
                    }
                    Outcome::Failed(why) => {
                        notify("Dictation failed", &why);
                        true
                    }
                };
                if failed && self.recording.is_none() {
                    self.overlay.show(Show::Error);
                }
            }
            Report::Model(Ok(file)) => {
                if self.wanted.as_deref() == Some(&file) {
                    self.wanted = None;
                }
                if let Err(e) = config::save("model.file", file.as_str()) {
                    eprintln!("saving the model choice: {e:#}");
                }
                let label = models::find(&file)
                    .map(|m| m.label())
                    .unwrap_or(file.clone());
                self.cfg.model.file = file;
                self.message = format!("Now using {label}.");
            }
            Report::Model(Err(e)) => {
                self.wanted = None;
                self.message = format!("That model did not load: {e:#}");
                notify("Could not switch the voice model", &format!("{e:#}"));
            }
            Report::TextModel(Ok(file)) => {
                if self.wanted_text.as_deref() == Some(&file) {
                    self.wanted_text = None;
                }
                if let Err(e) = config::save("text.model", file.as_str()) {
                    eprintln!("saving the text model choice: {e:#}");
                }
                let label = models::find(&file)
                    .map(|m| m.label())
                    .unwrap_or(file.clone());
                self.cfg.text.model = file;
                self.message = format!("Now using {label} for AI editing.");
            }
            Report::TextModel(Err(e)) => {
                self.wanted_text = None;
                self.message = format!("That text model did not load: {e:#}");
                notify("Could not switch the text model", &format!("{e:#}"));
            }
            Report::NoEditor(e) => {
                self.message = format!("That model did not load: {e:#}");
                notify(
                    "AI editing is off until you pick another model",
                    &format!("{e:#}"),
                );
            }
        }
    }

    // ---- tray and commands

    fn act(&mut self, action: Action) {
        match action {
            Action::Toggle => match self.recording {
                Some(_) => self.finish(),
                None => self.begin(true),
            },
            Action::CopyLast => {
                let text = self.last_text.clone().map_or_else(history::last, Ok);
                if let Err(e) = text.and_then(|t| insert::copy(&t)) {
                    notify("Nothing copied", &format!("{e:#}"));
                }
            }
            Action::Settings(token) => {
                if let Err(e) = self.open_settings(token) {
                    notify("Could not open the settings", &format!("{e:#}"));
                }
            }
            Action::Quit => {}
        }
    }

    /// An older window closes itself when it sees that it was replaced.
    fn open_settings(&mut self, token: Option<String>) -> Result<()> {
        let mut window = std::process::Command::new(&self.program)
            .arg("settings-window")
            .envs(token.map(|t| ("XDG_ACTIVATION_TOKEN", t)))
            .stdin(Stdio::piped())
            .spawn()?;
        self.window_input = window.stdin.take();
        self.window = Some(window.id());
        std::thread::spawn(move || window.wait());
        Ok(())
    }

    /// Change one setting, or leave everything as it was and say why.
    fn set(&mut self, setting: &str, value: &str) -> Result<()> {
        let value: serde_json::Value = serde_json::from_str(value)?;
        if setting == "model.file" {
            return self.use_model(value.as_str().context("not a file name")?);
        }
        if setting == "text.model" {
            return self.use_text_model(value.as_str().context("not a file name")?);
        }
        let (text, cfg) = config::changed(setting, value)?;
        self.apply(cfg)?;
        config::write(&text)
    }

    /// Switch to new settings without a restart.
    fn apply(&mut self, mut new: Config) -> Result<()> {
        insert::check(&new.insert)?;
        stt::check_language(&new.model.language)?;
        models::find(&new.text.model)?;
        if new.hotkey.key != self.cfg.hotkey.key {
            self.rebind(&new.hotkey.key)?;
        } else if self.hotkeys.is_none() {
            // Try again, but a taken key must not keep the other settings from being saved.
            if let Err(e) = self.rebind(&new.hotkey.key) {
                eprintln!("the dictation key is still not active: {e:#}");
            }
        }
        self.overlay.enable(new.overlay.enabled);
        let voice_file = std::mem::replace(&mut new.model.file, self.cfg.model.file.clone());
        let text_file = std::mem::replace(&mut new.text.model, self.cfg.text.model.clone());
        self.cfg = new;
        self.worker.send(Job::Configure(Box::new(self.cfg.clone())));
        self.fetch_missing();
        if voice_file != self.cfg.model.file {
            self.use_model(&voice_file)?;
        }
        if text_file != self.cfg.text.model {
            self.use_text_model(&text_file)?;
        }
        Ok(())
    }

    fn rebind(&mut self, key: &str) -> Result<()> {
        if let Some(h) = &self.hotkeys {
            return h.change(&self.cfg.hotkey.key, key);
        }
        let tx = self.tx.clone();
        self.hotkeys = Some(Hotkeys::register(key, may_take(key), move |key| {
            let _ = tx.send(Event::Key(key));
        })?);
        Ok(())
    }

    fn command(&mut self, line: &str) -> Result<String> {
        match line.split_once(' ').unwrap_or((line, "")) {
            ("toggle", _) => self.act(Action::Toggle),
            ("start", _) => self.begin(true),
            ("stop", _) => self.finish(),
            ("cancel", _) => self.cancel(),
            ("simulate", text) => {
                self.jobs += 1;
                self.worker.send(Job::Simulate(text.into()));
            }
            ("model", file) => {
                let model = models::find(file)?;
                let have = model.installed();
                self.choose(&model, None)?;
                if !have {
                    return Ok(format!(
                        "downloading {}, then switching to it",
                        model.label()
                    ));
                }
            }
            ("add-model", rest) => {
                let (kind, path) = split_kind(rest);
                let (tx, path) = (self.tx.clone(), PathBuf::from(path));
                self.message = "Adding the model...".into();
                std::thread::spawn(move || tx.send(Event::Added(models::add(&path, kind))));
            }
            ("download", rest) => {
                let (kind, json) = split_kind(rest);
                let model: Model = serde_json::from_str(json)?;
                if model.installed() {
                    self.choose(&models::find(&model.file)?, kind)?;
                } else {
                    let answer = format!("downloading {}, then switching to it", model.label());
                    self.enqueue(model, kind);
                    return Ok(answer);
                }
            }
            ("delete-model", file) => {
                let in_use = [&self.cfg.model.file, &self.cfg.text.model];
                if in_use.iter().any(|f| *f == file)
                    || self.wanted.as_deref() == Some(file)
                    || self.wanted_text.as_deref() == Some(file)
                {
                    bail!("{file} is in use; pick another model first");
                }
                let model = models::find(file)?;
                if model.file == VAD_FILE {
                    bail!("the app needs that file");
                }
                model.delete()?;
            }
            ("settings", _) => self.open_settings(None)?,
            ("state", _) => return Ok(serde_json::to_string(&self.state())?),
            ("set", change) => {
                let (setting, value) = change.split_once(' ').context("nothing to set")?;
                self.set(setting, value)?;
            }
            ("holder", key) => {
                let hotkeys = self.hotkeys.as_ref();
                let holder = hotkeys.map(|h| h.holder(key)).transpose()?.flatten();
                return Ok(holder.unwrap_or_default());
            }
            ("reload", _) => {
                self.apply(config::load()?)?;
                self.worker.send(Job::Reload);
            }
            ("check-updates", _) => {
                if !self.checking {
                    self.checking = true;
                    self.message.clear();
                    let tx = self.tx.clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(Event::Checked(models::check_updates()));
                    });
                }
            }
            ("install-updates", _) => {
                self.message.clear();
                for model in std::mem::take(&mut self.updates) {
                    self.enqueue(model, None);
                }
            }
            ("cancel-download", _) => {
                self.queue.clear();
                self.wanted = None;
                self.wanted_text = None;
                if let Some(d) = &self.download {
                    d.cancel.store(true, Ordering::Relaxed);
                }
            }
            ("status", _) => {
                let state = match (&self.recording, self.jobs) {
                    (Some(r), _) if r.locked => "recording (hands-free)",
                    (Some(_), _) => "recording",
                    (None, 0) => "idle",
                    _ => "transcribing",
                };
                let mut text = format!("{state}\nmodel: {}", self.cfg.model.file);
                if let Some(d) = &self.download {
                    text += &format!("\ndownloading {}: {}% {}", d.label, d.percent, d.speed);
                }
                return Ok(text);
            }
            _ => bail!("unknown command"),
        }
        Ok("ok".into())
    }

    // ---- models

    fn installed(&self, file: &str) -> bool {
        models::find(file).is_ok_and(|m| m.installed())
    }

    fn can_transcribe(&self) -> bool {
        self.installed(VAD_FILE) && self.installed(&self.cfg.model.file)
    }

    /// Queue every file the current settings need but the folder does not have.
    fn fetch_missing(&mut self) {
        let mut files = vec![VAD_FILE.to_string(), self.cfg.model.file.clone()];
        if self.cfg.text.ai_editing {
            files.push(self.cfg.text.model.clone());
        }
        for file in files {
            match models::find(&file) {
                Ok(model) if !model.installed() => self.enqueue(model, None),
                Ok(_) => {}
                Err(e) => notify("Check config.toml", &format!("{e:#}")),
            }
        }
    }

    fn choose(&mut self, model: &Model, kind: Option<Kind>) -> Result<()> {
        if let Some(kind) = kind {
            models::set_kind(&model.file, kind)?;
        }
        match kind.or_else(|| model.kind()) {
            Some(Kind::Text) => self.use_text_model(&model.file),
            _ => self.use_model(&model.file),
        }
    }

    fn added(&mut self, result: Result<Model>) {
        self.activate(result, None);
    }

    fn activate(&mut self, result: Result<Model>, kind: Option<Kind>) {
        self.message.clear();
        let chosen = result.and_then(|model| self.choose(&model, kind));
        if let Err(e) = chosen {
            self.message = format!("{e:#}");
            notify("Could not add the model", &self.message);
        }
    }

    fn use_model(&mut self, file: &str) -> Result<()> {
        let model = models::find(file)?;
        self.message.clear();
        self.wanted = Some(model.file.clone());
        if model.installed() {
            self.worker.send(Job::UseModel(model.file));
        } else {
            self.enqueue(model, None);
        }
        Ok(())
    }

    fn use_text_model(&mut self, file: &str) -> Result<()> {
        let model = models::find(file)?;
        self.message.clear();
        self.wanted_text = Some(model.file.clone());
        if model.installed() {
            self.worker.send(Job::UseTextModel(model.file));
        } else {
            self.enqueue(model, None);
        }
        Ok(())
    }

    fn enqueue(&mut self, model: Model, kind: Option<Kind>) {
        let running = self
            .download
            .as_ref()
            .is_some_and(|d| d.label == model.label());
        if !running {
            match self.queue.iter_mut().find(|p| p.model == model) {
                Some(pending) if pending.kind.is_none() => pending.kind = kind,
                Some(_) => {}
                None => self.queue.push_back(Pending { model, kind }),
            }
        }
        self.next_download();
    }

    fn next_download(&mut self) {
        if self.download.is_some() {
            return;
        }
        let Some(Pending { model, kind }) = self.queue.pop_front() else {
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let received = Arc::new(AtomicU64::new(0));
        self.download = Some(Download {
            label: model.label(),
            percent: 0,
            cancel: cancel.clone(),
            received: received.clone(),
            before: 0,
            looked: Instant::now(),
            speed: String::new(),
        });
        if model.size > 50_000_000 {
            notify("Downloading a model", &model.label());
        }
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let (mut last, mut before) = (0, 0);
            let result = models::download(&model, &cancel, |done, total| {
                // A bigger step is what was already there from an earlier try.
                let step = done - before;
                before = done;
                if step <= models::STEP as u64 {
                    received.fetch_add(step, Ordering::Relaxed);
                }
                let percent = (done * 100 / total.max(1)) as u8;
                if percent != last {
                    last = percent;
                    let _ = tx.send(Event::Progress(percent));
                }
            });
            let _ = tx.send(Event::Downloaded(Pending { model, kind }, result));
        });
    }

    fn downloaded(&mut self, pending: Pending, result: Result<()>) {
        let Pending { model, kind } = pending;
        let cancelled = self
            .download
            .take()
            .is_some_and(|d| d.cancel.load(Ordering::Relaxed));
        match result {
            // One of the user's choice, so use it.
            Ok(()) if kind.is_some() || !model.parts.is_empty() => {
                let file = model.file.clone();
                let result = models::find(&file);
                self.activate(result, kind);
            }
            Ok(()) if self.wanted.as_deref() == Some(&model.file) => {
                self.worker.send(Job::UseModel(model.file));
            }
            Ok(()) if self.wanted_text.as_deref() == Some(&model.file) => {
                self.worker.send(Job::UseTextModel(model.file));
            }
            Ok(()) => {
                let in_use = [VAD_FILE, &self.cfg.text.model, &self.cfg.model.file];
                if in_use.contains(&model.file.as_str()) && self.can_transcribe() {
                    self.worker.send(Job::Reload);
                }
                if model.size > 50_000_000 {
                    notify("Model ready", &model.label());
                }
            }
            Err(_) if cancelled => {}
            Err(e) => {
                self.wanted = None;
                self.wanted_text = None;
                self.message = format!("The download failed: {e:#}");
                notify("Model download failed", &format!("{e:#}"));
            }
        }
        self.next_download();
    }

    fn checked(&mut self, result: Result<Updates>) {
        self.checking = false;
        self.message = match result {
            Err(e) => format!("Could not check for updates: {e:#}"),
            Ok(found) => {
                let mut lines = Vec::new();
                for m in &found.changed {
                    lines.push(format!("Update available: {}", m.label()));
                }
                if lines.is_empty() {
                    lines.push("Your models are the latest versions.".into());
                }
                self.updates = found.changed;
                lines.join("\n")
            }
        }
    }

    // ---- what the tray and the settings window show

    fn view(&self) -> View {
        View {
            recording: self.recording.is_some(),
            busy: self.jobs > 0,
            hotkey: self.cfg.hotkey.key.clone(),
            download: self.downloading(),
        }
    }

    fn downloading(&self) -> Option<(String, u8)> {
        self.download.as_ref().map(|d| (d.label.clone(), d.percent))
    }

    fn state(&self) -> State {
        let mut config = self.cfg.clone();
        if let Some(file) = &self.wanted {
            config.model.file = file.clone();
        }
        if let Some(file) = &self.wanted_text {
            config.text.model = file.clone();
        }
        let size: u64 = self.updates.iter().map(|m| m.size).sum();
        State {
            config,
            models: models::choices()
                .into_iter()
                .filter_map(|m| {
                    Some(Choice {
                        kind: m.kind()?,
                        label: m.label(),
                        installed: m.installed(),
                        own: m.repo.is_empty(),
                        file: m.file,
                    })
                })
                .collect(),
            autostart: autostart::enabled(),
            download: self.downloading(),
            speed: self
                .download
                .as_ref()
                .map_or(String::new(), |d| d.speed.clone()),
            checking: self.checking,
            updates: (size > 0).then(|| models::human(size)),
            message: self.message.clone(),
            window: self.window,
        }
    }

    fn refresh_tray(&mut self) {
        let view = self.view();
        if view != self.shown {
            self.shown = view.clone();
            if let Some(tray) = &self.tray {
                tray.update(move |t| t.set(view));
            }
        }
    }
}

/// A command that may start with the section the user picked from.
fn split_kind(text: &str) -> (Option<Kind>, &str) {
    match text.split_once(' ') {
        Some((first, rest)) => match Kind::parse(first) {
            Some(kind) => (Some(kind), rest),
            None => (None, text),
        },
        None => (None, text),
    }
}

/// A key the user picked may be taken from another program, but not the one that comes preset.
fn may_take(key: &str) -> bool {
    key != config::preset().hotkey.key
}

// ---- command socket

/// Doubles as the single-instance lock.
fn listen() -> Result<UnixListener> {
    let path = paths::socket();
    if UnixStream::connect(&path).is_ok() {
        bail!("LocalWhisper is already running");
    }
    let _ = std::fs::remove_file(&path);
    UnixListener::bind(&path).with_context(|| format!("opening {}", path.display()))
}

fn serve(listener: UnixListener, tx: Sender<Event>) {
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let mut line = String::new();
                if BufReader::new(&stream).read_line(&mut line).is_err() || line.is_empty() {
                    return;
                }
                let (reply, answer) = channel();
                let _ = tx.send(Event::Command(line.trim().to_string(), reply));
                if let Ok(text) = answer.recv_timeout(Duration::from_secs(10)) {
                    let _ = (&stream).write_all(text.as_bytes());
                }
            });
        }
    });
}

/// Send one command to the running app.
pub fn send(command: &str) -> Result<String> {
    let mut stream = UnixStream::connect(paths::socket())
        .context("LocalWhisper is not running; start it with `localwhisper`")?;
    writeln!(stream, "{command}")?;
    let mut answer = String::new();
    std::io::Read::read_to_string(&mut stream, &mut answer)?;
    match answer.strip_prefix("error: ") {
        Some(why) => bail!("{why}"),
        None => Ok(answer),
    }
}

pub fn running() -> bool {
    UnixStream::connect(paths::socket()).is_ok()
}

pub fn notify(title: &str, body: &str) {
    eprintln!("{title}: {body}");
    let send = || -> zbus::Result<()> {
        let hints = std::collections::HashMap::<&str, zbus::zvariant::Value>::new();
        zbus::blocking::Connection::session()?.call_method(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            Some("org.freedesktop.Notifications"),
            "Notify",
            &(
                "LocalWhisper",
                0u32,
                "audio-input-microphone",
                title,
                body,
                Vec::<&str>::new(),
                hints,
                6000i32,
            ),
        )?;
        Ok(())
    };
    if let Err(e) = send() {
        eprintln!("notification: {e}");
    }
}

#[cfg(test)]
#[test]
fn commands_may_name_a_section() {
    assert_eq!(
        split_kind("voice /tmp/a b.gguf"),
        (Some(Kind::Voice), "/tmp/a b.gguf")
    );
    assert_eq!(
        split_kind("text {\"file\":\"x\"}"),
        (Some(Kind::Text), "{\"file\":\"x\"}")
    );
    assert_eq!(split_kind("{\"file\":\"x\"}"), (None, "{\"file\":\"x\"}"));
}
