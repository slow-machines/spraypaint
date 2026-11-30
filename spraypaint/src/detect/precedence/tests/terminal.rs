//! Steps 4 and 5: a stream that is not a terminal is Off, and so is a
//! terminal that says it has no colour.

use super::{piped, terminal};
use crate::detect::ColorLevel;

#[test]
fn a_pipe_is_off_with_no_variables() {
    assert_eq!(piped(&[]), ColorLevel::Off);
}

#[test]
fn a_pipe_is_off_however_capable_the_terminal_looks() {
    let vars = [("COLORTERM", "truecolor"), ("TERM", "xterm-256color")];
    assert_eq!(piped(&vars), ColorLevel::Off);
}

#[test]
fn clicolor_one_does_not_colour_a_pipe() {
    assert_eq!(piped(&[("CLICOLOR", "1")]), ColorLevel::Off);
}

#[test]
fn ci_is_not_a_signal() {
    assert_eq!(piped(&[("CI", "true")]), ColorLevel::Off);
    let vars = [("CI", "true"), ("TERM", "xterm-256color")];
    assert_eq!(terminal(&vars), ColorLevel::Ansi256);
}

#[test]
fn term_dumb_is_off() {
    let vars = [("TERM", "dumb"), ("COLORTERM", "truecolor")];
    assert_eq!(terminal(&vars), ColorLevel::Off);
}

#[test]
fn clicolor_zero_is_off() {
    let vars = [("CLICOLOR", "0"), ("COLORTERM", "truecolor")];
    assert_eq!(terminal(&vars), ColorLevel::Off);
}

#[test]
fn clicolor_other_than_zero_changes_nothing() {
    assert_eq!(terminal(&[("CLICOLOR", "1")]), ColorLevel::Ansi16);
}

#[test]
fn empty_clicolor_and_empty_term_are_unset() {
    let vars = [("CLICOLOR", ""), ("TERM", "")];
    assert_eq!(terminal(&vars), ColorLevel::Ansi16);
}

#[test]
fn a_terminal_with_no_variables_is_ansi16() {
    assert_eq!(terminal(&[]), ColorLevel::Ansi16);
}
