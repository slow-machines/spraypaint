//! `Styled` renders at the level of the stream the render is for.

use super::*;
use crate::detect::stream::stderr_scope;
use crate::detect::{ColorLevel, fake_detection, with_color_level};

const HELLO: Styled<&str> = Style::new().red().bold().apply("hello");
const COLOURED: &str = "\x1b[1;31mhello\x1b[0m";

#[test]
fn display_opens_and_resets_the_style() {
    let rendered = with_color_level(ColorLevel::TrueColor, || HELLO.to_string());
    assert_eq!(rendered, COLOURED);
}

#[test]
fn off_emits_no_escapes() {
    let rendered = with_color_level(ColorLevel::Off, || HELLO.to_string());
    assert_eq!(rendered, "hello");
}

#[test]
fn bare_display_ignores_stderrs_level() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::TrueColor);
    assert_eq!(format!("{HELLO}"), "hello");
}

#[test]
fn a_stderr_scope_renders_at_stderrs_level() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::TrueColor);
    let _scope = stderr_scope();
    assert_eq!(HELLO.to_string(), COLOURED);
}

#[test]
fn a_stderr_scope_downgrades_to_stderrs_level() {
    let _fake = fake_detection(ColorLevel::TrueColor, ColorLevel::Ansi16);
    let _scope = stderr_scope();
    let rendered = Style::new().rgb(200, 10, 10).apply("x").to_string();
    assert_eq!(rendered, "\x1b[31mx\x1b[0m");
}

#[test]
fn a_stderr_scope_reaches_nested_styles() {
    let _fake = fake_detection(ColorLevel::TrueColor, ColorLevel::Off);
    let _scope = stderr_scope();
    let nested = Style::new().bold().apply(HELLO);
    assert_eq!(nested.to_string(), "hello");
}
