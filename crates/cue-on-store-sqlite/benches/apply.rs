//! Applying a built-in strategy to 10,000 analyzed tracks must finish in under 60 s.
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use cue_on_app::{EventStore, apply_strategy};
use cue_on_domain::grid::Grid;
use cue_on_domain::library::{Event, TrackMeta};
use cue_on_store_sqlite::SqliteStore;
use std::path::Path;
use std::time::{Duration, Instant};

const TRACKS: usize = 10_000;
const BUDGET: Duration = Duration::from_secs(60);

fn seed(path: &Path) {
    let mut store = SqliteStore::open(path).unwrap();
    for i in 0..TRACKS {
        let p = format!("track-{i}.mp3");
        let events = [
            Event::TrackDiscovered {
                path: p.clone(),
                meta: TrackMeta {
                    title: Some(format!("Track {i}")),
                    artist: None,
                    duration_ms: 240_000,
                },
            },
            Event::GridImported {
                path: p.clone(),
                grid: Grid {
                    first_downbeat_micros: 100_000,
                    bpm: 120.0 + (i % 40) as f64,
                    beats_per_bar: 4,
                },
            },
        ];
        store.append(&p, 0, &events).unwrap();
    }
}

fn bulk_apply(c: &mut Criterion) {
    let dir = std::env::temp_dir().join("cue-on-bench-apply");
    std::fs::create_dir_all(&dir).unwrap();
    let template = dir.join("template.db");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", template.display()));
    }
    seed(&template);
    let strategy = cue_on_strategy::builtin("phrases-16").unwrap().unwrap();
    let mut group = c.benchmark_group("bulk_apply");
    group.sample_size(10);
    group.bench_function("apply_10k_tracks", |b| {
        b.iter_batched(
            || {
                let copy = dir.join("run.db");
                for ext in ["", "-wal", "-shm"] {
                    let _ = std::fs::remove_file(format!("{}{ext}", copy.display()));
                }
                std::fs::copy(&template, &copy).unwrap();
                SqliteStore::open(&copy).unwrap()
            },
            |mut store| {
                let start = Instant::now();
                apply_strategy(&mut store, &strategy, false, None).unwrap();
                assert!(start.elapsed() < BUDGET, "bulk apply exceeded {BUDGET:?}");
            },
            BatchSize::PerIteration,
        )
    });
    group.finish();
}

criterion_group!(benches, bulk_apply);
criterion_main!(benches);
