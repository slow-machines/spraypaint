//! Nested spans flatten into sibling runs, each with the merged style of its
//! enclosing spans (ADR 0006).

#![cfg(feature = "macros")]

use spraypaint::{ColorLevel, Colorize, styled, with_color_level};

/// Runs `render` with colour on, so runs show up as escape sequences.
fn colored(render: impl FnOnce() -> String) -> String {
    with_color_level(ColorLevel::TrueColor, render)
}

#[test]
fn the_readme_example_styles_its_trailing_text() {
    let rendered = colored(|| styled!("{blue Welcome to {bold.underline spraypaint}!}"));
    let expected = "\x1b[34mWelcome to \x1b[0m\x1b[1;4;34mspraypaint\x1b[0m\x1b[34m!\x1b[0m";
    assert_eq!(rendered, expected);
}

#[test]
fn an_inner_colour_overrides_and_attributes_accumulate() {
    let rendered = colored(|| styled!("{red.on_white.bold a{blue.italic b}c}"));
    let expected = "\x1b[1;31;47ma\x1b[0m\x1b[1;3;34;47mb\x1b[0m\x1b[1;31;47mc\x1b[0m";
    assert_eq!(rendered, expected);
}

#[test]
fn an_inner_background_overrides_the_outer_one() {
    let rendered = colored(|| styled!("{on_red {on_blue x}}"));
    assert_eq!(rendered, "\x1b[44mx\x1b[0m");
}

#[test]
fn styles_merge_through_every_level_of_nesting() {
    let rendered = colored(|| styled!("{red {bold {underline x}} y}"));
    assert_eq!(rendered, "\x1b[1;4;31mx\x1b[0m\x1b[31m y\x1b[0m");
}

#[test]
fn the_enclosing_style_opens_again_after_a_styled_value() {
    let name = "Ferris".red();
    let rendered = colored(|| styled!("{blue Hello {name}!}"));
    let expected = "\x1b[34mHello \x1b[31mFerris\x1b[0m\x1b[34m!\x1b[0m";
    assert_eq!(rendered, expected);
}

#[test]
fn an_inline_styled_expression_is_followed_by_the_enclosing_style() {
    let name = "Ferris";
    let rendered = colored(|| styled!("{blue.bold {name.red()} is here}"));
    let after_value = rendered.split("Ferris\x1b[0m").nth(1);
    assert_eq!(after_value, Some("\x1b[1;34m is here\x1b[0m"));
}

#[test]
fn nothing_is_reopened_outside_a_span() {
    let name = "Ferris".red();
    let rendered = colored(|| styled!("Hello {name}!"));
    assert_eq!(rendered, "Hello \x1b[31mFerris\x1b[0m!");
}

#[test]
fn nothing_is_emitted_when_colour_is_off() {
    let name = "Ferris".red();
    let render = || styled!("{blue Hello {name}, welcome to {bold.underline spraypaint}!}");
    let rendered = with_color_level(ColorLevel::Off, render);
    assert_eq!(rendered, "Hello Ferris, welcome to spraypaint!");
}
