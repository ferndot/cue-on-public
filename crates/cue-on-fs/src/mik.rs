//! Reads key and energy that Mixed In Key wrote into a file's tags (ADR-0023, documented layout only).
use cue_on_app::{FeaturePort, Features};
use lofty::file::TaggedFileExt;
use lofty::tag::{Accessor, ItemKey};
use std::path::Path;

/// Key and energy as MIK wrote them; `None` where the tags hold nothing usable.
#[derive(Debug, Default, PartialEq)]
pub struct MikFacts {
    /// Camelot code such as "8A".
    pub key: Option<String>,
    /// 1-10.
    pub energy: Option<u8>,
}

pub const MIK_ANALYZER: &str = "mik-tags 1";

/// Prefers MIK's key and energy from tags over the wrapped port's estimates (ADR-0023).
pub struct TagFirst<P>(pub P);

impl<P: FeaturePort> FeaturePort for TagFirst<P> {
    fn name(&self) -> &str {
        self.0.name()
    }
    fn genre_name(&self) -> &str {
        self.0.genre_name()
    }
    // shortcut: the wrapped port still decodes the file for key and energy even when tags supply
    // both, upgrade by letting the port skip those parts when tags are complete.
    fn features(&self, path: &str) -> Features {
        let mut f = self.0.features(path);
        if let Ok(m) = read_mik(Path::new(path)) {
            if let Some(key) = m.key {
                f.key = Ok(key);
                f.key_analyzer = Some(MIK_ANALYZER.into());
            }
            if let Some(energy) = m.energy {
                f.energy = Ok(energy);
                f.energy_analyzer = Some(MIK_ANALYZER.into());
            }
        }
        f
    }
}

/// Parses MIK's fields. Key is searched in Initial Key, then comment, then title; energy only in
/// the comment. The exact token layout of MIK's energy text is unverified.
// shortcut: energy is read from "energy N" or "En N" tokens in the comment only, and the exact
// MIK text is not verified; upgrade once real MIK-tagged files are checked.
pub fn facts_from_fields(initial_key: Option<&str>, comment: Option<&str>, title: Option<&str>) -> MikFacts {
    let key = [initial_key, comment, title]
        .into_iter()
        .flatten()
        .find_map(camelot_in);
    let energy = comment.and_then(energy_in);
    MikFacts { key, energy }
}

/// The first token that is a Camelot code (1A to 12B), upper-cased.
fn camelot_in(text: &str) -> Option<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric()).find_map(|t| {
        let up = t.to_ascii_uppercase();
        let (num, letter) = up.split_at(up.len().checked_sub(1)?);
        let n: u8 = num.parse().ok()?;
        (matches!(letter, "A" | "B") && (1..=12).contains(&n)).then_some(up)
    })
}

fn energy_in(text: &str) -> Option<u8> {
    let tokens: Vec<&str> = text.split(|c: char| !c.is_ascii_alphanumeric()).collect();
    tokens.windows(2).find_map(|w| {
        let label = w[0].to_ascii_lowercase();
        if label != "energy" && label != "en" {
            return None;
        }
        w[1].parse::<u8>().ok().filter(|n| (1..=10).contains(n))
    })
}

/// Reads MIK's key and energy from the file's tags.
pub fn read_mik(path: &Path) -> Result<MikFacts, String> {
    let file = lofty::read_from_path(path).map_err(|e| e.to_string())?;
    let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) else {
        return Ok(MikFacts::default());
    };
    let initial = tag.get_string(ItemKey::InitialKey);
    Ok(facts_from_fields(initial, tag.comment().as_deref(), tag.title().as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_from_initial_key_field() {
        let f = facts_from_fields(Some("8A"), None, None);
        assert_eq!(f.key.as_deref(), Some("8A"));
    }

    #[test]
    fn key_falls_back_to_comment_and_title() {
        assert_eq!(facts_from_fields(None, Some("9b - Energy 7"), None).key.as_deref(), Some("9B"));
        assert_eq!(facts_from_fields(None, None, Some("12A Song")).key.as_deref(), Some("12A"));
    }

    #[test]
    fn rejects_out_of_range_keys() {
        assert_eq!(facts_from_fields(Some("13A"), None, None).key, None);
        assert_eq!(facts_from_fields(Some("0B"), None, None).key, None);
        assert_eq!(facts_from_fields(Some("Am"), None, None).key, None);
    }

    struct Dsp;
    impl FeaturePort for Dsp {
        fn name(&self) -> &str {
            "cue-on-dsp 1"
        }
        fn features(&self, _: &str) -> Features {
            Features {
                key: Ok("1A".into()),
                energy: Ok(2),
                key_analyzer: None,
                energy_analyzer: None,
                genre: Err("none".into()),
                waveform: Err("none".into()),
            }
        }
    }

    #[test]
    fn unreadable_tags_keep_the_wrapped_estimates() {
        let f = TagFirst(Dsp).features("no/such/file.mp3");
        assert_eq!(f.key, Ok("1A".into()));
        assert_eq!(f.key_analyzer, None);
        assert_eq!(f.energy, Ok(2));
    }

    #[test]
    fn energy_from_comment_only() {
        assert_eq!(facts_from_fields(None, Some("8A Energy 7"), None).energy, Some(7));
        assert_eq!(facts_from_fields(None, Some("8A En 10"), None).energy, Some(10));
        assert_eq!(facts_from_fields(None, Some("8A Energy 11"), None).energy, None);
        assert_eq!(facts_from_fields(None, None, Some("8A Energy 7")).energy, None);
    }
}
