//! Step 1: `NO_COLOR` set and non-empty is Off.

use super::{piped, terminal};
use crate::detect::ColorLevel;

#[test]
fn no_color_is_off_on_a_truecolour_terminal() {
    let vars = [("NO_COLOR", "1"), ("COLORTERM", "truecolor")];
    assert_eq!(terminal(&vars), ColorLevel::Off);
}

#[test]
fn any_non_empty_no_color_value_counts() {
    assert_eq!(terminal(&[("NO_COLOR", "0")]), ColorLevel::Off);
    assert_eq!(terminal(&[("NO_COLOR", "false")]), ColorLevel::Off);
}

#[test]
fn no_color_beats_force_color() {
    let vars = [("NO_COLOR", "1"), ("FORCE_COLOR", "3")];
    assert_eq!(terminal(&vars), ColorLevel::Off);
    assert_eq!(piped(&vars), ColorLevel::Off);
}

#[test]
fn no_color_beats_clicolor_force() {
    let vars = [("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1")];
    assert_eq!(terminal(&vars), ColorLevel::Off);
}

#[test]
fn empty_no_color_is_unset() {
    assert_eq!(terminal(&[("NO_COLOR", "")]), ColorLevel::Ansi16);
}

#[test]
fn empty_no_color_does_not_block_force_color() {
    let vars = [("NO_COLOR", ""), ("FORCE_COLOR", "3")];
    assert_eq!(piped(&vars), ColorLevel::TrueColor);
}
