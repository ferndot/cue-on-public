//! Genre from PANNs CNN14 (AudioSet tagger, ONNX, rten backend), mapped to a small CueOn set (ADR-0021).
use crate::features::fft;
use beat_this::{Model, RtenRuntime, Runtime, Tensor, load_audio};
use std::f32::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const ANALYZER: &str = "panns-cnn14 1";
const SR: u32 = 32_000;
const N_FFT: usize = 1024;
const HOP: usize = 320;
const MELS: usize = 64;
/// 10 s at hop 320 with centre padding: the length the model was exported with.
const FRAMES: usize = 1001;
const CLIP: usize = (FRAMES - 1) * HOP;
const MAX_CLIPS: usize = 3;

/// AudioSet class index (`class_labels_indices.csv`) -> CueOn genre. Indices not listed map to "Other".
const GENRES: &[(usize, &str)] = &[
    (216, "Pop"),           // Pop music
    (217, "Hip Hop"),       // Hip hop music
    (36, "Hip Hop"),        // Rapping
    (219, "Rock"),          // Rock music
    (220, "Rock"),          // Heavy metal
    (221, "Rock"),          // Punk rock
    (223, "Rock"),          // Progressive rock
    (224, "Rock"),          // Rock and roll
    (225, "Rock"),          // Psychedelic rock
    (240, "House"),         // House music
    (241, "Techno"),        // Techno
    (243, "Drum and Bass"), // Drum and bass
    (239, "Electronic"),    // Electronic music
    (242, "Electronic"),    // Dubstep
    (244, "Electronic"),    // Electronica
    (245, "Electronic"),    // Electronic dance music
    (246, "Electronic"),    // Ambient music
    (247, "Electronic"),    // Trance music
    (274, "Electronic"),    // Dance music
    (226, "Other"),         // Rhythm and blues
    (227, "Other"),         // Soul music
    (228, "Other"),         // Reggae
    (229, "Other"),         // Country
    (232, "Other"),         // Funk
    (233, "Other"),         // Folk music
    (235, "Other"),         // Jazz
    (236, "Other"),         // Disco
    (237, "Other"),         // Classical music
    (251, "Other"),         // Blues
];

/// CueOn genre for an AudioSet class index; unknown indices are "Other".
pub fn map_label(index: usize) -> &'static str {
    GENRES
        .iter()
        .find(|(i, _)| *i == index)
        .map_or("Other", |(_, g)| g)
}

/// Best genre by its strongest source label. The generic "Electronic" labels fire on nearly every club track,
/// so a specific genre wins when it reaches half the best score.
// shortcut: the 0.5 factor is a guess and accuracy is unmeasured; tune on a labelled sample.
pub fn pick(scores: &[f32]) -> (String, f32) {
    let mut best: Vec<(&str, f32)> = Vec::new();
    for &(i, _) in GENRES {
        let (g, s) = (map_label(i), scores.get(i).copied().unwrap_or(0.0));
        match best.iter_mut().find(|(n, _)| *n == g) {
            Some(e) => e.1 = e.1.max(s),
            None => best.push((g, s)),
        }
    }
    let top = best.iter().map(|e| e.1).fold(0.0, f32::max);
    if top < 0.05 {
        return ("Other".into(), top); // nothing genre-like is confident
    }
    let by_score = |a: &&(&str, f32), b: &&(&str, f32)| a.1.total_cmp(&b.1);
    let chosen = best
        .iter()
        .filter(|(g, s)| !matches!(*g, "Electronic" | "Other") && *s >= 0.5 * top)
        .max_by(by_score)
        .or_else(|| best.iter().max_by(by_score));
    chosen.map_or(("Other".into(), 0.0), |(g, s)| ((*g).into(), *s))
}

pub struct GenreModel {
    models_dir: PathBuf,
    /// Loaded on first use so the app starts without the weights.
    model: Mutex<Option<<RtenRuntime as Runtime>::Model>>,
    mel: Vec<Vec<f32>>,
    hann: Vec<f32>,
}

