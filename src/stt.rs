//! Speech recognition: Silero finds the speech, the voice model transcribes it. Whisper models in
//! the .bin format run in whisper.cpp, GGUF models of any kind in transcribe.cpp.

use crate::audio::RATE;
use crate::config::Model;
use crate::models::VAD_FILE;
use crate::paths;
use anyhow::{Context, Result, bail};
use std::time::{Duration, Instant};
use transcribe_cpp::{
    Backend, Capabilities, Feature, ModelOptions, RunOptions, Session, TimestampKind,
};
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
    WhisperVadContext, WhisperVadContextParams, WhisperVadParams, get_lang_str,
};

/// Whisper hears 30 s at a time; staying below that lets every cut fall in a pause.
const MAX_CHUNK: usize = 28 * RATE as usize;
/// Longest pause kept between two stretches of speech.
const MAX_GAP: usize = RATE as usize / 2;

enum Voice {
    Whisper(WhisperState),
    Other(Session, Capabilities),
}

pub struct Engine {
    voice: Voice,
    vad: WhisperVadContext,
    /// All but the file and `use_gpu` may change while loaded.
    pub cfg: Model,
}

pub fn check_language(code: &str) -> Result<()> {
    if code != "auto" && whisper_rs::get_lang_id(code).is_none() {
        bail!("unknown language \"{code}\"");
    }
    Ok(())
}

/// Code and English name of every language the models know.
pub fn languages() -> impl Iterator<Item = (&'static str, &'static str)> {
    (0..=whisper_rs::get_lang_max_id()).filter_map(|id| {
        Some((
            whisper_rs::get_lang_str(id)?,
            whisper_rs::get_lang_str_full(id)?,
        ))
    })
}

pub struct Transcript {
    pub text: String,
    /// Language code, as configured or detected.
    pub language: String,
}

impl Engine {
    pub fn load(cfg: &Model) -> Result<Self> {
        let started = Instant::now();
        let path = |file: &str| -> Result<String> {
            let p = paths::models().join(file);
            if !p.is_file() {
                bail!("model not found: {}", p.display());
            }
            Ok(p.to_string_lossy().into_owned())
        };
        let file = path(&cfg.file)?;
        let voice = if cfg.file.ends_with(".gguf") {
            load_other(&file, cfg.use_gpu)
        } else {
            load_whisper(file, cfg.use_gpu)
        };
        let voice = voice.with_context(|| format!("loading {}", cfg.file))?;
        // For the silence detector. The last call counts, so this is after the voice model.
        whisper_rs::install_logging_hooks();
        let mut vad_params = WhisperVadContextParams::default();
        vad_params.set_n_threads(4);
        vad_params.set_use_gpu(false);
        let vad = WhisperVadContext::new(&path(VAD_FILE)?, vad_params)
            .context("loading the silence detector")?;
        let mut engine = Self {
            voice,
            vad,
            cfg: cfg.clone(),
        };
        engine.practise()?;
        eprintln!("loaded {} in {:.1?}", cfg.file, started.elapsed());
        Ok(engine)
    }

    /// The first use compiles programs for the graphics card. Do that now, not in the middle of the
    /// first dictation. Whisper always hears 30 s, the others need more programs for longer speech.
    fn practise(&mut self) -> Result<()> {
        let started = Instant::now();
        for seconds in [1, 4, 8, 16] {
            self.run(&vec![0.0; seconds * RATE as usize], "")?;
            let compiled = started.elapsed() > Duration::from_secs(2);
            if !compiled || !self.cfg.use_gpu || matches!(self.voice, Voice::Whisper(_)) {
                break;
            }
        }
        Ok(())
    }

    pub fn transcribe(&mut self, audio: &[f32]) -> Result<Transcript> {
        let mut text = String::new();
        let mut language = self.cfg.language.clone();
        for chunk in self.speech_chunks(audio)? {
            let (part, lang) = self.run(&chunk, &text)?;
            language = lang;
            let part = part.trim();
            if !part.is_empty() {
                if !text.is_empty() {
                    text.push(' ');
                }
                text.push_str(part);
            }
        }
        if language.is_empty() && crate::text::is_english(&text) {
            language = "en".into();
        }
        Ok(Transcript { text, language })
    }

    /// Cut out silence and split at pauses. Empty when nobody spoke.
    fn speech_chunks(&mut self, audio: &[f32]) -> Result<Vec<Vec<f32>>> {
        let mut params = WhisperVadParams::new();
        params.set_threshold(0.4);
        params.set_min_speech_duration(120);
        params.set_min_silence_duration(250);
        params.set_max_speech_duration((MAX_CHUNK / RATE as usize) as f32 - 1.0);
        params.set_speech_pad(200);
        let segments = self.vad.segments_from_samples(params, audio)?;
        // Timestamps are in hundredths of a second.
        let at = |cs: f32| ((cs / 100.0 * RATE as f32) as usize).min(audio.len());
        Ok(join_segments(
            audio,
            segments.map(|s| (at(s.start), at(s.end))),
        ))
    }

