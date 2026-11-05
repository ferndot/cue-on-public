//! First-run download of the analysis weights (ADR-0022).
//!
//! Each file is fetched over HTTPS into a `.part` file, hashed while it streams, and only renamed
//! into place once its SHA-256 matches the pinned value. A mismatch leaves nothing behind.

use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

/// One weight file CueOn needs before analysis can run.
pub struct Weight {
    pub name: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
}

/// Pinned sources. The beat model comes from the `model-large` release; the mel front end
/// is committed in the beat-this-rs repository.
pub const WEIGHTS: [Weight; 2] = [
    Weight {
        name: "beat_this.onnx",
        url: "https://github.com/danigb/beat-this-rs/releases/download/model-large/beat_this.onnx",
        sha256: "5f810debe53459b559127fb55bbad40035bb47cc567b20e501670f968c770f02",
    },
    Weight {
        name: "mel_spectrogram.onnx",
        url: "https://raw.githubusercontent.com/danigb/beat-this-rs/main/models/mel_spectrogram.onnx",
        sha256: "fdd59e65c515331308e4c8841edf99972deca646bdf6197744c2a5b7755e3de9",
    },
];

/// Names of the weight files not yet present in `models`.
pub fn missing(models: &Path) -> Vec<&'static str> {
    WEIGHTS
        .iter()
        .filter(|w| !models.join(w.name).is_file())
        .map(|w| w.name)
        .collect()
}

/// Downloads `weight` into `models`, calling `on_progress(received, total)` as bytes arrive.
pub fn download(
    models: &Path,
    weight: &Weight,
    on_progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<(), String> {
    fs::create_dir_all(models).map_err(|e| e.to_string())?;
    let dest = models.join(weight.name);
    let part = models.join(format!("{}.part", weight.name));
    let response = ureq::get(weight.url)
        .call()
        .map_err(|e| format!("{}: {e}", weight.name))?;
    let total = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());
    let mut reader = response.into_reader();
    let mut file = File::create(&part).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut received = 0u64;
    let streamed = loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => break Ok(()),
            Ok(n) => n,
            Err(e) => break Err(e.to_string()),
        };
        hasher.update(&buf[..n]);
        if let Err(e) = file.write_all(&buf[..n]) {
            break Err(e.to_string());
        }
        received += n as u64;
        on_progress(received, total);
    };
    drop(file);
    let digest = format!("{:x}", hasher.finalize());
    if let Err(e) = streamed {
        let _ = fs::remove_file(&part);
        return Err(format!("{}: {e}", weight.name));
    }
    if digest != weight.sha256 {
        let _ = fs::remove_file(&part);
        return Err(format!("{}: SHA-256 mismatch, download discarded", weight.name));
    }
    fs::rename(&part, &dest).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_only_absent_files() {
        let dir = std::env::temp_dir().join(format!("cue-on-weights-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("beat_this.onnx"), b"x").unwrap();
        assert_eq!(missing(&dir), vec!["mel_spectrogram.onnx"]);
        fs::remove_dir_all(&dir).unwrap();
    }
}
