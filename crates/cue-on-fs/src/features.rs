//! `FeaturePort` adapter: key, energy and waveform from one decode, in pure Rust (ADR-0018).
use crate::genre::{self, GenreModel};
use beat_this::load_audio;
use cue_on_app::{FeaturePort, Features};
use std::f32::consts::PI;
use std::path::{Path, PathBuf};

const SR: u32 = 22_050;
const FRAME: usize = 8192;
const HOP: usize = 16_384;
const BINS: usize = 1200;

/// Key, energy and waveform in pure Rust; genre from the CNN14 model in `models_dir`.
pub struct DspAnalyzer {
    genre: GenreModel,
}

impl DspAnalyzer {
    pub fn new(models_dir: PathBuf) -> Self {
        Self {
            genre: GenreModel::new(models_dir),
        }
    }
}

impl FeaturePort for DspAnalyzer {
    fn name(&self) -> &str {
        "cue-on-dsp 1"
    }

    fn genre_name(&self) -> &str {
        genre::ANALYZER
    }

    fn features(&self, path: &str) -> Features {
        match load_audio(Path::new(path), SR) {
            Ok(a) => Features {
                key: estimate_key(&a.samples, SR),
                energy: energy_score(&a.samples, SR),
                key_analyzer: None,
                energy_analyzer: None,
                genre: self.genre.classify(path),
                waveform: Ok(waveform(&a.samples, BINS)),
            },
            Err(e) => {
                let e = e.to_string();
                Features {
                    key: Err(e.clone()),
                    energy: Err(e.clone()),
                    key_analyzer: None,
                    energy_analyzer: None,
                    genre: self.genre.classify(path),
                    waveform: Err(e),
                }
            }
        }
    }
}

/// In-place radix-2 FFT; `re.len()` must be a power of two.
pub(crate) fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f32;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (ang * k as f32).sin_cos();
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - tr, im[a] - ti);
                (re[a], im[a]) = (re[a] + tr, im[a] + ti);
            }
        }
        len <<= 1;
    }
}

/// Calls `f` with the magnitude spectrum (FRAME/2 bins) of each Hann-windowed frame.
fn spectra(samples: &[f32], mut f: impl FnMut(&[f32])) {
    let hann: Vec<f32> = (0..FRAME)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / FRAME as f32).cos())
        .collect();
    for frame in samples.windows(FRAME).step_by(HOP) {
        let mut re: Vec<f32> = frame.iter().zip(&hann).map(|(s, w)| s * w).collect();
        let mut im = vec![0.0; FRAME];
        fft(&mut re, &mut im);
        let mags: Vec<f32> = (0..FRAME / 2).map(|i| re[i].hypot(im[i])).collect();
        f(&mags);
    }
}

const KS_MAJOR: [f32; 12] = [
    6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88,
];
const KS_MINOR: [f32; 12] = [
    5.38, 2.60, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17,
];

fn correlation(a: &[f32; 12], b: &[f32; 12]) -> f32 {
    let (ma, mb) = (a.iter().sum::<f32>() / 12.0, b.iter().sum::<f32>() / 12.0);
    let (mut num, mut da, mut db) = (0.0, 0.0, 0.0);
    for i in 0..12 {
        let (x, y) = (a[i] - ma, b[i] - mb);
        (num, da, db) = (num + x * y, da + x * x, db + y * y);
    }
    num / (da * db).sqrt()
}

/// Camelot code of the best Krumhansl-Schmuckler match to the 110 Hz-2 kHz chroma histogram.
// shortcut: no tuning correction or harmonic weighting, upgrade if real-track accuracy is poor.
pub fn estimate_key(samples: &[f32], sr: u32) -> Result<String, String> {
    let mut chroma = [0.0_f32; 12];
    let hz = sr as f32 / FRAME as f32;
    spectra(samples, |m| {
        for (i, &v) in m.iter().enumerate().skip((110.0 / hz) as usize) {
            let f = i as f32 * hz;
            if f > 2000.0 {
                break;
            }
            // Pitch class with C = 0: MIDI 69 is A.
            let pc = ((12.0 * (f / 440.0).log2()).round() as i32 + 9).rem_euclid(12);
            chroma[pc as usize] += v;
        }
    });
    if chroma.iter().all(|&c| c <= 0.0) {
        return Err("no tonal content (silent or too short)".into());
    }
    let mut best = (f32::MIN, 0, false);
    for tonic in 0..12 {
        for (minor, profile) in [(false, &KS_MAJOR), (true, &KS_MINOR)] {
            let rotated: [f32; 12] = std::array::from_fn(|i| profile[(i + 12 - tonic) % 12]);
            let r = correlation(&chroma, &rotated);
            if r > best.0 {
                best = (r, tonic, minor);
            }
        }
    }
    let (_, tonic, minor) = best;
    // The relative major's tonic sits on the circle of fifths at C = 8.
    let major_pc = if minor { tonic + 3 } else { tonic };
    Ok(format!(
        "{}{}",
        (major_pc * 7 + 7) % 12 + 1,
        if minor { 'A' } else { 'B' }
    ))
}

