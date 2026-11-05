//! Strategy as the domain sees it: rules over anchors, placed on the bar grid.

#[derive(Debug, Clone, PartialEq)]
pub struct Strategy {
    /// `builtin.*` or `user.*` (ADR-0010).
    pub id: String,
    pub name: String,
    /// Content version, recorded on every event the strategy produces.
    pub version: u32,
    /// In file order; the earlier rule wins a slot.
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub id: String,
    pub anchor: Anchor,
    pub offset_bars: i64,
    pub kind: Kind,
    /// 0..=15 (loops 0..=7); `None` exactly for memory cues (ADR-0010).
    pub slot: Option<u8>,
}

// shortcut: only `first_downbeat` and `track_end` exist; the rest of the ADR-0010 anchor set
// arrives with the analysis port (ADR-0009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    FirstDownbeat,
    TrackEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    HotCue,
    MemoryCue,
    /// A saved loop of this many bars from the anchor; slots 0..=7 (Rekordbox A-H).
    Loop {
        bars: u32,
    },
}

impl Kind {
    /// Hot cues and loops number their slots separately.
    pub fn same_slot_space(self, other: Kind) -> bool {
        matches!(self, Kind::Loop { .. }) == matches!(other, Kind::Loop { .. })
    }
}
