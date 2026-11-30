//! Step 6 of the detection precedence: the depth of a terminal that shows
//! colour.
//!
//! [`portable_depth`] reads the signals every platform gives;
//! [`platform_depth`] adds the ones only one platform gives. The result is
//! the higher of the two, so a new signal can only raise a level.

use super::{ColorLevel, Env};

#[cfg(test)]
mod tests;

/// The colour level of a terminal that shows colour: never Off.
///
/// `env` must already report empty variables as unset.
pub(super) fn depth(env: Env<'_>) -> ColorLevel {
    let platform = platform_depth(env).unwrap_or(ColorLevel::Ansi16);
    portable_depth(env).max(platform)
}

/// `COLORTERM` of `truecolor` or `24bit` is TrueColor; `TERM` containing
/// `256color` is Ansi256; otherwise Ansi16.
fn portable_depth(env: Env<'_>) -> ColorLevel {
    let colorterm = env("COLORTERM");
    if matches!(colorterm.as_deref(), Some("truecolor" | "24bit")) {
        return ColorLevel::TrueColor;
    }
    if env("TERM").is_some_and(|term| term.contains("256color")) {
        return ColorLevel::Ansi256;
    }
    ColorLevel::Ansi16
}

/// Signals that only one platform gives. `None` when there is no signal.
#[cfg(windows)]
fn platform_depth(env: Env<'_>) -> Option<ColorLevel> {
    windows_depth(env)
}

/// Signals that only one platform gives. `None` when there is no signal.
#[cfg(not(windows))]
fn platform_depth(_env: Env<'_>) -> Option<ColorLevel> {
    None
}

/// Windows signals: Windows Terminal (`WT_SESSION`) and the VS Code terminal
/// (`TERM_PROGRAM=vscode`) are TrueColor.
///
/// Compiled for tests on every platform, so the table is checked wherever
/// the suite runs.
#[cfg(any(windows, test))]
fn windows_depth(env: Env<'_>) -> Option<ColorLevel> {
    let vs_code = env("TERM_PROGRAM").as_deref() == Some("vscode");
    let truecolor = env("WT_SESSION").is_some() || vs_code;
    truecolor.then_some(ColorLevel::TrueColor)
}
