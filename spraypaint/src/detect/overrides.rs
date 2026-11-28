//! Overrides: levels a caller sets, which take precedence over detection.
//!
//! There are two. The scoped override belongs to one thread and lasts for
//! one closure; the process-wide override covers every thread until it is
//! cleared. The scoped one wins.

use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};

use super::ColorLevel;

#[cfg(test)]
mod tests;

/// The stored form of "no process-wide override".
const UNSET: u8 = u8::MAX;

/// The process-wide override, as a [`ColorLevel`] discriminant or [`UNSET`].
static PROCESS_WIDE: AtomicU8 = AtomicU8::new(UNSET);

thread_local! {
    /// This thread's scoped override, while a `with_scoped` closure runs.
    static SCOPED: Cell<Option<ColorLevel>> = const { Cell::new(None) };
}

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

/// This thread's scoped override, if a `with_scoped` closure is running.
pub(super) fn scoped() -> Option<ColorLevel> {
    // The thread-local is gone only while the thread is being torn down.
    SCOPED.try_with(Cell::get).ok().flatten()
}

/// Runs `f` with this thread's scoped override set to `level`, then puts
/// back whatever was there before, whether `f` returns or panics.
pub(super) fn with_scoped<R>(level: ColorLevel, f: impl FnOnce() -> R) -> R {
    let _restore = Restore(SCOPED.replace(Some(level)));
    f()
}

/// Puts a previous scoped override back when dropped, so a panic unwinding
/// through `with_scoped` restores it too.
struct Restore(Option<ColorLevel>);

impl Drop for Restore {
    fn drop(&mut self) {
        let _ = SCOPED.try_with(|scoped| scoped.set(self.0));
    }
}
