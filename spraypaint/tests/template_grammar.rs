//! The template grammar as a caller meets it: brace escapes and the rule
//! that tells a span from an interpolation.

#![cfg(feature = "macros")]

use spraypaint::{ColorLevel, styled, with_color_level};

/// Runs `render` with colour on, so spans show up as escape sequences.
fn colored(render: impl FnOnce() -> String) -> String {
    with_color_level(ColorLevel::TrueColor, render)
}

#[test]
fn doubled_braces_are_literal_braces() {
    assert_eq!(styled!("{{}}"), "{}");
    assert_eq!(styled!("fn main() {{ }}"), "fn main() { }");
}

#[test]
fn an_interpolation_can_sit_between_literal_braces() {
    let name = "ferris";
    assert_eq!(styled!("{{{name}}}"), "{ferris}");
}

#[test]
fn a_literal_opening_brace_can_be_styled() {
    assert_eq!(colored(|| styled!("{red {{x}")), "\x1b[31m{x\x1b[0m");
}

#[test]
fn a_style_token_name_alone_interpolates_the_variable() {
    let (red, bold) = (7, "strong");
    assert_eq!(colored(|| styled!("{red} {bold}")), "7 strong");
}

#[test]
fn parentheses_force_an_interpolation() {
    let red = 1;
    assert_eq!(colored(|| styled!("{(red + 1)}")), "2");
}

#[test]
fn a_style_spec_then_content_is_a_span() {
    let red = "a value";
    assert_eq!(colored(|| styled!("{red text}")), "\x1b[31mtext\x1b[0m");
    let bold_value = "\x1b[1ma value\x1b[1m\x1b[0m";
    assert_eq!(colored(|| styled!("{bold {red}}")), bold_value);
}

#[test]
fn one_whitespace_character_separates_spec_and_content() {
    assert_eq!(colored(|| styled!("{red x}")), "\x1b[31mx\x1b[0m");
    assert_eq!(colored(|| styled!("{red\tx}")), "\x1b[31mx\x1b[0m");
    assert_eq!(colored(|| styled!("{red  x}")), "\x1b[31m x\x1b[0m");
}
