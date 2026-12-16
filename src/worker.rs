//! Background thread that owns the models: audio in, text in the focused window out.

use crate::config::Config;
use crate::editor::Editor;
use crate::insert::{self, Inserter};
use crate::models::{self, VAD_FILE};
use crate::stt::{Engine, Transcript};
use crate::{history, text};
use anyhow::{Context, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// "Scratch that" on its own only reaches back this far.
const UNDO_WINDOW: Duration = Duration::from_secs(60);

pub enum Job {
    /// The app has started: load the models, unless they are only wanted for each dictation.
    Start,
    /// Speech is on its way: load the models and keep them until `Transcribe` or `Nothing`.
    Listen,
    /// No speech after all.
    Nothing,
    Transcribe(Vec<f32>),
    /// Handle text as if it had just been heard, to try out spoken commands.
    Simulate(String),
    UseModel(String),
    /// Files changed on disk.
    Reload,
    /// New settings. The speech model is changed with `UseModel` instead.
    Configure(Box<Config>),
    Quit,
}

pub enum Outcome {
    Inserted(String),
    Undone,
    /// Nothing was said. `muted` means the microphone delivered pure silence.
    Silent {
        muted: bool,
    },
    /// The text could not be inserted, but it is on the clipboard.
    Copied(String, String),
    Failed(String),
}

pub enum Report {
    Job(Outcome),
    /// The model that is now in use, or why switching failed.
    Model(Result<String>),
    /// Why there is no AI editing for now.
    NoEditor(anyhow::Error),
}

/// Whether the dictation key is down, and since when it has been up.
#[derive(Clone, Default)]
pub struct KeyState(Arc<Mutex<(bool, Option<Instant>)>>);

impl KeyState {
    pub fn set(&self, down: bool) {
        *self.0.lock().unwrap() = (down, (!down).then(Instant::now));
    }

    /// Pasting while Meta is still held would trigger some other shortcut.
    fn wait_released(&self) {
        let deadline = Instant::now() + Duration::from_secs(60);
        while Instant::now() < deadline {
            match *self.0.lock().unwrap() {
                (false, None) => return,
                (false, Some(t)) if t.elapsed() > Duration::from_millis(120) => return,
                _ => {}
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

pub struct Worker {
    tx: Sender<Job>,
    thread: Option<JoinHandle<()>>,
    /// It is only loading models, and not for a finished recording.
    loading: Arc<AtomicBool>,
}

impl Worker {
    pub fn start(cfg: &Config, keys: KeyState, report: impl Fn(Report) + Send + 'static) -> Self {
        let (tx, rx) = channel();
        let cfg = cfg.clone();
        let loading = Arc::new(AtomicBool::new(false));
        let flag = loading.clone();
        let thread = std::thread::spawn(move || State::new(cfg, keys).run(rx, &flag, report));
        Self {
            tx,
            thread: Some(thread),
            loading,
        }
    }

    pub fn send(&self, job: Job) {
        let _ = self.tx.send(job);
    }

    /// Before the process ends: wait for running work and release the GPU. Unless a dictation is
    /// `pending`, models that are still loading are not waited for.
    pub fn finish(&mut self, pending: bool) {
        self.send(Job::Quit);
        let Some(thread) = self.thread.take() else {
            return;
        };
        while !thread.is_finished() {
            if !pending && self.loading.load(Ordering::SeqCst) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

fn inserter(cfg: &Config) -> Inserter {
    Inserter::new(&cfg.insert).unwrap_or_else(|e| {
        eprintln!("{e:#}");
        Inserter::copy_only(&cfg.insert)
    })
}

struct State {
    cfg: Config,
    keys: KeyState,
    engine: Option<Engine>,
    editor: Option<Editor>,
    /// Between `Listen` and the end of that recording.
    listening: bool,
    /// The text model did not load. It is not tried again on every dictation.
    editor_failed: bool,
    /// Why, until that has been reported.
    trouble: Option<anyhow::Error>,
    inserter: Inserter,
    /// Length of the last insertion and when it happened.
    last: Option<(usize, Instant)>,
}

impl State {
    fn new(cfg: Config, keys: KeyState) -> Self {
        let inserter = inserter(&cfg);
        Self {
            cfg,
            keys,
            engine: None,
            editor: None,
            listening: false,
            editor_failed: false,
            trouble: None,
            inserter,
            last: None,
        }
    }

    fn run(mut self, rx: Receiver<Job>, loading: &AtomicBool, report: impl Fn(Report)) {
        loop {
            loading.store(false, Ordering::SeqCst);
            if let Some(why) = self.trouble.take() {
                report(Report::NoEditor(why));
            }
            let loaded = self.engine.is_some() || self.editor.is_some();
            let idle = match self.cfg.model.unload_after_minutes {
                _ if self.listening || !loaded => Duration::MAX,
                // Only if no other work is waiting.
                _ if !self.cfg.model.keep_loaded => Duration::ZERO,
                0 => Duration::MAX,
                m => Duration::from_secs(m.saturating_mul(60)),
            };
            let job = rx.recv_timeout(idle);
            let loads = !matches!(
                job,
                Err(_) | Ok(Job::Transcribe(_) | Job::Simulate(_) | Job::Nothing | Job::Quit)
            );
            loading.store(loads, Ordering::SeqCst);
            match job {
                Ok(Job::Start) if !self.cfg.model.keep_loaded => {}
                Ok(Job::Nothing) => self.listening = false,
                Ok(job @ (Job::Start | Job::Listen)) => {
                    self.listening = matches!(job, Job::Listen);
                    if let Err(e) = self.warm() {
                        report(Report::Job(Outcome::Failed(format!("{e:#}"))));
                    }
                }
                Ok(Job::Transcribe(audio)) => {
                    self.listening = false;
                    let outcome = self
                        .dictate(&audio)
                        .unwrap_or_else(|e| Outcome::Failed(format!("{e:#}")));
                    report(Report::Job(outcome));
                    self.inserter.restore_clipboard();
                    // By now the GPU has all it needs.
                    llama_cpp_sys_2::shaders::free();
                }
                Ok(Job::Simulate(text)) => {
                    self.warm_editor();
                    let heard = Transcript {
                        text,
                        language: "en".into(),
                    };
                    let outcome = self
                        .deliver(heard)
                        .unwrap_or_else(|e| Outcome::Failed(format!("{e:#}")));
                    report(Report::Job(outcome));
                    self.inserter.restore_clipboard();
                }
                Ok(Job::UseModel(file)) => report(Report::Model(self.use_model(file))),
                Ok(Job::Reload) => {
                    self.engine = None;
                    self.editor = None;
                    self.editor_failed = false;
                    if let Err(e) = self.warm() {
                        report(Report::Job(Outcome::Failed(format!("{e:#}"))));
                    }
                }
                Ok(Job::Configure(cfg)) => self.configure(*cfg),
                Err(RecvTimeoutError::Timeout) => {
                    self.unload();
                }
                Ok(Job::Quit) | Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// Give back the memory of both models. The next dictation loads them again.
    fn unload(&mut self) {
        self.engine = None;
        self.editor = None;
        llama_cpp_sys_2::shaders::free();
        // Otherwise the C library keeps much of it for later use.
        unsafe { libc::malloc_trim(0) };
        eprintln!("unloaded the voice and text models");
    }

    fn configure(&mut self, mut cfg: Config) {
        cfg.model.file = self.cfg.model.file.clone();
        let old = std::mem::replace(&mut self.cfg, cfg);
        if old.insert != self.cfg.insert {
            self.inserter = inserter(&self.cfg);
        }
        if old.model.use_gpu != self.cfg.model.use_gpu {
            self.engine = None;
            self.editor = None;
        }
        // The old text model stays in use while the new one is downloaded.
        let switched = old.text.model != self.cfg.text.model
            && models::find(&self.cfg.text.model).is_ok_and(|m| m.installed());
        if switched || !self.cfg.text.ai_editing {
            self.editor = None;
        }
        self.editor_failed = false;
        if let Some(engine) = &mut self.engine {
            engine.cfg = self.cfg.model.clone();
            self.warm_editor();
        }
    }

    /// One after the other: both engines share the GPU library.
    fn warm(&mut self) -> Result<()> {
        if self.engine.is_none() {
            self.engine = Some(Engine::load(&self.cfg.model)?);
        }
        self.warm_editor();
        Ok(())
    }

    fn warm_editor(&mut self) {
        let wanted = self.cfg.text.ai_editing
            && self.editor.is_none()
            && !self.editor_failed
            && models::find(&self.cfg.text.model).is_ok_and(|m| m.installed());
        if !wanted {
            return;
        }
        match Editor::load(&self.cfg.text.model, self.cfg.model.use_gpu) {
            Ok(editor) => self.editor = Some(editor),
            Err(e) => {
                self.editor_failed = true;
                self.trouble = Some(e);
            }
        }
    }

    /// The old model stays in use when the new one does not load.
    fn use_model(&mut self, file: String) -> Result<String> {
        let mut cfg = self.cfg.model.clone();
        cfg.file = file.clone();
        self.engine = Some(Engine::load(&cfg)?);
        self.cfg.model = cfg;
        self.warm_editor();
        Ok(file)
    }

    fn dictate(&mut self, audio: &[f32]) -> Result<Outcome> {
        let started = Instant::now();
        self.warm()?;
        let engine = self.engine.as_mut().context("no model is loaded")?;
        let heard = engine.transcribe(audio)?;
        let heard_in = started.elapsed();
        let outcome = self.deliver(heard)?;
        eprintln!(
            "{:.1} s of audio: heard in {:.0?}, inserted after {:.0?}",
            audio.len() as f32 / crate::audio::RATE as f32,
            heard_in,
            started.elapsed()
        );
        Ok(match outcome {
            Outcome::Silent { .. } => Outcome::Silent {
                muted: audio.iter().all(|s| s.abs() < 0.0005),
            },
            other => other,
        })
    }

    /// Edit the text and put it in the focused window.
    fn deliver(&mut self, heard: Transcript) -> Result<Outcome> {
        if self.cfg.text.voice_commands && heard.language == "en" && text::is_undo(&heard.text) {
            return self.undo();
        }
        let output = self.polish(&heard.text, &heard.language);
        if output.is_empty() {
            return Ok(Outcome::Silent { muted: false });
        }
        if self.cfg.history.enabled
            && let Err(e) = history::add(&output, &heard.text)
        {
            eprintln!("history: {e:#}");
        }

        let mut insertion = output.clone();
        if self.cfg.text.trailing_space && !insertion.ends_with('\n') {
            insertion.push(' ');
        }
        self.keys.wait_released();
        match self.inserter.insert(&insertion) {
            Ok(()) => {
                self.last = Some((insertion.chars().count(), Instant::now()));
                Ok(Outcome::Inserted(output))
            }
            Err(e) => {
                self.inserter.forget_clipboard();
                insert::copy(&output)?;
                Ok(Outcome::Copied(output, format!("{e:#}")))
            }
        }
    }

    fn polish(&mut self, raw: &str, language: &str) -> String {
        let cfg = self.cfg.text.clone();
        text::clean(raw, language, &cfg, |t| {
            let editor = self.editor.as_mut()?;
            match editor.edit(t) {
                Ok(edited) => Some(edited),
                Err(e) => {
                    eprintln!("AI editing failed, using simple rules: {e:#}");
                    // Restart it next time.
                    self.editor = None;
                    None
                }
            }
        })
    }

    fn undo(&mut self) -> Result<Outcome> {
        match self.last.take() {
            Some((length, at)) if at.elapsed() < UNDO_WINDOW => {
                self.keys.wait_released();
                self.inserter.erase(length)?;
                Ok(Outcome::Undone)
            }
            _ => Ok(Outcome::Silent { muted: false }),
        }
    }
}

/// Run one clip through the same steps as a dictation, without inserting anything.
pub fn transcribe_file(cfg: &Config, audio: &[f32]) -> Result<(String, String)> {
    for file in [VAD_FILE, &cfg.model.file] {
        anyhow::ensure!(
            models::find(file)?.installed(),
            "{file} is missing; get it with `localwhisper models use {}`",
            cfg.model.file
        );
    }
    let mut cfg = cfg.clone();
    cfg.insert.method = crate::config::Method::Copy;
    let mut state = State::new(cfg, KeyState::default());
    state.warm()?;
    let started = Instant::now();
    let heard = state
        .engine
        .as_mut()
        .context("no model is loaded")?
        .transcribe(audio)?;
    let heard_in = started.elapsed();
    let output = state.polish(&heard.text, &heard.language);
    if let Some(why) = &state.trouble {
        eprintln!("no AI editing: {why:#}");
    }
    eprintln!(
        "speech {heard_in:.0?}, with editing {:.0?}",
        started.elapsed()
    );
    Ok((heard.text, output))
}
