//! Microphone capture at 16 kHz mono (the sound server resamples) and short cue sounds.

use anyhow::{Context, Result, anyhow};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, HostId, StreamConfig};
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

fn host() -> Result<cpal::Host> {
    cpal::host_from_id(HostId::PulseAudio)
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
        let config = StreamConfig {
            channels: 1,
            sample_rate: RATE,
            buffer_size: BufferSize::Fixed(RATE / 50),
        };
        let (buf, lvl) = (samples.clone(), level.clone());
        let stream = device.build_input_stream(
            config,
            move |data: &[f32], _: &_| {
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
    let mut wav =
        hound::WavReader::open(path).with_context(|| format!("opening {}", path.display()))?;
    let spec = wav.spec();
    let raw: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => wav.samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let scale = (1i64 << (spec.bits_per_sample - 1)) as f32;
            wav.samples::<i32>()
                .map(|s| s.map(|s| s as f32 / scale))
                .collect::<Result<_, _>>()?
        }
    };
    if spec.sample_rate != RATE {
        anyhow::bail!(
            "expected a 16 kHz WAV, got {} Hz. Convert it with: ffmpeg -i INPUT -ar 16000 -ac 1 out.wav",
            spec.sample_rate
        );
    }
    let ch = spec.channels.max(1) as usize;
    Ok(raw
        .chunks(ch)
        .map(|f| f.iter().sum::<f32>() / ch as f32)
        .collect())
}
