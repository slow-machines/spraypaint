//! Step 2: where `FORCE_COLOR` ranks against the later steps.

use super::{piped, terminal};
use crate::detect::ColorLevel;

#[test]
fn force_color_turns_colour_on_for_a_pipe() {
    assert_eq!(piped(&[("FORCE_COLOR", "1")]), ColorLevel::Ansi16);
    assert_eq!(piped(&[("FORCE_COLOR", "2")]), ColorLevel::Ansi256);
}

#[test]
fn force_color_zero_turns_colour_off_on_a_terminal() {
    assert_eq!(terminal(&[("FORCE_COLOR", "0")]), ColorLevel::Off);
}

#[test]
fn force_color_zero_beats_clicolor_force() {
    let vars = [("FORCE_COLOR", "0"), ("CLICOLOR_FORCE", "1")];
    assert_eq!(terminal(&vars), ColorLevel::Off);
}

#[test]
fn force_color_level_beats_the_depth_clicolor_force_would_give() {
    let force = ("FORCE_COLOR", "1");
    let vars = [force, ("CLICOLOR_FORCE", "1"), ("COLORTERM", "truecolor")];
    assert_eq!(terminal(&vars), ColorLevel::Ansi16);
}

#[test]
fn force_color_beats_term_dumb_and_clicolor_zero() {
    let vars = [("FORCE_COLOR", "3"), ("TERM", "dumb"), ("CLICOLOR", "0")];
    assert_eq!(terminal(&vars), ColorLevel::TrueColor);
}

#[test]
fn force_color_sets_the_level_whatever_the_terminal_reports() {
    let vars = [("FORCE_COLOR", "3"), ("TERM", "xterm")];
    assert_eq!(terminal(&vars), ColorLevel::TrueColor);
}
