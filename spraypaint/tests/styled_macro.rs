//! `styled!` renders a template to a `String`.
//!
//! The colour level is process-wide, so every test takes [`LEVEL_LOCK`] through
//! [`at`]; without it, parallel tests overwrite each other's level.

#![cfg(feature = "macros")]

use std::sync::{Mutex, MutexGuard};

use spraypaint::{ColorLevel, set_color_level, styled};

static LEVEL_LOCK: Mutex<()> = Mutex::new(());

/// Set the colour level and hold the lock until the returned guard drops.
fn at(level: ColorLevel) -> MutexGuard<'static, ()> {
    let guard = LEVEL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_color_level(level);
    guard
}

#[test]
fn styled_macro_literal() {
    let _guard = at(ColorLevel::TrueColor);
    let s = styled!("{red.bold Error:} all good");
    assert!(s.contains("\x1b[1;31mError:\x1b[0m"));
    assert!(s.contains(" all good"));
}

#[test]
fn styled_macro_nested() {
    let _guard = at(ColorLevel::TrueColor);
    let s = styled!("{blue Welcome to {bold.underline spraypaint}}");
    assert!(s.contains("spraypaint"));
    assert!(s.contains("\x1b["));
}

#[test]
fn styled_macro_with_expression() {
    let _guard = at(ColorLevel::TrueColor);
    let name = "world";
    let s = styled!("Hello {green {name}}!");
    assert!(s.contains("world"));
    assert!(s.contains("\x1b[32m"));
}

#[test]
fn styled_macro_plain_text() {
    let _guard = at(ColorLevel::TrueColor);
    let s = styled!("no styling here");
    assert_eq!(s, "no styling here");
}
