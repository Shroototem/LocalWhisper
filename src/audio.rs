//! Microphone capture at 16 kHz mono (on Linux the sound server resamples) and short cue sounds.

use anyhow::{Context, Result, anyhow, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, StreamConfig};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const RATE: u32 = 16_000;

/// Latest loudness, 0..1, shared with the overlay.
#[derive(Clone, Default)]
pub struct Level(Arc<AtomicU32>);

impl Level {
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
    fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed)
    }
}

#[cfg(windows)]
fn host() -> Result<cpal::Host> {
    Ok(cpal::default_host())
}

#[cfg(target_os = "linux")]
fn host() -> Result<cpal::Host> {
    cpal::host_from_id(cpal::HostId::PulseAudio)
        .or_else(|_| Ok::<_, cpal::Error>(cpal::default_host()))
        .context("no audio system found")
}

fn name(device: &cpal::Device) -> String {
    device
        .description()
        .map(|d| d.name().to_string())
        .unwrap_or_default()
}

pub fn input_names() -> Result<Vec<String>> {
    Ok(host()?.input_devices()?.map(|d| name(&d)).collect())
}

fn input_device(wanted: &str) -> Result<cpal::Device> {
    let host = host()?;
    if wanted.is_empty() {
        return host.default_input_device().context("no microphone found");
    }
    let needle = wanted.to_lowercase();
    host.input_devices()?
        .find(|d| name(d).to_lowercase().contains(&needle))
        .ok_or_else(|| anyhow!("no microphone matches \"{wanted}\""))
}

pub struct Recorder {
    stream: cpal::Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    level: Level,
}

impl Recorder {
    pub fn start(device: &str, level: Level) -> Result<Self> {
        let device = input_device(device)?;
        let samples = Arc::new(Mutex::new(Vec::with_capacity(RATE as usize * 60)));
        #[cfg(target_os = "linux")]
        let config = StreamConfig {
            channels: 1,
            sample_rate: RATE,
            buffer_size: BufferSize::Fixed(RATE / 50),
        };
        #[cfg(windows)]
        let config = device
            .default_input_config()
            .context("the microphone cannot be used")?
            .config();
        #[cfg(windows)]
        let mut resampler = crate::resample::Resampler::new(config.sample_rate, config.channels);
        let (buf, lvl) = (samples.clone(), level.clone());
        let stream = device.build_input_stream(
            config,
            move |data: &[f32], _: &_| {
                #[cfg(windows)]
                let data = &resampler.push(data)[..];
                buf.lock().unwrap().extend_from_slice(data);
                // Map roughly -55..-15 dBFS onto 0..1 so normal speech fills the meter.
                let power = data.iter().map(|s| s * s).sum::<f32>() / data.len().max(1) as f32;
                let db = 10.0 * power.max(1e-10).log10();
                lvl.set(((db + 55.0) / 40.0).clamp(0.0, 1.0));
            },
            |e| eprintln!("microphone: {e}"),
            Some(Duration::from_secs(3)),
        )?;
        stream.play()?;
        Ok(Self {
            stream,
            samples,
            level,
        })
    }

    /// Stop after a short tail, so the last syllable is not clipped.
    pub fn finish(self) -> Vec<f32> {
        std::thread::sleep(Duration::from_millis(150));
        self.stop()
    }

    pub fn stop(self) -> Vec<f32> {
        drop(self.stream);
        self.level.set(0.0);
        std::mem::take(&mut *self.samples.lock().unwrap())
    }
}

#[derive(Clone, Copy)]
pub enum Cue {
    Start,
    Stop,
    Cancel,
    Error,
}

/// Play a soft two-note cue without blocking.
pub fn play(cue: Cue) {
    std::thread::spawn(move || {
        if let Err(e) = play_blocking(cue) {
            eprintln!("sound: {e:#}");
        }
    });
}