    /// The text of one chunk, and its language.
    fn run(&mut self, audio: &[f32], previous: &str) -> Result<(String, String)> {
        // Whisper rejects clips under a second, and others do better with a little room too.
        let mut padded;
        let min = RATE as usize * 5 / 4;
        let audio = if audio.len() < min {
            padded = audio.to_vec();
            padded.resize(min, 0.0);
            &padded
        } else {
            audio
        };
        match &mut self.voice {
            Voice::Whisper(state) => run_whisper(state, &self.cfg, audio, previous),
            Voice::Other(session, can) => run_other(session, can, &self.cfg, audio, previous),
        }
    }
}

fn load_whisper(file: String, use_gpu: bool) -> Result<Voice> {
    whisper_rs::install_logging_hooks();
    let params = WhisperContextParameters {
        use_gpu,
        flash_attn: true,
        ..Default::default()
    };
    let ctx = WhisperContext::new_with_params(file, params)?;
    Ok(Voice::Whisper(ctx.create_state()?))
}

fn load_other(file: &str, use_gpu: bool) -> Result<Voice> {
    transcribe_cpp::disable_logging();
    let options = ModelOptions {
        backend: if use_gpu { Backend::Auto } else { Backend::Cpu },
        ..Default::default()
    };
    let model = transcribe_cpp::Model::load_with(file, &options)?;
    Ok(Voice::Other(model.session()?, model.capabilities()?))
}

fn run_whisper(
    state: &mut WhisperState,
    cfg: &Model,
    audio: &[f32],
    previous: &str,
) -> Result<(String, String)> {
    let mut p = FullParams::new(SamplingStrategy::BeamSearch {
        beam_size: 5,
        patience: -1.0,
    });
    p.set_n_threads(std::thread::available_parallelism().map_or(4, |n| n.get().min(8)) as i32);
    p.set_language(Some(&cfg.language));
    p.set_no_context(true);
    p.set_no_timestamps(true);
    p.set_suppress_blank(true);
    p.set_suppress_nst(true);
    p.set_print_special(false);
    p.set_print_progress(false);
    p.set_print_realtime(false);
    p.set_print_timestamps(false);
    let prompt = prompt(&cfg.vocabulary, previous);
    if !prompt.is_empty() {
        p.set_initial_prompt(&prompt);
    }
    state.full(p, audio)?;
    let text = state
        .as_iter()
        .filter_map(|s| s.to_str_lossy().ok())
        .collect::<String>();
    let lang = get_lang_str(state.full_lang_id_from_state()).unwrap_or("en");
    Ok((text, lang.to_string()))
}

/// Models differ in what they support, so leave out what this one would reject.
fn run_other(
    session: &mut Session,
    can: &Capabilities,
    cfg: &Model,
    audio: &[f32],
    previous: &str,
) -> Result<(String, String)> {
    let model = session.model();
    let knows = |code: &str| can.languages.iter().any(|l| l == code);
    let language = if knows(&cfg.language) {
        Some(cfg.language.clone())
    } else if can.supports_language_detect {
        None
    } else {
        can.languages.first().cloned()
    };
    let mut options = RunOptions {
        language: language.clone(),
        timestamps: TimestampKind::None,
        ..Default::default()
    };
    if model.supports(Feature::Vocabulary) {
        options.vocabulary = cfg.vocabulary.clone();
    }
    if model.supports(Feature::ContextPrompt) && !previous.is_empty() {
        options.prompt = Some(prompt(&[], previous));
    }
    use transcribe_cpp::Error::{OutputRepetition, OutputTruncated};
    let heard = match session.run(audio, &options) {
        Ok(heard) => heard,
        // It went on for too long. What there is beats nothing.
        Err(
            OutputTruncated {
                partial: Some(heard),
                ..
            }
            | OutputRepetition {
                partial: Some(heard),
                ..
            },
        ) => *heard,
        Err(e) => return Err(e.into()),
    };
    let language = heard.language.or(language).unwrap_or_default();
    Ok((heard.text, language))
}

/// Vocabulary hint plus the tail of what was already said, so long dictation stays consistent.
fn prompt(vocabulary: &[String], previous: &str) -> String {
    let mut prompt = String::new();
    if !vocabulary.is_empty() {
        prompt = format!("Glossary: {}.", vocabulary.join(", "));
    }
    let start = previous.char_indices().rev().nth(199).map_or(0, |(i, _)| i);
    let tail = &previous[start..];
    // Do not begin mid-word.
    let tail = if start > 0 {
        tail.split_once(' ').map_or("", |(_, t)| t)
    } else {
        tail
    };
    if !prompt.is_empty() && !tail.is_empty() {
        prompt.push(' ');
    }
    prompt + tail
}

fn join_segments(audio: &[f32], segments: impl Iterator<Item = (usize, usize)>) -> Vec<Vec<f32>> {
    let mut chunks: Vec<Vec<f32>> = Vec::new();
    let mut last_end = 0;
    for (start, end) in segments {
        let start = start.max(last_end);
        if end <= start {
            continue;
        }
        let gap = (start - last_end).min(MAX_GAP);
        match chunks.last_mut() {
            Some(c) if c.len() + gap + (end - start) <= MAX_CHUNK => {
                c.extend_from_slice(&audio[start - gap..end])
            }
            _ => chunks.push(audio[start..end].to_vec()),
        }
        last_end = end;
    }
    chunks
}
