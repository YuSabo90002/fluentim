//! Value checks shared by the tacitype CLI and configuration and the sekkai config.txt
//! (sekkai M005 E2, E6), so that both accept the same ranges.

use std::num::NonZeroU32;

/// Largest `hold` accepted (sekkai M005 E5 (3) measures hold 4; the default stays 3).
pub const HOLD_MAX: usize = 4;

/// `Ok(hold)` when `hold` is in `1..=HOLD_MAX`.
pub fn check_hold(hold: usize) -> Result<usize, String> {
    if (1..=HOLD_MAX).contains(&hold) {
        Ok(hold)
    } else {
        Err(format!("hold は 1 以上 {HOLD_MAX} 以下でなければなりません（{hold}）"))
    }
}

/// The K of `stable:K`: an unsigned decimal integer of at least 1 (sekkai M005 E2).
/// `"0"`, `"-1"`, `"+3"`, `"1.5"`, `""` and `"x"` are errors. The caller trims
/// surrounding whitespace.
pub fn parse_stable_k(s: &str) -> Result<NonZeroU32, String> {
    let err = || format!("1 以上の整数でなければなりません（{s:?}）");
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(err());
    }
    s.parse::<u32>().ok().and_then(NonZeroU32::new).ok_or_else(err)
}

/// `Ok(v)` when `v` is finite and at least 0 (the threshold and strong nats, as in
/// tacitype `SimConfig::validate`).
pub fn check_nats(v: f64) -> Result<f64, String> {
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(format!("有限で 0 以上の値でなければなりません（{v}）"))
    }
}
