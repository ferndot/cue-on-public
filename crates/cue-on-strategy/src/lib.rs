//! Strategy files (ADR-0010): TOML parsed and validated into the domain model. Built-ins go
//! through the same parser as user files, so no code path is built-in only (ADR-0004).
use cue_on_domain::strategy::model::{Anchor, Kind, Rule, Strategy};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    schema_version: u32,
    id: String,
    version: u32,
    name: String,
    #[serde(rename = "rule")]
    rules: Vec<RuleFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleFile {
    id: String,
    anchor: AnchorFile,
    offset_bars: i64,
    kind: KindFile,
    slot: Option<u8>,
    length_bars: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum AnchorFile {
    FirstDownbeat,
    TrackEnd,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum KindFile {
    HotCue,
    MemoryCue,
    Loop,
}

/// Parses and validates one strategy file. Errors name the field or the TOML line.
pub fn parse(text: &str) -> Result<Strategy, String> {
    let f: File = toml::from_str(text).map_err(|e| e.to_string())?;
    if f.schema_version != 1 {
        return Err(format!("unsupported schema_version {}", f.schema_version));
    }
    if f.rules.is_empty() {
        return Err(format!("strategy {} has no rules", f.id));
    }
    let rules = f
        .rules
        .into_iter()
        .map(|r| {
            match (&r.kind, r.slot) {
                (KindFile::HotCue, None) => {
                    return Err(format!("rule {}: a hot cue needs a slot", r.id));
                }
                (KindFile::MemoryCue, Some(_)) => {
                    return Err(format!("rule {}: a memory cue has no slot", r.id));
                }
                (KindFile::Loop, None) => {
                    return Err(format!("rule {}: a loop needs a slot", r.id));
                }
                (KindFile::Loop, Some(s)) if s > 7 => {
                    return Err(format!("rule {}: loop slot {s} is above 7", r.id));
                }
                (_, Some(s)) if s > 15 => {
                    return Err(format!("rule {}: slot {s} is above 15", r.id));
                }
                _ => {}
            }
            let loop_bars = match (&r.kind, r.length_bars) {
                (KindFile::Loop, Some(b)) if b > 0 => Some(b),
                (KindFile::Loop, _) => {
                    return Err(format!("rule {}: a loop needs length_bars above 0", r.id));
                }
                (_, Some(_)) => {
                    return Err(format!("rule {}: only a loop has length_bars", r.id));
                }
                _ => None,
            };
            Ok(Rule {
                id: r.id,
                anchor: match r.anchor {
                    AnchorFile::FirstDownbeat => Anchor::FirstDownbeat,
                    AnchorFile::TrackEnd => Anchor::TrackEnd,
                },
                offset_bars: r.offset_bars,
                kind: match r.kind {
                    KindFile::HotCue => Kind::HotCue,
                    KindFile::MemoryCue => Kind::MemoryCue,
                    KindFile::Loop => Kind::Loop {
                        bars: loop_bars.unwrap_or_default(),
                    },
                },
                slot: r.slot,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(Strategy {
        id: f.id,
        name: f.name,
        version: f.version,
        rules,
    })
}

/// Sorted by name.
const BUILTINS: &[(&str, &str)] = &[
    ("grid-8-bar", include_str!("../builtin/grid-8-bar.toml")),
    (
        "intro-drop-outro",
        include_str!("../builtin/intro-drop-outro.toml"),
    ),
    ("intro-loop", include_str!("../builtin/intro-loop.toml")),
    ("mik-style", include_str!("../builtin/mik-style.toml")),
    ("mix-points", include_str!("../builtin/mix-points.toml")),
    ("phrases-16", include_str!("../builtin/phrases-16.toml")),
];

/// Looks up a built-in by its short name, e.g. `phrases-16`.
pub fn builtin(name: &str) -> Option<Result<Strategy, String>> {
    BUILTINS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, text)| parse(text))
}

pub fn builtin_names() -> impl Iterator<Item = &'static str> {
    BUILTINS.iter().map(|(n, _)| *n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_parses_and_is_named_after_its_file() {
        for name in builtin_names() {
            let s = builtin(name).unwrap().unwrap();
            assert_eq!(s.id, format!("builtin.{name}"));
        }
    }

    const BASE: &str = "schema_version = 1\nid = \"user.x\"\nversion = 1\nname = \"x\"\n";

    fn one_rule(anchor: &str, kind: &str, slot: &str) -> String {
        format!(
            "{BASE}[[rule]]\nid = \"r\"\nanchor = \"{anchor}\"\noffset_bars = -32\nkind = \"{kind}\"\n{slot}"
        )
    }

    #[test]
    fn memory_cue_rule_parses_without_a_slot() {
        let s = parse(&one_rule("track_end", "memory_cue", "")).unwrap();
        assert_eq!(s.rules[0].kind, Kind::MemoryCue);
        assert_eq!(s.rules[0].anchor, Anchor::TrackEnd);
        assert_eq!(s.rules[0].slot, None);
    }

    #[test]
    fn rejects_memory_cue_with_slot_and_hot_cue_without() {
        let with_slot = parse(&one_rule("track_end", "memory_cue", "slot = 1\n")).unwrap_err();
        assert!(with_slot.contains("memory cue"), "{with_slot}");
        let without = parse(&one_rule("first_downbeat", "hot_cue", "")).unwrap_err();
        assert!(without.contains("needs a slot"), "{without}");
    }

    #[test]
    fn loop_rule_needs_length_and_a_slot_up_to_7() {
        let ok = parse(&one_rule(
            "first_downbeat",
            "loop",
            "slot = 7
length_bars = 8
",
        ))
        .unwrap();
        assert_eq!(ok.rules[0].kind, Kind::Loop { bars: 8 });
        for (extra, msg) in [
            (
                "slot = 8
length_bars = 8
",
                "above 7",
            ),
            (
                "slot = 0
",
                "length_bars",
            ),
            (
                "length_bars = 8
",
                "needs a slot",
            ),
        ] {
            let e = parse(&one_rule("first_downbeat", "loop", extra)).unwrap_err();
            assert!(e.contains(msg), "{e}");
        }
    }

    #[test]
    fn rejects_unknown_fields_and_bad_slots() {
        let base = "schema_version = 1\nid = \"user.x\"\nversion = 1\nname = \"x\"\n";
        let rule = "[[rule]]\nid = \"r\"\nanchor = \"first_downbeat\"\noffset_bars = 0\nkind = \"hot_cue\"\nslot = 16\n";
        assert!(
            parse(&format!("{base}{rule}"))
                .unwrap_err()
                .contains("above 15")
        );
        let typo = format!("{base}{rule}").replace("slot = 16", "slot = 1\nsurprise = 2");
        assert!(parse(&typo).unwrap_err().contains("surprise"));
    }
}
