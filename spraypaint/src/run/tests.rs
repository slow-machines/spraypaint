//! The opening and closing sequences of a run.

use super::{Close, Open};
use crate::Style;
use crate::detect::{ColorLevel, with_color_level};

const BLUE: Style = Style::new().blue();
const NESTED: Style = BLUE.merge(Style::new().bold().underline());

/// `value` rendered with colour on.
fn colored(value: impl std::fmt::Display) -> String {
    with_color_level(ColorLevel::TrueColor, || value.to_string())
}

#[test]
fn open_writes_the_styles_opening_sequence() {
    assert_eq!(colored(Open(BLUE)), "\x1b[34m");
}

#[test]
fn close_writes_a_full_reset() {
    assert_eq!(colored(Close(BLUE)), "\x1b[0m");
}

#[test]
fn a_merged_style_opens_with_every_enclosing_style() {
    assert_eq!(colored(Open(NESTED)), "\x1b[1;4;34m");
    let red_over_blue = BLUE.on_white().merge(Style::new().red());
    assert_eq!(colored(Open(red_over_blue)), "\x1b[31;47m");
}

#[test]
fn an_empty_style_writes_nothing() {
    assert_eq!(colored(Open(Style::new())), "");
    assert_eq!(colored(Close(Style::new())), "");
}

#[test]
fn nothing_is_written_when_colour_is_off() {
    let render = || format!("{}{}", Open(NESTED), Close(NESTED));
    assert_eq!(with_color_level(ColorLevel::Off, render), "");
}

#[test]
fn a_run_is_built_in_a_const_context() {
    const OPEN: Open = Open(const { Style::new().rgb(1, 2, 3).merge(Style::new().dim()) });
    assert_eq!(colored(OPEN), "\x1b[2m\x1b[38;2;1;2;3m");
}
