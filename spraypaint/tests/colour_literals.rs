//! Colour literal tokens in a template: `#rgb`, `#rrggbb`, `rgb(r,g,b)` and
//! `xterm(n)` for the foreground, and each after `on_` for the background.
//!
//! The tests look for the colour's parameters in the output instead of
//! pinning whole escape sequences, which are not part of the contract.

#![cfg(feature = "macros")]

use spraypaint::{ColorLevel, strip_ansi, styled, with_color_level};

const ORANGE: &str = "38;2;255;136;0";
const NAVY_BACKGROUND: &str = "48;2;10;20;30";

/// Renders with truecolour on, so every literal is written as it is.
fn truecolor(render: impl FnOnce() -> String) -> String {
    with_color_level(ColorLevel::TrueColor, render)
}

/// Asserts that `rendered` is the text `a` carrying the colour `params`.
fn assert_colored(rendered: &str, params: &str) {
    assert!(rendered.contains(params), "{rendered:?} lacks {params}");
    assert_eq!(strip_ansi(rendered), "a");
}

#[test]
fn a_hex_literal_sets_the_foreground() {
    assert_colored(&truecolor(|| styled!("{#ff8800 a}")), ORANGE);
    assert_colored(&truecolor(|| styled!("{#FF8800 a}")), ORANGE);
    assert_colored(&truecolor(|| styled!("{#f80 a}")), ORANGE);
}

#[test]
fn a_hex_literal_after_on_sets_the_background() {
    assert_colored(&truecolor(|| styled!("{on_#0a141e a}")), NAVY_BACKGROUND);
    assert_colored(&truecolor(|| styled!("{on_#f80 a}")), "48;2;255;136;0");
}

#[test]
fn rgb_literals_set_either_ground() {
    assert_colored(&truecolor(|| styled!("{rgb(255,136,0) a}")), ORANGE);
    let background = truecolor(|| styled!("{on_rgb(10,20,30) a}"));
    assert_colored(&background, NAVY_BACKGROUND);
}

#[test]
fn xterm_literals_set_either_ground() {
    assert_colored(&truecolor(|| styled!("{xterm(208) a}")), "38;5;208");
    assert_colored(&truecolor(|| styled!("{on_xterm(17) a}")), "48;5;17");
}

#[test]
fn spaces_are_allowed_inside_the_parentheses() {
    assert_colored(&truecolor(|| styled!("{rgb(255, 136, 0) a}")), ORANGE);
    let background = truecolor(|| styled!("{on_rgb( 10 , 20 , 30 ) a}"));
    assert_colored(&background, NAVY_BACKGROUND);
    assert_colored(&truecolor(|| styled!("{xterm( 208 ) a}")), "38;5;208");
}

#[test]
fn literals_join_other_style_tokens_with_dots() {
    let rendered = truecolor(|| styled!("{bold.#ff8800.on_xterm(17) a}"));
    assert_colored(&rendered, ORANGE);
    assert_colored(&rendered, "48;5;17");
    assert_ne!(rendered, truecolor(|| styled!("{#ff8800.on_xterm(17) a}")));
}

#[test]
fn one_whitespace_after_the_closing_parenthesis_is_the_separator() {
    let rendered = truecolor(|| styled!("{rgb(255, 136, 0)  a}"));
    assert_eq!(strip_ansi(&rendered), " a");
}

#[test]
fn a_literal_alone_in_its_group_is_still_an_interpolation() {
    let xterm = |index: u8| index + 1;
    assert_eq!(styled!("{xterm(1)}"), "2");
}
