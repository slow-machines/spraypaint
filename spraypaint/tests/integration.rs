//! Exact escape sequences for colours, at each colour level.

use spraypaint::{ColorLevel, Colorize, with_color_level};

#[test]
fn basic_red_foreground() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "hello".red().to_string();
        assert_eq!(s, "\x1b[31mhello\x1b[0m");
    });
}

#[test]
fn basic_green_background() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "hello".on_green().to_string();
        assert_eq!(s, "\x1b[42mhello\x1b[0m");
    });
}

#[test]
fn truecolor_rgb() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "test".rgb(255, 87, 51).to_string();
        assert_eq!(s, "\x1b[38;2;255;87;51mtest\x1b[0m");
    });
}

#[test]
fn truecolor_hex() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "test".hex(0xff5733).to_string();
        assert_eq!(s, "\x1b[38;2;255;87;51mtest\x1b[0m");
    });
}

#[test]
fn background_rgb() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "test".on_rgb(10, 20, 30).to_string();
        assert_eq!(s, "\x1b[48;2;10;20;30mtest\x1b[0m");
    });
}

#[test]
fn no_color_strips_all_ansi() {
    with_color_level(ColorLevel::Off, || {
        let s = "hello".red().bold().italic().to_string();
        assert_eq!(s, "hello");
    });
}

#[test]
fn xterm256_level_uses_8bit_codes() {
    with_color_level(ColorLevel::Ansi256, || {
        let s = "hi".rgb(255, 0, 0).to_string();
        assert_eq!(s, "\x1b[38;5;196mhi\x1b[0m");
    });
}

#[test]
fn basic16_level_downgrades_rgb() {
    with_color_level(ColorLevel::Ansi16, || {
        let s = "hi".rgb(200, 10, 10).to_string();
        assert_eq!(s, "\x1b[31mhi\x1b[0m");
    });
}
