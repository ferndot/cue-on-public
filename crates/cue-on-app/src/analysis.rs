//! Beat-grid and feature analysis behind `AnalysisPort` and `FeaturePort` (ADR-0009, ADR-0018).
//! Each track is analysed one step at a time; a step is skipped when its result is already stored.
use crate::{EventStore, append_event, load_library};
use cue_on_domain::grid::Grid;
use cue_on_domain::library::{Event, Library};
use std::sync::Mutex;

/// Port: computes a beat grid from a track's audio. Adapters decode and analyze (ADR-0009).
pub trait AnalysisPort {
    /// Recorded with each result, for example "stratum-dsp 1.0.0".
    fn name(&self) -> &str;
    fn analyze(&self, path: &str) -> Result<Grid, String>;
}

#[derive(Debug, Default, PartialEq)]
pub struct AnalyzeReport {
    pub analyzed: usize,
    pub skipped_with_grid: usize,
    /// Track path and the analyzer's error, for each track that failed.
    pub failed: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnalysisState {
    Started,
    Done,
    Failed(String),
}

/// The store lock is held only to read and to append, never while a track is being analysed,
/// so the UI can keep reading the library during a long run.
// shortcut: tracks are analysed one at a time with no cancel, upgrade to rayon and a cancel flag when its acceptance criteria need it.
/// `redo` lists tracks to analyse again even though they already have a grid.
pub fn analyze_tracks(
    store: &Mutex<dyn EventStore>,
    analyzer: &dyn AnalysisPort,
    redo: &[String],
    on_progress: &mut dyn FnMut(&str, AnalysisState),
) -> Result<AnalyzeReport, String> {
    let library = load_library(&*store.lock().map_err(|_| "library store is poisoned".to_string())?)?;
    let paths: Vec<String> = library.tracks().map(|(p, _)| p.clone()).collect();
    let mut report = AnalyzeReport::default();
    for path in paths {
        if !needs_grid(&library, &path, redo) {
            report.skipped_with_grid += 1;
            continue;
        }
        on_progress(&path, AnalysisState::Started);
        match analyze_grid(store, analyzer, &path) {
            Ok(()) => {
                report.analyzed += 1;
                on_progress(&path, AnalysisState::Done);
            }
            Err(e) => {
                on_progress(&path, AnalysisState::Failed(e.clone()));
                report.failed.push((path, e));
            }
        }
    }
    Ok(report)
}

/// Whether `path` lacks a beat grid, or is listed in `redo`.
pub fn needs_grid(library: &Library, path: &str, redo: &[String]) -> bool {
    library.grid(path).is_none() || redo.iter().any(|p| p == path)
}

/// Analyses one track's beat grid and stores it. Callers decide whether the track needs it.
pub fn analyze_grid(
    store: &Mutex<dyn EventStore>,
    analyzer: &dyn AnalysisPort,
    path: &str,
) -> Result<(), String> {
    let grid = analyzer.analyze(path)?;
    let analyzer = analyzer.name().to_string();
    append_event(
        &mut *store.lock().map_err(|_| "library store is poisoned".to_string())?,
        &Event::GridAnalyzed {
            path: path.to_string(),
            grid,
            analyzer,
        },
    )
}


/// What one decode yields; each part succeeds or fails alone.
pub struct Features {
    pub key: Result<String, String>,
    pub energy: Result<u8, String>,
    /// Source of `key` when it is not the port itself (for example vendor tags, ADR-0021).
    pub key_analyzer: Option<String>,
    /// Source of `energy` when it is not the port itself.
    pub energy_analyzer: Option<String>,
    /// Top genre label and its confidence (0..1).
    pub genre: Result<(String, f32), String>,
    /// Interleaved min,max per bin, scaled to -127..=127.
    pub waveform: Result<Vec<i8>, String>,
}

/// Port: key, energy, genre and waveform from a track's audio. Adapters decode once (ADR-0009, ADR-0018).
pub trait FeaturePort {
    fn name(&self) -> &str;
    fn features(&self, path: &str) -> Features;
    /// Name recorded with genre results, which come from a different model than the rest.
    fn genre_name(&self) -> &str {
        self.name()
    }
}

/// Whether any of key, energy, genre or waveform is missing for `path` (or listed in `redo`).
pub fn needs_features(library: &Library, path: &str, redo: &[String]) -> bool {
    let forced = redo.iter().any(|p| p == path);
    forced
        || library.key(path).is_none()
        || library.energy(path).is_none()
        || library.genre(path).is_none()
        || library.waveform(path).is_none()
}

/// Fills in whichever of key, energy, genre and waveform the track lacks (all of them when `redo`
/// lists it). Parts that succeed are stored even when another part fails; a failing part is
/// returned as `Err` and is retried next run.
pub fn analyze_features_one(
    store: &Mutex<dyn EventStore>,
    port: &dyn FeaturePort,
    library: &Library,
    path: &str,
    redo: &[String],
) -> Result<(), String> {
    let forced = redo.iter().any(|p| p == path);
    let have = |present: bool| !forced && present;
    let f = port.features(path);
    let analyzer = port.name().to_string();
    let key_analyzer = f.key_analyzer.unwrap_or_else(|| analyzer.clone());
    let energy_analyzer = f.energy_analyzer.unwrap_or_else(|| analyzer.clone());
    let mut events = Vec::new();
    let mut errors = Vec::new();
    let mut take = |have: bool, r: Result<Event, String>| match (have, r) {
        (false, Ok(e)) => events.push(e),
        (false, Err(e)) => errors.push(e),
        _ => {}
    };
    take(
        have(library.key(path).is_some()),
        f.key.map(|key| Event::KeyAnalyzed {
            path: path.to_string(),
            key,
            analyzer: key_analyzer,
        }),
    );
    take(
        have(library.energy(path).is_some()),
        f.energy.map(|energy| Event::EnergyAnalyzed {
            path: path.to_string(),
            energy,
            analyzer: energy_analyzer,
        }),
    );
    take(
        have(library.genre(path).is_some()),
        f.genre.map(|(genre, confidence)| Event::GenreAnalyzed {
            path: path.to_string(),
            genre,
            confidence,
            analyzer: port.genre_name().to_string(),
        }),
    );
    take(
        have(library.waveform(path).is_some()),
        f.waveform.map(|peaks| Event::WaveformAnalyzed {
            path: path.to_string(),
            peaks,
            analyzer: analyzer.clone(),
        }),
    );
    {
        let mut s = store.lock().map_err(|_| "library store is poisoned".to_string())?;
        for e in &events {
            append_event(&mut *s, e)?;
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

/// Fills in whichever of key, energy, genre and waveform a track lacks, and returns how many tracks were touched.
/// A part that fails is left unstored (so retried next run) and the track is reported `Failed`.
pub fn analyze_features(
    store: &Mutex<dyn EventStore>,
    port: &dyn FeaturePort,
    redo: &[String],
    on_progress: &mut dyn FnMut(&str, AnalysisState),
) -> Result<usize, String> {
    let library = load_library(&*store.lock().map_err(|_| "library store is poisoned".to_string())?)?;
    let paths: Vec<String> = library.tracks().map(|(p, _)| p.clone()).collect();
    let mut touched = 0;
    for path in paths {
        if !needs_features(&library, &path, redo) {
            continue;
        }
        on_progress(&path, AnalysisState::Started);
        touched += 1;
        on_progress(
            &path,
            match analyze_features_one(store, port, &library, &path, redo) {
                Ok(()) => AnalysisState::Done,
                Err(e) => AnalysisState::Failed(e),
            },
        );
    }
    Ok(touched)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::MemStore;
    use cue_on_domain::library::TrackMeta;

    struct Fixed;
    impl AnalysisPort for Fixed {
        fn name(&self) -> &str {
            "fixed 1"
        }
        fn analyze(&self, path: &str) -> Result<Grid, String> {
            if path.contains("bad") {
                return Err("no beats".into());
            }
            Ok(Grid {
                first_downbeat_micros: 500_000,
                bpm: 120.0,
                beats_per_bar: 4,
            })
        }
    }

    fn discovered(path: &str) -> Event {
        Event::TrackDiscovered {
            path: path.into(),
            meta: TrackMeta {
                title: None,
                artist: None,
                duration_ms: 1,
            },
        }
    }

    #[test]
    fn analyses_untouched_tracks_and_skips_vendor_grids() {
        let s = Mutex::new(MemStore(vec![
            discovered("a.wav"),
            discovered("b.wav"),
            discovered("bad.wav"),
            Event::GridImported {
                path: "b.wav".into(),
                grid: Grid {
                    first_downbeat_micros: 0,
                    bpm: 99.0,
                    beats_per_bar: 4,
                },
            },
        ]));
        let mut seen = Vec::new();
        let report =
            analyze_tracks(&s, &Fixed, &[], &mut |p, st| seen.push((p.to_string(), st))).unwrap();
        assert_eq!(report.analyzed, 1);
        assert_eq!(report.skipped_with_grid, 1);
        assert_eq!(
            report.failed,
            [("bad.wav".to_string(), "no beats".to_string())]
        );
        assert_eq!(
            seen,
            [
                ("a.wav".to_string(), AnalysisState::Started),
                ("a.wav".to_string(), AnalysisState::Done),
                ("bad.wav".to_string(), AnalysisState::Started),
                (
                    "bad.wav".to_string(),
                    AnalysisState::Failed("no beats".into())
                ),
            ]
        );
        let library = load_library(&*s.lock().unwrap()).unwrap();
        assert_eq!(library.grid("a.wav").unwrap().bpm, 120.0);
        assert_eq!(library.grid("b.wav").unwrap().bpm, 99.0);
    }

    struct Feat;
    impl FeaturePort for Feat {
        fn name(&self) -> &str {
            "feat 1"
        }
        fn features(&self, _: &str) -> Features {
            Features {
                key: Ok("8A".into()),
                energy: Err("boom".into()),
                key_analyzer: None,
                energy_analyzer: None,
                genre: Ok(("House".into(), 0.4)),
                waveform: Ok(vec![-1, 1]),
            }
        }
    }

    struct TagKey;
    impl FeaturePort for TagKey {
        fn name(&self) -> &str {
            "feat 1"
        }
        fn features(&self, _: &str) -> Features {
            Features {
                key: Ok("9A".into()),
                energy: Ok(4),
                key_analyzer: Some("tags 1".into()),
                energy_analyzer: None,
                genre: Ok(("House".into(), 0.4)),
                waveform: Ok(vec![0, 0]),
            }
        }
    }

    #[test]
    fn a_part_can_name_its_own_analyzer() {
        let s = Mutex::new(MemStore(vec![discovered("a.wav")]));
        analyze_features(&s, &TagKey, &[], &mut |_, _| {}).unwrap();
        let events = &s.lock().unwrap().0;
        assert!(events.iter().any(|e| matches!(e,
            Event::KeyAnalyzed { key, analyzer, .. } if key == "9A" && analyzer == "tags 1")));
        assert!(events.iter().any(|e| matches!(e,
            Event::EnergyAnalyzed { energy: 4, analyzer, .. } if analyzer == "feat 1")));
    }

    #[test]
    fn features_are_independent_and_failed_parts_are_retried() {
        let s = Mutex::new(MemStore(vec![discovered("a.wav")]));
        let mut seen = Vec::new();
        assert_eq!(
            analyze_features(&s, &Feat, &[], &mut |_, st| seen.push(st)).unwrap(),
            1
        );
        assert_eq!(
            seen,
            [AnalysisState::Started, AnalysisState::Failed("boom".into())]
        );
        let library = load_library(&*s.lock().unwrap()).unwrap();
        assert_eq!(library.key("a.wav"), Some("8A"));
        assert_eq!(library.energy("a.wav"), None);
        assert_eq!(library.genre("a.wav"), Some(("House", 0.4)));
        assert_eq!(library.waveform("a.wav"), Some(&[-1, 1][..]));
    }

    struct GenreFails;
    impl FeaturePort for GenreFails {
        fn name(&self) -> &str {
            "feat 1"
        }
        fn features(&self, _: &str) -> Features {
            Features {
                key: Ok("8A".into()),
                energy: Ok(6),
                key_analyzer: None,
                energy_analyzer: None,
                genre: Err("no model".into()),
                waveform: Ok(vec![0, 0]),
            }
        }
    }

    #[test]
    fn failing_genre_does_not_stop_key_and_energy() {
        let s = Mutex::new(MemStore(vec![discovered("a.wav")]));
        let mut seen = Vec::new();
        analyze_features(&s, &GenreFails, &[], &mut |_, st| seen.push(st)).unwrap();
        assert_eq!(seen.last(), Some(&AnalysisState::Failed("no model".into())));
        let library = load_library(&*s.lock().unwrap()).unwrap();
        assert_eq!(library.key("a.wav"), Some("8A"));
        assert_eq!(library.energy("a.wav"), Some(6));
        assert_eq!(library.genre("a.wav"), None);
    }

    #[test]
    fn second_run_skips_tracks_analysed_by_the_first() {
        let s = Mutex::new(MemStore(vec![discovered("a.wav")]));
        analyze_tracks(&s, &Fixed, &[], &mut |_, _| {}).unwrap();
        let mut calls = 0;
        let report = analyze_tracks(&s, &Fixed, &[], &mut |_, _| calls += 1).unwrap();
        assert_eq!(
            (report.analyzed, report.skipped_with_grid, calls),
            (0, 1, 0)
        );
    }
}
