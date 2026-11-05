//! Use case: apply a strategy to every library track, with dry run and keep-existing.
use crate::EventStore;
use cue_on_domain::library::{Event, Library};
use cue_on_domain::marker::{Marker, MarkerKind, Position};
use cue_on_domain::strategy::evaluate::{Intent, Plan, evaluate, plan};
use cue_on_domain::strategy::model::{Kind, Strategy};
use std::collections::BTreeMap;

/// What a strategy adds to, or keeps on, one track.
#[derive(Debug, PartialEq)]
pub struct TrackApply {
    pub path: String,
    pub title: Option<String>,
    pub plan: Plan,
}

#[derive(Debug, Default, PartialEq)]
pub struct ApplyReport {
    pub tracks: Vec<TrackApply>,
    /// Tracks without a beat grid; the strategy places no cues there.
    pub no_grid: usize,
}

/// Plans the strategy for every track, or only those in `only`; records one `StrategyApplied`
/// per changed track unless `dry_run`.
pub fn apply_strategy(
    store: &mut dyn EventStore,
    strategy: &Strategy,
    dry_run: bool,
    only: Option<&[String]>,
) -> Result<ApplyReport, String> {
    apply_strategy_with_progress(store, strategy, dry_run, only, &mut |_, _, _| {})
}

/// As `apply_strategy`, also calling `on_track(path, index, total)` as each track is planned
/// (index counts from 1).
pub fn apply_strategy_with_progress(
    store: &mut dyn EventStore,
    strategy: &Strategy,
    dry_run: bool,
    only: Option<&[String]>,
    on_track: &mut dyn FnMut(&str, usize, usize),
) -> Result<ApplyReport, String> {
    let events = store.load_all()?;
    let library = Library::from_events(&events);
    let mut versions: BTreeMap<&str, u64> = BTreeMap::new();
    for e in &events {
        *versions.entry(e.stream_id()).or_default() += 1;
    }
    let mut report = ApplyReport::default();
    let mut writes = Vec::new();
    let tracks: Vec<_> = library
        .tracks()
        .filter(|(p, _)| only.is_none_or(|o| o.contains(p)))
        .collect();
    let total = tracks.len();
    for (index, (path, meta)) in tracks.into_iter().enumerate() {
        on_track(path, index + 1, total);
        let Some(grid) = library.grid(path) else {
            report.no_grid += 1;
            continue;
        };
        let duration_micros = i64::try_from(meta.duration_ms)
            .unwrap_or(i64::MAX)
            .saturating_mul(1000);
        let existing = library.markers(path);
        let p = plan(evaluate(strategy, grid, duration_micros), existing);
        if !p.add.is_empty() {
            writes.push((path.clone(), p.add.iter().map(marker).collect::<Vec<_>>()));
        }
        report.tracks.push(TrackApply {
            path: path.clone(),
            title: meta.title.clone(),
            plan: p,
        });
    }
    if !dry_run {
        for (path, markers) in writes {
            let version = versions.get(path.as_str()).copied().unwrap_or(0);
            let e = Event::StrategyApplied {
                path: path.clone(),
                strategy: strategy.id.clone(),
                version: strategy.version,
                markers,
            };
            store.append(&path, version, std::slice::from_ref(&e))?;
        }
    }
    Ok(report)
}

fn marker(i: &Intent) -> Marker {
    Marker {
        kind: match i.kind {
            Kind::HotCue => MarkerKind::HotCue,
            Kind::MemoryCue => MarkerKind::MemoryCue,
            Kind::Loop { .. } => MarkerKind::Loop,
        },
        start: Position {
            micros: i.micros,
            raw_native: None,
        },
        end: i.end_micros.map(|micros| Position {
            micros,
            raw_native: None,
        }),
        slot: i.slot,
        color: None,
        label: String::new(),
        vendor: "cue-on".into(),
    }
}
