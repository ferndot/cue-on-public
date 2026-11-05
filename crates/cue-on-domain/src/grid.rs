//! Beat grid from the vendor's own analysis; units follow ADR-0008 (integer microseconds).

#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    /// Start of the first bar, from the decoded audio start.
    pub first_downbeat_micros: i64,
    pub bpm: f64,
    pub beats_per_bar: u32,
}

impl Grid {
    /// Start of the bar `bars` bars after the first downbeat (negative goes before it).
    pub fn bar_micros(&self, bars: i64) -> i64 {
        self.shift_bars(self.first_downbeat_micros, bars)
    }

    /// `from_micros` moved by `bars` whole bars (negative goes back).
    pub fn shift_bars(&self, from_micros: i64, bars: i64) -> i64 {
        let bar_micros = f64::from(self.beats_per_bar) * 60_000_000.0 / self.bpm;
        from_micros + (bars as f64 * bar_micros).round() as i64
    }
}
