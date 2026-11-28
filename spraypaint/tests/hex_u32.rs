//! `hex` and `on_hex` take a `u32`, so a hex colour in code cannot be wrong.

use std::sync::{Mutex, MutexGuard};

#[cfg(feature = "macros")]
use spraypaint::styled;
use spraypaint::{Color, ColorLevel, Colorize, Style, set_color_level};

const BRAND: Color = Color::hex(0x6c5ce7);
const BANNER: Style = Style::new().hex(0x6c5ce7).on_hex(0x0a141e);

static LEVEL_LOCK: Mutex<()> = Mutex::new(());

/// Set the colour level and hold the lock until the returned guard drops.
fn truecolor() -> MutexGuard<'static, ()> {
    let guard = LEVEL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_color_level(ColorLevel::TrueColor);
    guard
}

#[test]
fn color_hex_is_a_const_constructor() {
    assert_eq!(BRAND, Color::Rgb(0x6c, 0x5c, 0xe7));
    assert_eq!(Color::hex(0), Color::Rgb(0, 0, 0));
    assert_eq!(Color::hex(0xff_ffff), Color::Rgb(255, 255, 255));
}

#[test]
fn only_the_low_24_bits_are_used() {
    assert_eq!(Color::hex(0xff6c_5ce7), BRAND);
    assert_eq!(Color::hex(0x0100_0000), Color::Rgb(0, 0, 0));
    assert_eq!(Color::hex(u32::MAX), Color::Rgb(255, 255, 255));
    assert_eq!(Style::new().hex(0xab6c_5ce7), Style::new().fg(BRAND));
    let white = Style::new().on_rgb(255, 255, 255);
    assert_eq!(Style::new().on_hex(u32::MAX), white);
}

#[test]
fn style_hex_builders_are_const() {
    let expected = Style::new().rgb(0x6c, 0x5c, 0xe7).on_rgb(10, 20, 30);
    assert_eq!(BANNER, expected);
}

#[test]
fn colorize_takes_a_u32() {
    let _guard = truecolor();
    let fg = "x".hex(0xff5733).to_string();
    assert_eq!(fg, "\x1b[38;2;255;87;51mx\x1b[0m");
    let bg = "x".on_hex(0x0a141e).to_string();
    assert_eq!(bg, "\x1b[48;2;10;20;30mx\x1b[0m");
}

#[test]
fn styled_chains_take_a_u32() {
    let _guard = truecolor();
    let s = "x".bold().hex(0xff5733).on_hex(0x0a141e).to_string();
    assert_eq!(s, "\x1b[1m\x1b[38;2;255;87;51m\x1b[48;2;10;20;30mx\x1b[0m");
}

#[cfg(feature = "macros")]
#[test]
fn templates_accept_hex_tokens() {
    let _guard = truecolor();
    let orange = "\x1b[38;2;255;136;0ma\x1b[0m";
    assert_eq!(styled!("{hex(#ff8800) a}"), orange);
    assert_eq!(styled!("{hex(ff8800) a}"), orange);
    assert_eq!(styled!("{hex(#f80) a}"), orange);
    assert_eq!(styled!("{hex(#FF8800) a}"), orange);
    let bold = "\x1b[1m\x1b[38;2;255;136;0ma\x1b[0m";
    assert_eq!(styled!("{bold.hex(#ff8800) a}"), bold);
}
