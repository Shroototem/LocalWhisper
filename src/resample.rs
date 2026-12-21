//! Brings a microphone's own sample rate to 16 kHz. Linux has the sound server do this, but Windows
//! hands over recordings only as the device makes them.

use crate::audio::RATE;
use std::f32::consts::PI;

/// How many crossings of zero the filter has on each side of its middle.
const REACH: f32 = 24.0;

pub struct Resampler {
    channels: usize,
    /// One filter for every position a new sample can have between two old ones, one after another.
    filters: Vec<f32>,
    taps: usize,
    /// Every `up` new samples stand for `down` old ones.
    up: usize,
    down: usize,
    position: usize,
    /// What the next filters still need.
    waiting: Vec<f32>,
}

impl Resampler {
    pub fn new(rate: u32, channels: u16) -> Self {
        let (mut a, mut b) = (rate, RATE);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let (up, down) = ((RATE / a) as usize, (rate / a) as usize);
        // A little below half of the lower rate, or what is above it would come back as noise.
        let cutoff = 0.94 * (RATE as f32 / rate as f32).min(1.0);
        let half = (REACH / cutoff).ceil();
        let taps = 2 * half as usize;
        let mut filters = Vec::with_capacity(up * taps);
        for position in 0..up {
            let between = position as f32 / up as f32;
            let filter = (0..taps).map(|tap| {
                let x = tap as f32 - (half - 1.0) - between;
                let wave = match x * cutoff * PI {
                    0.0 => 1.0,
                    x => x.sin() / x,
                };
                let edge = (x / half * PI).clamp(-PI, PI);
                wave * (0.42 + 0.5 * edge.cos() + 0.08 * (2.0 * edge).cos())
            });
            let start = filters.len();
            filters.extend(filter);
            let sum: f32 = filters[start..].iter().sum();
            filters[start..].iter_mut().for_each(|f| *f /= sum);
        }
        Self {
            channels: usize::from(channels.max(1)),
            filters,
            taps,
            up,
            down,
            position: 0,
            // So that the first new sample is the first old one.
            waiting: vec![0.0; half as usize - 1],
        }
    }

    /// `input` has the samples of all channels in turn, as devices give them.
    pub fn push(&mut self, input: &[f32]) -> Vec<f32> {
        let frames = input.chunks_exact(self.channels);
        self.waiting
            .extend(frames.map(|f| f.iter().sum::<f32>() / self.channels as f32));
        let mut out = Vec::with_capacity(self.waiting.len() * self.up / self.down + 1);
        let mut start = self.position / self.up;
        self.position %= self.up;
        while let Some(old) = self.waiting.get(start..start + self.taps) {
            let filter = &self.filters[self.position * self.taps..][..self.taps];
            out.push(old.iter().zip(filter).map(|(a, b)| a * b).sum());
            self.position += self.down;
            start += self.position / self.up;
            self.position %= self.up;
        }
        // It can be past the end, because `down` may be more than all there is.
        let used = start.min(self.waiting.len());
        self.waiting.drain(..used);
        self.position += (start - used) * self.up;
        out
    }
}

#[cfg(test)]
#[test]
fn keeps_speech_and_drops_the_rest() {
    let tone = |hertz: f32, rate: u32, i: usize| {
        (i as f64 * f64::from(hertz) / f64::from(rate) * std::f64::consts::TAU).sin() as f32
    };
    for rate in [8_000, 16_000, 22_050, 44_100, 48_000, 96_000] {
        let convert = |hertz: f32| {
            let both: Vec<f32> = (0..rate as usize / 2)
                .flat_map(|i| [tone(hertz, rate, i) * 1.5, tone(hertz, rate, i) * 0.5])
                .collect();
            let mut resampler = Resampler::new(rate, 2);
            // Pieces of any size, also tiny ones.
            let (first, rest) = both.split_at(20);
            let mut out = resampler.push(&first[..2]);
            out.extend(resampler.push(&first[2..]));
            for piece in rest.chunks(958) {
                out.extend(resampler.push(piece));
            }
            out
        };
        let out = convert(1_000.0);
        assert!(
            (7_900..=8_000).contains(&out.len()),
            "{rate}: {}",
            out.len()
        );
        for (i, sample) in out.iter().enumerate().skip(100) {
            let error = (sample - tone(1_000.0, RATE, i)).abs();
            assert!(error < 0.002, "{rate} Hz, sample {i}: off by {error}");
        }
        if rate > 20_000 {
            let left = convert(10_000.0)
                .into_iter()
                .skip(100)
                .fold(0.0, |a: f32, b| a.max(b.abs()));
            assert!(left < 0.002, "{rate} Hz: {left} of a tone above the limit");
        }
    }
}
