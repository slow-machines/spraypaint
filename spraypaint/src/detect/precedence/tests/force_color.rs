//! Step 2: the values of `FORCE_COLOR`.

use super::{piped, terminal};
use crate::detect::ColorLevel;

/// The level `FORCE_COLOR=value` gives a truecolour terminal.
fn forced(value: &str) -> ColorLevel {
    terminal(&[("FORCE_COLOR", value), ("COLORTERM", "truecolor")])
}

#[test]
fn zero_is_off() {
    assert_eq!(forced("0"), ColorLevel::Off);
}

#[test]
fn false_is_off() {
    assert_eq!(forced("false"), ColorLevel::Off);
}

#[test]
fn one_is_ansi16() {
    assert_eq!(forced("1"), ColorLevel::Ansi16);
}

#[test]
fn true_is_ansi16() {
    assert_eq!(forced("true"), ColorLevel::Ansi16);
}

#[test]
fn two_is_ansi256() {
    assert_eq!(forced("2"), ColorLevel::Ansi256);
}

#[test]
fn three_is_truecolor() {
    assert_eq!(piped(&[("FORCE_COLOR", "3")]), ColorLevel::TrueColor);
}

#[test]
fn any_other_value_is_ansi16() {
    for value in ["4", "yes", "always", "TRUE", " 3"] {
        assert_eq!(forced(value), ColorLevel::Ansi16, "FORCE_COLOR={value:?}");
    }
}

#[test]
fn empty_is_unset() {
    assert_eq!(forced(""), ColorLevel::TrueColor);
    assert_eq!(piped(&[("FORCE_COLOR", "")]), ColorLevel::Off);
}
