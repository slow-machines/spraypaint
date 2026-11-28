//! Step 3: `CLICOLOR_FORCE` set, non-empty and not `0` turns colour on at the
//! depth from step 6.

use super::{piped, terminal};
use crate::detect::ColorLevel;

#[test]
fn clicolor_force_turns_colour_on_for_a_pipe() {
    assert_eq!(piped(&[("CLICOLOR_FORCE", "1")]), ColorLevel::Ansi16);
}

#[test]
fn clicolor_force_takes_truecolour_from_colorterm() {
    let vars = [("CLICOLOR_FORCE", "1"), ("COLORTERM", "truecolor")];
    assert_eq!(piped(&vars), ColorLevel::TrueColor);
}

#[test]
fn clicolor_force_takes_256_colours_from_term() {
    let vars = [("CLICOLOR_FORCE", "1"), ("TERM", "xterm-256color")];
    assert_eq!(piped(&vars), ColorLevel::Ansi256);
}

#[test]
fn any_value_but_zero_forces() {
    assert_eq!(piped(&[("CLICOLOR_FORCE", "yes")]), ColorLevel::Ansi16);
    assert_eq!(piped(&[("CLICOLOR_FORCE", "false")]), ColorLevel::Ansi16);
}

#[test]
fn zero_does_not_force() {
    assert_eq!(piped(&[("CLICOLOR_FORCE", "0")]), ColorLevel::Off);
    assert_eq!(terminal(&[("CLICOLOR_FORCE", "0")]), ColorLevel::Ansi16);
}

#[test]
fn empty_is_unset() {
    assert_eq!(piped(&[("CLICOLOR_FORCE", "")]), ColorLevel::Off);
}

#[test]
fn clicolor_force_beats_term_dumb() {
    let vars = [("CLICOLOR_FORCE", "1"), ("TERM", "dumb")];
    assert_eq!(terminal(&vars), ColorLevel::Ansi16);
}

#[test]
fn clicolor_force_beats_clicolor_zero() {
    let vars = [("CLICOLOR_FORCE", "1"), ("CLICOLOR", "0")];
    assert_eq!(terminal(&vars), ColorLevel::Ansi16);
}
