//! Golden placements of every built-in on one fixed grid (120 BPM 4/4: a bar is 2 s).
use cue_on_domain::grid::Grid;
use cue_on_domain::strategy::evaluate::evaluate;
use cue_on_strategy::builtin;

const GRID: Grid = Grid {
    first_downbeat_micros: 500_000,
    bpm: 120.0,
    beats_per_bar: 4,
};
const TEN_MINUTES: i64 = 600_000_000;

/// (slot, seconds) pairs the strategy places on `GRID`.
fn placed(name: &str) -> Vec<(u8, f64)> {
    let s = builtin(name).unwrap().unwrap();
    evaluate(&s, &GRID, TEN_MINUTES)
        .iter()
        .filter_map(|i| i.slot.map(|s| (s, i.micros as f64 / 1e6)))
        .collect()
}

#[test]
fn phrases_16() {
    let want = [(0, 0.5), (1, 32.5), (2, 64.5), (3, 96.5)];
    assert_eq!(placed("phrases-16"), want);
}

#[test]
fn intro_drop_outro() {
    let want = [(0, 0.5), (1, 64.5), (2, 192.5)];
    assert_eq!(placed("intro-drop-outro"), want);
}

#[test]
fn mik_style() {
    let want = [
        (0, 0.5),
        (1, 16.5),
        (2, 32.5),
        (3, 64.5),
        (4, 96.5),
        (5, 128.5),
        (6, 192.5),
        (7, 256.5),
    ];
    assert_eq!(placed("mik-style"), want);
}

#[test]
fn grid_8_bar() {
    let want: Vec<(u8, f64)> = (0..8).map(|n| (n, 0.5 + f64::from(n) * 16.0)).collect();
    assert_eq!(placed("grid-8-bar"), want);
}
