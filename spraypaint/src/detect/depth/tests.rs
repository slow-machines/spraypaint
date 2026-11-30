//! Step 6: the depth of a terminal that shows colour.

use super::{depth, platform_depth, windows_depth};
use crate::detect::ColorLevel;

/// The depth for an environment of exactly `vars`.
fn depth_of(vars: &[(&str, &str)]) -> ColorLevel {
    depth(&|name| value(vars, name))
}

/// The value of `name` in `vars`.
fn value(vars: &[(&str, &str)], name: &str) -> Option<String> {
    let found = vars.iter().find(|(key, _)| *key == name);
    found.map(|(_, value)| (*value).to_owned())
}

#[test]
fn colorterm_truecolor_or_24bit_is_truecolor() {
    assert_eq!(
        depth_of(&[("COLORTERM", "truecolor")]),
        ColorLevel::TrueColor
    );
    assert_eq!(depth_of(&[("COLORTERM", "24bit")]), ColorLevel::TrueColor);
}

#[test]
fn any_other_colorterm_is_not_a_signal() {
    assert_eq!(depth_of(&[("COLORTERM", "yes")]), ColorLevel::Ansi16);
}

#[test]
fn term_containing_256color_is_ansi256() {
    for term in ["xterm-256color", "screen-256color-bce", "256color"] {
        assert_eq!(depth_of(&[("TERM", term)]), ColorLevel::Ansi256, "{term}");
    }
}

#[test]
fn colorterm_beats_term() {
    let vars = [("TERM", "xterm-256color"), ("COLORTERM", "truecolor")];
    assert_eq!(depth_of(&vars), ColorLevel::TrueColor);
}

#[test]
fn anything_else_is_ansi16() {
    assert_eq!(depth_of(&[]), ColorLevel::Ansi16);
    assert_eq!(depth_of(&[("TERM", "xterm")]), ColorLevel::Ansi16);
}

#[test]
fn windows_terminal_and_vs_code_are_truecolor() {
    let truecolor = Some(ColorLevel::TrueColor);
    let windows_terminal = [("WT_SESSION", "id")];
    let vs_code = [("TERM_PROGRAM", "vscode")];
    assert_eq!(
        windows_depth(&|name| value(&windows_terminal, name)),
        truecolor
    );
    assert_eq!(windows_depth(&|name| value(&vs_code, name)), truecolor);
}

#[test]
fn other_windows_environments_give_no_signal() {
    let other = [("TERM_PROGRAM", "mintty")];
    assert_eq!(windows_depth(&|_| None), None);
    assert_eq!(windows_depth(&|name| value(&other, name)), None);
}

#[test]
fn windows_signals_count_only_on_windows() {
    let vars = [("WT_SESSION", "id"), ("TERM", "xterm")];
    let expected = cfg!(windows).then_some(ColorLevel::TrueColor);
    assert_eq!(platform_depth(&|name| value(&vars, name)), expected);
    assert_eq!(depth_of(&vars), expected.unwrap_or(ColorLevel::Ansi16));
}
