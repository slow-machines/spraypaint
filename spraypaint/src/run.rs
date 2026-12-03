//! Runs: stretches of output that carry one merged style.
//!
//! `paint!` and `styled!` flatten nested spans into sibling runs at compile
//! time (ADR 0006). A run is written as an [`Open`], its text and values,
//! and a [`Close`], each straight to the destination: nothing is collected
//! into a `String` first. After a value the macros write the run's [`Open`]
//! again, so a value that ended with a reset does not end the run's style.
//!
//! Plumbing for the macros: not part of the public API.

use std::fmt;

use crate::ansi;
use crate::style::Style;

#[cfg(test)]
mod tests;

/// The opening sequence of a run in this style, at the colour level of the
/// stream being rendered for. Nothing when that level is off or the style is
/// empty.
#[derive(Debug, Clone, Copy)]
pub struct Open(pub Style);

impl fmt::Display for Open {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ansi::write_open(f, &self.0)
    }
}

/// The closing sequence of a run in this style: a full reset. Nothing when
/// the colour level is off or the style is empty.
#[derive(Debug, Clone, Copy)]
pub struct Close(pub Style);

impl fmt::Display for Close {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ansi::write_close(f, &self.0)
    }
}
