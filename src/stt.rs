//! Speech recognition: Silero finds the speech, Whisper transcribes it.

use crate::audio::RATE;
use crate::config::Model;
use crate::models::VAD_FILE;
use crate::paths;
use anyhow::{Context, Result, bail};
use std::time::Instant;
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
    WhisperVadContext, WhisperVadContextParams, WhisperVadParams, get_lang_str,
};

/// Whisper hears 30 s at a time; staying below that lets every cut fall in a pause.
const MAX_CHUNK: usize = 28 * RATE as usize;
/// Longest pause kept between two stretches of speech.
const MAX_GAP: usize = RATE as usize / 2;

pub struct Engine {
    state: WhisperState,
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
        whisper_rs::install_logging_hooks();
        let path = |file: &str| -> Result<String> {
            let p = paths::models().join(file);
            if !p.is_file() {
                bail!("model not found: {}", p.display());
            }
            Ok(p.to_string_lossy().into_owned())
        };
        let params = WhisperContextParameters {
            use_gpu: cfg.use_gpu,
            flash_attn: true,
            ..Default::default()
        };
        let ctx = WhisperContext::new_with_params(path(&cfg.file)?, params)
            .with_context(|| format!("loading {}", cfg.file))?;
        let mut vad_params = WhisperVadContextParams::default();
        vad_params.set_n_threads(4);
        vad_params.set_use_gpu(false);
        let vad = WhisperVadContext::new(&path(VAD_FILE)?, vad_params)
            .context("loading the silence detector")?;
        let mut engine = Self {
            state: ctx.create_state()?,
            vad,
            cfg: cfg.clone(),
        };
        // First GPU run compiles shaders; do it now rather than on the first dictation.
        engine.run(&vec![0.0; RATE as usize], "")?;
        eprintln!("loaded {} in {:.1?}", cfg.file, started.elapsed());
        Ok(engine)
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

    fn run(&mut self, audio: &[f32], previous: &str) -> Result<(String, String)> {
        let mut p = FullParams::new(SamplingStrategy::BeamSearch {
            beam_size: 5,
            patience: -1.0,
        });
        p.set_n_threads(std::thread::available_parallelism().map_or(4, |n| n.get().min(8)) as i32);
        p.set_language(Some(&self.cfg.language));
        p.set_translate(self.cfg.translate);
        p.set_no_context(true);
        p.set_no_timestamps(true);
        p.set_suppress_blank(true);
        p.set_suppress_nst(true);
        p.set_print_special(false);
        p.set_print_progress(false);
        p.set_print_realtime(false);
        p.set_print_timestamps(false);
        let prompt = prompt(&self.cfg.vocabulary, previous);
        if !prompt.is_empty() {
            p.set_initial_prompt(&prompt);
        }
        // Whisper rejects clips under a second.
        let min = RATE as usize * 5 / 4;
        if audio.len() < min {
            let mut padded = audio.to_vec();
            padded.resize(min, 0.0);
            self.state.full(p, &padded)?;
        } else {
            self.state.full(p, audio)?;
        }
        let text = self
            .state
            .as_iter()
            .filter_map(|s| s.to_str_lossy().ok())
            .collect::<String>();
        let lang = get_lang_str(self.state.full_lang_id_from_state()).unwrap_or("en");
        Ok((text, lang.to_string()))
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_join_until_full_and_long_gaps_shrink() {
        let s = RATE as usize;
        let audio = vec![0.0; 100 * s];
        let chunks = join_segments(&audio, [(s, 3 * s), (10 * s, 12 * s)].into_iter());
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].len(), 4 * s + MAX_GAP);
        let chunks = join_segments(
            &audio,
            [(0, 20 * s), (21 * s, 40 * s), (40 * s, 45 * s)].into_iter(),
        );
        assert_eq!(
            chunks.iter().map(Vec::len).collect::<Vec<_>>(),
            [20 * s, 24 * s]
        );
        assert!(join_segments(&audio, [].into_iter()).is_empty());
    }

    #[test]
    fn prompt_is_safe_on_unicode() {
        let p = prompt(&["Plasma".into()], &"größe ".repeat(80));
        assert!(p.starts_with("Glossary: Plasma. größe"));
    }

    /// Needs the models: `cargo test --release -- --ignored --test-threads 1`
    #[test]
    #[ignore]
    fn transcribes_real_speech() {
        let clip = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/jfk.wav");
        let speech = crate::audio::read_wav(clip.as_ref()).unwrap();
        let want = "And so, my fellow Americans, ask not what your country can do for you, ask what you can do for your country.";
        let mut cfg = crate::config::preset().model;
        for file in ["ggml-large-v3-turbo-q5_0.bin", "ggml-large-v3-turbo.bin"] {
            cfg.file = file.into();
            let mut engine = Engine::load(&cfg).unwrap();
            for _ in 0..2 {
                let started = Instant::now();
                assert_eq!(engine.transcribe(&speech).unwrap().text, want, "{file}");
                eprintln!("{file}: {:.0?}", started.elapsed());
            }
            let long: Vec<f32> = speech
                .iter()
                .copied()
                .cycle()
                .take(speech.len() * 10)
                .collect();
            let started = Instant::now();
            let text = engine.transcribe(&long).unwrap().text;
            eprintln!("110 s: {:.1?}", started.elapsed());
            assert_eq!(text, [want; 10].join(" "));
            assert_eq!(
                engine
                    .transcribe(&vec![0.0; 5 * RATE as usize])
                    .unwrap()
                    .text,
                ""
            );
        }
    }
}
