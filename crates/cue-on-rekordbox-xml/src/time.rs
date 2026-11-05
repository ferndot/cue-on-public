//! Exact decimal-seconds to integer microseconds.

/// Parses "12.386592" / "-0.5" / "7" to microseconds, rounding half away from zero beyond
/// 6 decimals. Exponent forms fall back to f64 (saturating on overflow). Never panics.
pub fn parse_secs(s: &str) -> Option<i64> {
    let t = s.trim();
    let (neg, body) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
    let digits = |x: &str| x.bytes().all(|b| b.is_ascii_digit());
    if (whole.is_empty() && frac.is_empty()) || !digits(whole) || !digits(frac) {
        let f: f64 = t.parse().ok()?;
        return f.is_finite().then(|| (f * 1e6).round() as i64);
    }
    let w: i64 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    let mut f6: i64 = 0;
    let mut round_up = 0;
    for (i, c) in frac.bytes().enumerate() {
        let d = i64::from(c - b'0');
        match i {
            0..=5 => f6 += d * 10i64.pow(5 - i as u32),
            6 => round_up = i64::from(d >= 5),
            _ => break,
        }
    }
    let us = w.checked_mul(1_000_000)?.checked_add(f6 + round_up)?;
    Some(if neg { -us } else { us })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_forms() {
        assert_eq!(parse_secs("12.386592"), Some(12_386_592));
        assert_eq!(parse_secs("-0.5"), Some(-500_000));
        assert_eq!(parse_secs("7"), Some(7_000_000));
        assert_eq!(parse_secs("0.0000005"), Some(1));
        assert_eq!(parse_secs("1e1"), Some(10_000_000));
        assert_eq!(parse_secs("abc"), None);
    }
}
