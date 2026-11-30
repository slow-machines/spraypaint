//! Escape processing on Windows (ADR 0009).
//!
//! A classic Windows console shows escape sequences as text until
//! virtual-terminal processing is switched on. [`shows_escapes`] switches it
//! on and reports whether the terminal will now interpret escapes.

use super::Env;

#[cfg(test)]
mod tests;

/// Whether the terminal this process runs in will interpret escapes,
/// switching escape processing on if it has to be.
///
/// The mode belongs to the console, not to stdout or stderr, so one stream
/// being redirected does not stop the other from getting colour. It is left
/// on when the process exits.
#[cfg(windows)]
pub(super) fn shows_escapes(env: Env<'_>) -> bool {
    interprets_escapes_itself(env) || enable_ansi_support::enable_ansi_support().is_ok()
}

/// Every terminal off Windows interprets escapes without being asked.
#[cfg(not(windows))]
pub(super) fn shows_escapes(_env: Env<'_>) -> bool {
    true
}

/// Whether a Windows terminal interprets escapes without a console mode.
///
/// mintty, Git Bash and other emulators set `TERM` and have no console to
/// switch on; the classic console and Windows Terminal leave `TERM` unset.
#[cfg(any(windows, test))]
fn interprets_escapes_itself(env: Env<'_>) -> bool {
    env("TERM").is_some_and(|term| !term.is_empty())
}
