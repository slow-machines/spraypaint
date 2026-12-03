//! End to end: the macros' stderr forms render at stderr's colour level, and
//! their stdout forms at stdout's.

use spraypaint_macros::{paint, styled};

use super::current;
use crate::Colorize as _;
use crate::detect::{ColorLevel, Stream, fake_detection};

#[test]
fn styled_renders_at_stdouts_level() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::TrueColor);
    assert_eq!(styled!("{red.bold a} b"), "a b");
}

#[test]
fn styled_for_stderr_renders_at_stderrs_level() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::TrueColor);
    assert_eq!(styled!(stderr, "{red.bold a} b"), "\x1b[1;31ma\x1b[0m b");
}

#[test]
fn styled_for_stderr_downgrades_to_stderrs_level() {
    let _fake = fake_detection(ColorLevel::TrueColor, ColorLevel::Ansi16);
    assert_eq!(styled!(stderr, "{rgb(200,10,10) a}"), "\x1b[31ma\x1b[0m");
}

#[test]
fn an_interpolated_style_uses_the_macros_stream() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::TrueColor);
    let name = "x".green();
    assert_eq!(styled!(stderr, "{name}"), "\x1b[32mx\x1b[0m");
    assert_eq!(styled!("{name}"), "x");
}

#[test]
fn the_stderr_scope_ends_with_the_macro() {
    let _ = styled!(stderr, "{red a}");
    assert_eq!(current(), Stream::Stdout);
    paint!(stderr, "");
    assert_eq!(current(), Stream::Stdout);
}

#[test]
fn the_stderr_scope_ends_with_an_inline_paint() {
    paint!(stderr, inline, "");
    assert_eq!(current(), Stream::Stdout);
    paint!(inline, stderr, "");
    assert_eq!(current(), Stream::Stdout);
}
