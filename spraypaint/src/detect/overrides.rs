//! Overrides: levels a caller sets, which take precedence over detection.

use std::sync::atomic::{AtomicU8, Ordering};

use super::ColorLevel;

/// The stored form of "no process-wide override".
const UNSET: u8 = u8::MAX;

/// The process-wide override, as a [`ColorLevel`] discriminant or [`UNSET`].
static PROCESS_WIDE: AtomicU8 = AtomicU8::new(UNSET);

/// The process-wide override, if one is set.
pub(super) fn process_wide() -> Option<ColorLevel> {
    match PROCESS_WIDE.load(Ordering::Relaxed) {
        0 => Some(ColorLevel::Off),
        1 => Some(ColorLevel::Ansi16),
        2 => Some(ColorLevel::Ansi256),
        3 => Some(ColorLevel::TrueColor),
        _ => None,
    }
}

/// Sets the process-wide override; `None` clears it.
pub(super) fn set_process_wide(level: Option<ColorLevel>) {
    let stored = level.map_or(UNSET, |level| level as u8);
    PROCESS_WIDE.store(stored, Ordering::Relaxed);
}
