//! The detection precedence as a table: one test per row and per edge case
//! of the [colour detection model](https://github.com/slow-machines/spraypaint/issues/9).

use super::detect_level;
use crate::detect::ColorLevel;

mod clicolor_force;
mod force_color;
mod force_color_rank;
mod no_color;
mod terminal;

/// The level detected for a stream whose environment is exactly `vars`.
fn level(vars: &[(&str, &str)], is_terminal: bool) -> ColorLevel {
    let lookup = |name: &str| {
        let found = vars.iter().find(|(key, _)| *key == name);
        found.map(|(_, value)| (*value).to_owned())
    };
    detect_level(lookup, is_terminal)
}

/// The level detected for a terminal.
fn terminal(vars: &[(&str, &str)]) -> ColorLevel {
    level(vars, true)
}

/// The level detected for a pipe or a file.
fn piped(vars: &[(&str, &str)]) -> ColorLevel {
    level(vars, false)
}
