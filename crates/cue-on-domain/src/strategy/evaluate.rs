//! Turns a grid into cue intents. Deterministic and pure (ADR-0004: no code path that
//! user strategies lack).
use super::model::{Anchor, Kind, Strategy};
use crate::grid::Grid;
use crate::marker::{Marker, MarkerKind};

#[derive(Debug, Clone, PartialEq)]
pub struct Intent {
    pub rule: String,
    pub kind: Kind,
    /// `None` for memory cues.
    pub slot: Option<u8>,
    pub micros: i64,
    /// Set exactly for loops.
    pub end_micros: Option<i64>,
}

/// Intents inside `0..duration_micros`, in rule order. When two rules name one hot-cue slot,
/// the earlier rule wins (ADR-0010). A loop running past the track end is skipped, not clipped.
pub fn evaluate(strategy: &Strategy, grid: &Grid, duration_micros: i64) -> Vec<Intent> {
    let mut out: Vec<Intent> = Vec::new();
    for rule in &strategy.rules {
        let micros = match rule.anchor {
            Anchor::FirstDownbeat => grid.bar_micros(rule.offset_bars),
            Anchor::TrackEnd => grid.shift_bars(duration_micros, rule.offset_bars),
        };
        let end_micros = match rule.kind {
            Kind::Loop { bars } => Some(grid.shift_bars(micros, i64::from(bars))),
            _ => None,
        };
        let inside = (0..duration_micros).contains(&micros)
            && end_micros.is_none_or(|e| e > micros && e <= duration_micros);
        let slot_taken = rule.slot.is_some()
            && out
                .iter()
                .any(|i| i.slot == rule.slot && i.kind.same_slot_space(rule.kind));
        if inside && !slot_taken {
            out.push(Intent {
                rule: rule.id.clone(),
                kind: rule.kind,
                slot: rule.slot,
                micros,
                end_micros,
            });
        }
    }
    out
}

#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    pub add: Vec<Intent>,
    /// Intents already present on the track; kept unchanged (keep-existing policy).
    pub kept: Vec<Intent>,
}

