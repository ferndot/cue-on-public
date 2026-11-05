//! Canonical marker model (ADR-0008): integer microseconds, vendor values kept in `raw_native`.

/// The vendor's own value, kept so an unedited marker can be written back unchanged.
#[derive(Debug, Clone, PartialEq)]
pub struct RawNative {
    pub value: String,
    pub unit: String,
    pub sample_rate: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Position {
    pub micros: i64,
    pub raw_native: Option<RawNative>,
}

/// MVP kinds only (ADR-0008); other vendor kinds are not imported yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerKind {
    HotCue,
    MemoryCue,
    Loop,
}

impl MarkerKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HotCue => "HotCue",
            Self::MemoryCue => "MemoryCue",
            Self::Loop => "Loop",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::HotCue, Self::MemoryCue, Self::Loop]
            .into_iter()
            .find(|k| k.as_str() == s)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Marker {
    pub kind: MarkerKind,
    pub start: Position,
    /// Always set for `Loop`.
    pub end: Option<Position>,
    /// 0-based, per-kind slot space.
    pub slot: Option<u8>,
    pub color: Option<(u8, u8, u8)>,
    pub label: String,
    /// Vendor the marker was imported from, e.g. "rekordbox-xml".
    pub vendor: String,
}
