//! `AnalysisPort` adapter: beat-this (rten backend) decodes with symphonia and finds beats (ADR-0018).
use beat_this::{BeatThis, RtenRuntime, Runtime};
use cue_on_app::AnalysisPort;
use cue_on_domain::grid::Grid;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

type Engine = BeatThis<<RtenRuntime as Runtime>::Model>;

/// Weights are not in git or in the crate: `beat_this.onnx` and `mel_spectrogram.onnx` live in `models_dir`.
pub struct BeatThisAnalyzer {
    models_dir: PathBuf,
    /// Loaded on first use so the app starts without the weights.
    engine: Mutex<Option<Engine>>,
}

impl BeatThisAnalyzer {
    pub fn new(models_dir: PathBuf) -> Self {
        Self {
            models_dir,
            engine: Mutex::new(None),
        }
    }
}

impl AnalysisPort for BeatThisAnalyzer {
    fn name(&self) -> &str {
        concat!("beat-this ", "1.1.0")
    }

    fn analyze(&self, path: &str) -> Result<Grid, String> {
        let mut slot = self
            .engine
            .lock()
            .map_err(|_| "analyzer is poisoned".to_string())?;
        if slot.is_none() {
            let (mel, beat) = (
                self.models_dir.join("mel_spectrogram.onnx"),
                self.models_dir.join("beat_this.onnx"),
            );
            let engine = BeatThis::new(&RtenRuntime, &mel, &beat).map_err(|e| {
                format!(
                    "beat-this weights not loaded from {}: {e}",
                    self.models_dir.display()
                )
            })?;
            *slot = Some(engine);
        }
        let a = slot
            .as_mut()
            .expect("loaded above")
            .analyze_file(Path::new(path))
            .map_err(|e| e.to_string())?;
        grid_from(&a.beats, &a.downbeats)
    }
}

/// BPM is the least-squares slope of beat time against beat index; the median interval is quantised by the 20 ms frame.
fn grid_from(beats: &[f32], downbeats: &[f32]) -> Result<Grid, String> {
    if beats.len() < 3 {
        return Err("too few beats".into());
    }
    let n = beats.len() as f64;
    let (mi, mt) = (
        (n - 1.0) / 2.0,
        beats.iter().map(|&t| f64::from(t)).sum::<f64>() / n,
    );
    let (num, den) = beats
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(a, b), (i, &t)| {
            let d = i as f64 - mi;
            (a + d * (f64::from(t) - mt), b + d * d)
        });
    let first = f64::from(*downbeats.first().unwrap_or(&beats[0]));
    Ok(Grid {
        first_downbeat_micros: (first * 1e6).round() as i64,
        bpm: 60.0 * den / num,
        beats_per_bar: 4,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_from_even_beats() {
        let beats: Vec<f32> = (0..8).map(|i| 0.5 + i as f32 * 0.5).collect();
        let g = grid_from(&beats, &[0.5]).unwrap();
        assert!((g.bpm - 120.0).abs() < 0.01);
        assert_eq!(g.first_downbeat_micros, 500_000);
        assert!(grid_from(&beats[..2], &[]).is_err());
    }
}
