//! The scoped override: one thread, one closure, restored afterwards.
//!
//! Nothing here sets the process-wide override, which would race with every
//! other unit test; `tests/overrides.rs` covers it in a process of its own.

use std::panic::catch_unwind;

use crate::detect::{ColorLevel, Stream, color_level, fake_detection, with_color_level};

/// The levels the two streams resolve to.
fn levels() -> (ColorLevel, ColorLevel) {
    (color_level(Stream::Stdout), color_level(Stream::Stderr))
}

/// Detection that answers Off for stdout and Ansi16 for stderr.
const DETECTED: (ColorLevel, ColorLevel) = (ColorLevel::Off, ColorLevel::Ansi16);

#[test]
fn a_scoped_level_beats_detection_on_both_streams() {
    let _fake = fake_detection(DETECTED.0, DETECTED.1);
    let inside = with_color_level(ColorLevel::TrueColor, levels);
    assert_eq!(inside, (ColorLevel::TrueColor, ColorLevel::TrueColor));
}

#[test]
fn detection_returns_when_the_closure_ends() {
    let _fake = fake_detection(DETECTED.0, DETECTED.1);
    with_color_level(ColorLevel::TrueColor, || ());
    assert_eq!(levels(), DETECTED);
}

#[test]
fn the_closures_value_is_returned() {
    assert_eq!(with_color_level(ColorLevel::Off, || 7), 7);
}

#[test]
fn a_nested_scope_restores_the_outer_level() {
    let after_inner = with_color_level(ColorLevel::Ansi256, || {
        let inner = with_color_level(ColorLevel::Off, levels);
        assert_eq!(inner, (ColorLevel::Off, ColorLevel::Off));
        levels()
    });
    assert_eq!(after_inner, (ColorLevel::Ansi256, ColorLevel::Ansi256));
}

#[test]
fn a_panic_in_the_closure_restores_detection() {
    let _fake = fake_detection(DETECTED.0, DETECTED.1);
    let panicked = catch_unwind(|| with_color_level(ColorLevel::TrueColor, || panic!("inside")));
    assert!(panicked.is_err());
    assert_eq!(levels(), DETECTED);
}

#[test]
fn a_panic_in_a_nested_scope_restores_the_outer_level() {
    let outer = with_color_level(ColorLevel::Ansi256, || {
        let inner = || with_color_level(ColorLevel::Off, || panic!("inside"));
        assert!(catch_unwind(inner).is_err());
        levels()
    });
    assert_eq!(outer, (ColorLevel::Ansi256, ColorLevel::Ansi256));
}

#[test]
fn a_scoped_level_stays_on_its_thread() {
    let elsewhere = with_color_level(ColorLevel::TrueColor, || {
        let other = std::thread::spawn(|| with_color_level(ColorLevel::Off, levels));
        (levels(), other.join().ok())
    });
    let truecolor = (ColorLevel::TrueColor, ColorLevel::TrueColor);
    let off = (ColorLevel::Off, ColorLevel::Off);
    assert_eq!(elsewhere, (truecolor, Some(off)));
}