fn play_blocking(cue: Cue) -> Result<()> {
    const OUT: u32 = 48_000;
    let notes: [f32; 2] = match cue {
        Cue::Start => [587.3, 880.0],
        Cue::Stop => [880.0, 587.3],
        Cue::Cancel => [440.0, 330.0],
        Cue::Error => [220.0, 220.0],
    };
    let per_note = OUT as usize * 70 / 1000;
    let tone: Vec<f32> = notes
        .iter()
        .flat_map(|&f| {
            (0..per_note).map(move |i| {
                let t = i as f32 / per_note as f32;
                let fade = (t * std::f32::consts::PI).sin();
                (i as f32 / OUT as f32 * f * std::f32::consts::TAU).sin() * fade * 0.12
            })
        })
        .collect();
    let total = Duration::from_secs_f32(tone.len() as f32 / OUT as f32);
    let device = host()?
        .default_output_device()
        .context("no output device")?;
    let config = StreamConfig {
        channels: 2,
        sample_rate: OUT,
        buffer_size: BufferSize::Default,
    };
    let mut at = 0;
    let stream = device.build_output_stream(
        config,
        move |out: &mut [f32], _: &_| {
            for frame in out.chunks_mut(2) {
                frame.fill(tone.get(at).copied().unwrap_or(0.0));
                at += 1;
            }
        },
        |_| {},
        Some(Duration::from_secs(2)),
    )?;
    stream.play()?;
    std::thread::sleep(total + Duration::from_millis(600));
    Ok(())
}

/// Read a WAV file as 16 kHz mono, for `localwhisper transcribe`.
pub fn read_wav(path: &std::path::Path) -> Result<Vec<f32>> {
    let file = std::fs::read(path).with_context(|| format!("opening {}", path.display()))?;
    let wave = file
        .get(12..)
        .filter(|_| &file[..4] == b"RIFF" && &file[8..12] == b"WAVE");
    let mut rest = wave.with_context(|| format!("{} is not a WAV file", path.display()))?;
    let (mut format, mut samples) = (&[][..], None);
    while rest.len() >= 8 {
        let size = u32::from_le_bytes(rest[4..8].try_into()?) as usize;
        // A recording that was cut off still has its samples.
        let body = rest.get(8..8 + size).unwrap_or(&rest[8..]);
        match &rest[..4] {
            b"fmt " => format = body,
            b"data" => samples = Some(body),
            _ => {}
        }
        rest = rest.get(8 + size + size % 2..).unwrap_or_default();
    }
    let (Some(samples), true) = (samples, format.len() >= 16) else {
        bail!("{} is damaged", path.display());
    };
    let number = |at: usize, bytes: usize| {
        format[at..at + bytes]
            .iter()
            .rev()
            .fold(0, |n, &b| n << 8 | u32::from(b))
    };
    let (mut kind, channels, rate, bits) =
        (number(0, 2), number(2, 2), number(4, 4), number(14, 2));
    if kind == 0xfffe && format.len() >= 26 {
        kind = number(24, 2);
    }
    if rate != RATE {
        bail!(
            "expected a 16 kHz WAV, got {rate} Hz. Convert it with: ffmpeg -i INPUT -ar 16000 -ac 1 out.wav"
        );
    }
    let raw: Vec<f32> = match (kind, bits) {
        (3, 32) => samples
            .as_chunks()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect(),
        (1, 8) => samples
            .iter()
            .map(|&b| (f32::from(b) - 128.0) / 128.0)
            .collect(),
        (1, 16 | 24 | 32) => {
            let width = bits as usize / 8;
            let whole = samples.chunks_exact(width).map(|b| {
                // Into the top bytes, so every width has the same scale.
                let mut value = [0; 4];
                value[4 - width..].copy_from_slice(b);
                i32::from_le_bytes(value) as f32 / 2_147_483_648.0
            });
            whole.collect()
        }
        _ => bail!("only plain WAV files are supported, not format {kind} with {bits}-bit samples"),
    };
    let ch = channels.max(1) as usize;
    Ok(raw
        .chunks(ch)
        .map(|f| f.iter().sum::<f32>() / ch as f32)
        .collect())
}
