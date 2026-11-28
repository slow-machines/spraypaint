//! The detection precedence: a pure function of an environment lookup and a
//! terminal flag.
//!
//! The six steps, highest priority first:
//!
//! 1. `NO_COLOR` set and non-empty: Off.
//! 2. `FORCE_COLOR`: `0` or `false` is Off; `1` or `true` is Ansi16; `2` is
//!    Ansi256; `3` is TrueColor; any other non-empty value is Ansi16.
//! 3. `CLICOLOR_FORCE` set, non-empty and not `0`: on, at the depth from
//!    step 6.
//! 4. The stream is not a terminal: Off.
//! 5. `TERM=dumb` or `CLICOLOR=0`: Off.
//! 6. Depth, in [`depth`](super::depth).
//!
//! Empty variables count as unset throughout. The table is part of the
//! semver contract (ADR 0007).

use super::depth::depth;
use super::{ColorLevel, Env};

#[cfg(test)]
mod tests;

/// The colour level for a stream, given how to look up an environment
/// variable and whether the stream is a terminal that shows escapes.
pub(super) fn detect_level(
    lookup: impl Fn(&str) -> Option<String>,
    is_terminal: bool,
) -> ColorLevel {
    let env = |name: &str| lookup(name).filter(|value| !value.is_empty());
    if let Some(level) = forced(&env) {
        return level;
    }
    if !is_terminal || opts_out(&env) {
        return ColorLevel::Off;
    }
    depth(&env)
}

/// Steps 1 to 3: the variables that decide the level whatever the stream is.
/// `None` when no such variable is set.
fn forced(env: Env<'_>) -> Option<ColorLevel> {
    if env("NO_COLOR").is_some() {
        return Some(ColorLevel::Off);
    }
    if let Some(value) = env("FORCE_COLOR") {
        return Some(force_color(&value));
    }
    let clicolor_force = env("CLICOLOR_FORCE").is_some_and(|value| value != "0");
    clicolor_force.then(|| depth(env).max(ColorLevel::Ansi16))
}

/// Step 2: the level a non-empty `FORCE_COLOR` value asks for.
fn force_color(value: &str) -> ColorLevel {
    match value {
        "0" | "false" => ColorLevel::Off,
        "2" => ColorLevel::Ansi256,
        "3" => ColorLevel::TrueColor,
        _ => ColorLevel::Ansi16,
    }
}

/// Step 5: a terminal whose environment says it has no colour.
fn opts_out(env: Env<'_>) -> bool {
    env("TERM").as_deref() == Some("dumb") || env("CLICOLOR").as_deref() == Some("0")
}
