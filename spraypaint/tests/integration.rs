//! Exact escape sequences for colours, at each colour level.
//!
//! The colour level is process-wide, so every test takes [`LEVEL_LOCK`] through
//! [`at`]; without it, parallel tests overwrite each other's level.

use std::sync::{Mutex, MutexGuard};

use spraypaint::{ColorLevel, Colorize, set_color_level};

static LEVEL_LOCK: Mutex<()> = Mutex::new(());

/// Set the colour level and hold the lock until the returned guard drops.
fn at(level: ColorLevel) -> MutexGuard<'static, ()> {
    let guard = LEVEL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_color_level(level);
    guard
}

#[test]
fn basic_red_foreground() {
    let _guard = at(ColorLevel::TrueColor);
    let s = "hello".red().to_string();
    assert_eq!(s, "\x1b[31mhello\x1b[0m");
}

#[test]
fn basic_green_background() {
    let _guard = at(ColorLevel::TrueColor);
    let s = "hello".on_green().to_string();
    assert_eq!(s, "\x1b[42mhello\x1b[0m");
}

#[test]
fn truecolor_rgb() {
    let _guard = at(ColorLevel::TrueColor);
    let s = "test".rgb(255, 87, 51).to_string();
    assert_eq!(s, "\x1b[38;2;255;87;51mtest\x1b[0m");
}

#[test]
fn truecolor_hex() {
    let _guard = at(ColorLevel::TrueColor);
    let s = "test".hex(0xff5733).to_string();
    assert_eq!(s, "\x1b[38;2;255;87;51mtest\x1b[0m");
}

#[test]
fn background_rgb() {
    let _guard = at(ColorLevel::TrueColor);
    let s = "test".on_rgb(10, 20, 30).to_string();
    assert_eq!(s, "\x1b[48;2;10;20;30mtest\x1b[0m");
}

#[test]
fn no_color_strips_all_ansi() {
    let _guard = at(ColorLevel::Off);
    let s = "hello".red().bold().italic().to_string();
    assert_eq!(s, "hello");
}

#[test]
fn xterm256_level_uses_8bit_codes() {
    let _guard = at(ColorLevel::Ansi256);
    let s = "hi".rgb(255, 0, 0).to_string();
    assert_eq!(s, "\x1b[38;5;196mhi\x1b[0m");
}

#[test]
fn basic16_level_downgrades_rgb() {
    let _guard = at(ColorLevel::Ansi16);
    let s = "hi".rgb(200, 10, 10).to_string();
    assert_eq!(s, "\x1b[31mhi\x1b[0m");
}