/// 1-10: 60% loudness (RMS -30..-6 dBFS) plus 40% brightness (mean spectral centroid 500..4000 Hz), each clamped to 0..1.
pub fn energy_score(samples: &[f32], sr: u32) -> Result<u8, String> {
    if samples.len() < FRAME {
        return Err("too short".into());
    }
    let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
    let loud = ((20.0 * rms.max(1e-9).log10() + 30.0) / 24.0).clamp(0.0, 1.0);
    let hz = sr as f32 / FRAME as f32;
    let (mut sum, mut n) = (0.0, 0);
    spectra(samples, |m| {
        let total: f32 = m.iter().sum();
        if total > 0.0 {
            sum += m
                .iter()
                .enumerate()
                .map(|(i, v)| i as f32 * hz * v)
                .sum::<f32>()
                / total;
            n += 1;
        }
    });
    let bright = if n == 0 {
        0.0
    } else {
        ((sum / n as f32 - 500.0) / 3500.0).clamp(0.0, 1.0)
    };
    Ok((1.0 + 9.0 * (0.6 * loud + 0.4 * bright)).round() as u8)
}

/// `bins` min/max pairs, interleaved, scaled to -127..=127; empty bins (more bins than samples) are 0.
pub fn waveform(samples: &[f32], bins: usize) -> Vec<i8> {
    let q = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8;
    (0..bins)
        .flat_map(|b| {
            let chunk = &samples[b * samples.len() / bins..(b + 1) * samples.len() / bins];
            let min = chunk.iter().copied().fold(f32::MAX, f32::min);
            let max = chunk.iter().copied().fold(f32::MIN, f32::max);
            if chunk.is_empty() {
                [0, 0]
            } else {
                [q(min), q(max)]
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tones(freqs: &[f32], amp: f32, secs: usize) -> Vec<f32> {
        (0..SR as usize * secs)
            .map(|i| {
                freqs
                    .iter()
                    .map(|f| amp * (2.0 * PI * f * i as f32 / SR as f32).sin())
                    .sum::<f32>()
                    / freqs.len() as f32
            })
            .collect()
    }

    #[test]
    fn a_minor_chord_is_8a() {
        let s = tones(&[220.0, 261.63, 329.63], 0.5, 6);
        assert_eq!(estimate_key(&s, SR).unwrap(), "8A");
    }

    #[test]
    fn c_major_chord_is_8b_and_silence_errs() {
        let s = tones(&[261.63, 329.63, 392.0], 0.5, 6);
        assert_eq!(estimate_key(&s, SR).unwrap(), "8B");
        assert!(estimate_key(&vec![0.0; SR as usize * 3], SR).is_err());
    }

    #[test]
    fn louder_and_brighter_score_higher() {
        let score = |f, a| energy_score(&tones(&[f], a, 3), SR).unwrap();
        assert!(score(440.0, 0.8) > score(440.0, 0.1));
        assert!(score(3000.0, 0.3) > score(300.0, 0.3));
        assert!((1..=10).contains(&score(440.0, 0.5)));
    }

    #[test]
    fn waveform_has_fixed_bins_with_true_min_max() {
        let s: Vec<f32> = (0..4000).map(|i| if i == 5 { -1.0 } else { 0.5 }).collect();
        let w = waveform(&s, BINS);
        assert_eq!(w.len(), BINS * 2);
        assert_eq!((w[0], w[1]), (64, 64));
        assert_eq!((w[2], w[3]), (-127, 64)); // sample 5 falls in bin 1
        assert_eq!(waveform(&[], 3), vec![0; 6]);
    }
}
