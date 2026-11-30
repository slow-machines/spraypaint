//! The colour level a stream resolves to, and the level a render uses.

use super::stream::stderr_scope;
use super::{ColorLevel, Stream, color_level, fake_detection, render_level, with_color_level};

#[test]
fn levels_are_ordered() {
    assert!(ColorLevel::Off < ColorLevel::Ansi16);
    assert!(ColorLevel::Ansi16 < ColorLevel::Ansi256);
    assert!(ColorLevel::Ansi256 < ColorLevel::TrueColor);
}

#[test]
fn each_stream_resolves_to_its_own_level() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::TrueColor);
    assert_eq!(color_level(Stream::Stdout), ColorLevel::Off);
    assert_eq!(color_level(Stream::Stderr), ColorLevel::TrueColor);
}

#[test]
fn a_render_uses_stdouts_level() {
    let _fake = fake_detection(ColorLevel::Ansi256, ColorLevel::Off);
    assert_eq!(render_level(), ColorLevel::Ansi256);
}

#[test]
fn a_render_in_a_stderr_scope_uses_stderrs_level() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::Ansi16);
    let scope = stderr_scope();
    assert_eq!(render_level(), ColorLevel::Ansi16);
    drop(scope);
    assert_eq!(render_level(), ColorLevel::Off);
}

#[test]
fn a_scoped_override_beats_both_streams_levels() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::Ansi16);
    let _scope = stderr_scope();
    let inside = with_color_level(ColorLevel::TrueColor, render_level);
    assert_eq!(inside, ColorLevel::TrueColor);
    assert_eq!(render_level(), ColorLevel::Ansi16);
}