/// Keep-existing policy: a hot cue whose slot is occupied, or a memory cue at an occupied
/// position, is kept and never overwritten or duplicated.
pub fn plan(intents: Vec<Intent>, existing: &[Marker]) -> Plan {
    let present = |i: &Intent| {
        existing.iter().any(|m| match i.kind {
            Kind::HotCue => m.kind == MarkerKind::HotCue && m.slot == i.slot,
            Kind::MemoryCue => m.kind == MarkerKind::MemoryCue && m.start.micros == i.micros,
            Kind::Loop { .. } => m.kind == MarkerKind::Loop && m.slot == i.slot,
        })
    };
    let mut p = Plan::default();
    for i in intents {
        if present(&i) {
            p.kept.push(i);
        } else {
            p.add.push(i);
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marker::{Marker, MarkerKind, Position};
    use crate::strategy::model::{Kind, Rule, Strategy};
    use proptest::prelude::*;

    fn phrases() -> Strategy {
        let rule = |id: &str, offset_bars, slot| Rule {
            id: id.into(),
            anchor: Anchor::FirstDownbeat,
            offset_bars,
            kind: Kind::HotCue,
            slot: Some(slot),
        };
        Strategy {
            id: "test.phrases-16".into(),
            name: "Phrases 16".into(),
            version: 1,
            rules: vec![
                rule("bar-1", 0, 0),
                rule("bar-17", 16, 1),
                rule("bar-33", 32, 2),
                rule("bar-49", 48, 3),
            ],
        }
    }

    fn mix_points() -> Strategy {
        let rule = |id: &str, anchor, offset_bars, kind, slot| Rule {
            id: id.into(),
            anchor,
            offset_bars,
            kind,
            slot,
        };
        Strategy {
            id: "test.mix-points".into(),
            name: "Mix points".into(),
            version: 1,
            rules: vec![
                rule("start", Anchor::FirstDownbeat, 0, Kind::HotCue, Some(0)),
                rule("outro", Anchor::TrackEnd, -32, Kind::MemoryCue, None),
            ],
        }
    }

    fn existing(kind: MarkerKind, micros: i64, slot: Option<u8>) -> Marker {
        Marker {
            kind,
            start: Position {
                micros,
                raw_native: None,
            },
            end: None,
            slot,
            color: None,
            label: String::new(),
            vendor: "rekordbox-xml".into(),
        }
    }

    #[test]
    fn memory_cue_sits_32_bars_before_the_end_without_a_slot() {
        // 120 BPM, 4/4: 32 bars are 64 s; the track is 300 s.
        let got = evaluate(&mix_points(), &grid(1_000_000, 120.0), 300_000_000);
        let want = [
            ("start", Kind::HotCue, Some(0), 1_000_000),
            ("outro", Kind::MemoryCue, None, 236_000_000),
        ];
        let got: Vec<_> = got
            .iter()
            .map(|i| (i.rule.as_str(), i.kind, i.slot, i.micros))
            .collect();
        assert_eq!(got, want);
    }

    #[test]
    fn memory_cues_do_not_compete_for_slots() {
        let mut s = mix_points();
        s.rules.push(s.rules[1].clone());
        let got = evaluate(&s, &grid(0, 120.0), 300_000_000);
        assert_eq!(got.iter().filter(|i| i.kind == Kind::MemoryCue).count(), 2);
    }

    #[test]
    fn existing_memory_cue_at_the_same_position_is_kept() {
        let intents = evaluate(&mix_points(), &grid(1_000_000, 120.0), 300_000_000);
        let have = existing(MarkerKind::MemoryCue, 236_000_000, None);
        let p = plan(intents, &[have]);
        assert_eq!(p.kept.len(), 1);
        assert_eq!(p.kept[0].kind, Kind::MemoryCue);
        assert_eq!(p.add.len(), 1);
    }

    fn grid(first: i64, bpm: f64) -> Grid {
        Grid {
            first_downbeat_micros: first,
            bpm,
            beats_per_bar: 4,
        }
    }

    #[test]
    fn phrases_16_places_bars_1_17_33_49() {
        // 120 BPM, 4/4: one bar is 2 s.
        let got = evaluate(&phrases(), &grid(1_000_000, 120.0), 300_000_000);
        let at: Vec<i64> = got.iter().map(|i| i.micros).collect();
        assert_eq!(at, vec![1_000_000, 33_000_000, 65_000_000, 97_000_000]);
        assert_eq!(
            got.iter().map(|i| i.slot).collect::<Vec<_>>(),
            vec![Some(0), Some(1), Some(2), Some(3)]
        );
    }

    #[test]
    fn cues_past_the_end_are_dropped() {
        let got = evaluate(&phrases(), &grid(0, 120.0), 40_000_000);
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn keep_existing_splits_by_slot() {
        let occupied = existing(MarkerKind::HotCue, 9, Some(0));
        let p = plan(
            evaluate(&phrases(), &grid(0, 120.0), 300_000_000),
            &[occupied],
        );
        assert_eq!(p.kept.len(), 1);
        assert_eq!(p.kept[0].slot, Some(0));
        assert_eq!(p.add.len(), 3);
    }

    fn loop_rule(bars: u32, slot: u8) -> Strategy {
        Strategy {
            id: "test.loop".into(),
            name: "Loop".into(),
            version: 1,
            rules: vec![Rule {
                id: "intro".into(),
                anchor: Anchor::FirstDownbeat,
                offset_bars: 0,
                kind: Kind::Loop { bars },
                slot: Some(slot),
            }],
        }
    }

    #[test]
    fn eight_bar_loop_on_120_bpm_runs_from_0_5_to_16_5_seconds() {
        let got = evaluate(&loop_rule(8, 0), &grid(500_000, 120.0), 300_000_000);
        assert_eq!(
            (got[0].micros, got[0].end_micros),
            (500_000, Some(16_500_000))
        );
    }

    #[test]
    fn loop_past_the_track_end_is_skipped() {
        assert!(evaluate(&loop_rule(8, 0), &grid(500_000, 120.0), 16_000_000).is_empty());
    }

    #[test]
    fn loop_and_hot_cue_slots_are_separate() {
        let mut s = loop_rule(8, 0);
        s.rules.push(phrases().rules[0].clone());
        assert_eq!(evaluate(&s, &grid(0, 120.0), 300_000_000).len(), 2);
    }

    proptest! {
        #[test]
        fn loop_ends_after_its_start_and_inside_the_track(
            first in -5_000_000i64..5_000_000,
            bpm in 40.0f64..220.0,
            beats in 1u32..12,
            bars in 1u32..64,
            duration in 0i64..900_000_000,
        ) {
            let g = Grid { first_downbeat_micros: first, bpm, beats_per_bar: beats };
            for i in evaluate(&loop_rule(bars, 0), &g, duration) {
                let end = i.end_micros.unwrap();
                prop_assert!(end > i.micros && end <= duration, "{i:?} in {duration}");
            }
        }

        #[test]
        fn deterministic_and_inside_the_track(
            first in -5_000_000i64..5_000_000,
            bpm in 40.0f64..220.0,
            beats in 1u32..12,
            duration in 0i64..900_000_000,
        ) {
            let g = Grid { first_downbeat_micros: first, bpm, beats_per_bar: beats };
            let s = phrases();
            let a = evaluate(&s, &g, duration);
            prop_assert_eq!(&a, &evaluate(&s, &g, duration));
            for i in &a {
                prop_assert!(i.micros >= 0 && i.micros < duration, "{i:?} outside 0..{duration}");
            }
        }
    }
}