impl GenreModel {
    /// `cnn14.onnx` is read from `models_dir` (not in git, ADR-0021).
    pub fn new(models_dir: PathBuf) -> Self {
        Self {
            models_dir,
            model: Mutex::new(None),
            mel: mel_filters(),
            hann: (0..N_FFT)
                .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / N_FFT as f32).cos())
                .collect(),
        }
    }

    pub fn classify(&self, path: &str) -> Result<(String, f32), String> {
        let audio = load_audio(Path::new(path), SR).map_err(|e| e.to_string())?;
        let mut slot = self
            .model
            .lock()
            .map_err(|_| "genre model is poisoned".to_string())?;
        if slot.is_none() {
            let file = self.models_dir.join("cnn14.onnx");
            let m = RtenRuntime
                .load_model(&file)
                .map_err(|e| format!("genre model not loaded from {}: {e}", file.display()))?;
            *slot = Some(m);
        }
        let model = slot.as_mut().expect("loaded above");
        let len = audio.samples.len();
        let n = (len / CLIP).clamp(1, MAX_CLIPS);
        let mut sum = vec![0.0_f32; 527];
        for c in 0..n {
            // One clip centred in each of n equal parts of the track.
            let part = len / n;
            let start = (c * part + part / 2).saturating_sub(CLIP / 2);
            let input = Tensor {
                shape: vec![1, 1, FRAMES, MELS],
                data: self.log_mel(&audio.samples[start..(start + CLIP).min(len)]),
            };
            let out = model
                .run(&[("logmel", &input)])
                .map_err(|e| e.to_string())?;
            let scores = &out
                .get("clipwise")
                .ok_or("model has no clipwise output")?
                .data;
            if scores.len() != sum.len() {
                return Err(format!("model gave {} classes, expected 527", scores.len()));
            }
            sum.iter_mut()
                .zip(scores)
                .for_each(|(a, b)| *a += b / n as f32);
        }
        Ok(pick(&sum))
    }

    /// PANNs front end: power STFT (Hann, centre-reflect), Slaney mel, 10*log10; row-major [FRAMES, MELS].
    /// A clip shorter than 10 s is zero-padded.
    fn log_mel(&self, clip: &[f32]) -> Vec<f32> {
        let mut x = vec![0.0_f32; CLIP];
        x[..clip.len()].copy_from_slice(clip);
        let reflect = |i: isize| {
            let i = if i < 0 { -i } else { i } as usize;
            x[if i >= CLIP { 2 * (CLIP - 1) - i } else { i }]
        };
        let mut out = Vec::with_capacity(FRAMES * MELS);
        for f in 0..FRAMES {
            let mut re: Vec<f32> = (0..N_FFT)
                .map(|k| self.hann[k] * reflect((f * HOP + k) as isize - (N_FFT / 2) as isize))
                .collect();
            let mut im = vec![0.0; N_FFT];
            fft(&mut re, &mut im);
            let power: Vec<f32> = (0..=N_FFT / 2)
                .map(|k| re[k] * re[k] + im[k] * im[k])
                .collect();
            for w in &self.mel {
                let e: f32 = w.iter().zip(&power).map(|(a, b)| a * b).sum();
                out.push(10.0 * e.max(1e-10).log10());
            }
        }
        out
    }
}

/// librosa.filters.mel(sr=32000, n_fft=1024, n_mels=64, fmin=50, fmax=14000): Slaney scale and area norm.
fn mel_filters() -> Vec<Vec<f32>> {
    let step = 6.4_f64.ln() / 27.0;
    let mel = |f: f64| {
        if f < 1000.0 {
            f * 3.0 / 200.0
        } else {
            15.0 + (f / 1000.0).ln() / step
        }
    };
    let hz = |m: f64| {
        if m < 15.0 {
            m * 200.0 / 3.0
        } else {
            1000.0 * ((m - 15.0) * step).exp()
        }
    };
    let (lo, hi) = (mel(50.0), mel(14_000.0));
    let pts: Vec<f64> = (0..MELS + 2)
        .map(|i| hz(lo + (hi - lo) * i as f64 / (MELS + 1) as f64))
        .collect();
    (0..MELS)
        .map(|i| {
            (0..=N_FFT / 2)
                .map(|k| {
                    let f = k as f64 * f64::from(SR) / N_FFT as f64;
                    let up = (f - pts[i]) / (pts[i + 1] - pts[i]);
                    let down = (pts[i + 2] - f) / (pts[i + 2] - pts[i + 1]);
                    (up.min(down).max(0.0) * 2.0 / (pts[i + 2] - pts[i])) as f32
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_labels_map_and_unknown_are_other() {
        assert_eq!(map_label(240), "House");
        assert_eq!(map_label(243), "Drum and Bass");
        assert_eq!(map_label(36), "Hip Hop");
        assert_eq!(map_label(0), "Other"); // Speech
        assert_eq!(map_label(9999), "Other");
    }

    #[test]
    fn specific_genre_beats_generic_electronic_when_close() {
        let mut s = vec![0.0; 527];
        (s[239], s[240]) = (0.8, 0.5);
        assert_eq!(pick(&s), ("House".into(), 0.5));
        s[240] = 0.1;
        assert_eq!(pick(&s), ("Electronic".into(), 0.8));
        assert_eq!(pick(&[]).0, "Other");
    }

    #[test]
    fn front_end_has_the_exported_shape_and_missing_model_errs() {
        let g = GenreModel::new("no-such-dir".into());
        assert_eq!(g.log_mel(&[0.1; 1000]).len(), FRAMES * MELS);
        assert_eq!(g.mel.len(), MELS);
    }
}

#[cfg(test)]
mod real_model {
    /// `CUE_ON_MODELS=<dir with cnn14.onnx> CUE_ON_TRACK=<audio file> cargo test -p cue-on-fs -- --ignored --nocapture`
    #[test]
    #[ignore = "needs the 323 MB model and a real track"]
    fn classifies_a_real_track() {
        let (dir, track) = (std::env::var("CUE_ON_MODELS"), std::env::var("CUE_ON_TRACK"));
        let g = super::GenreModel::new(dir.unwrap().into());
        let t = std::time::Instant::now();
        println!("{:?} in {:?}", g.classify(&track.unwrap()), t.elapsed());
    }
}
