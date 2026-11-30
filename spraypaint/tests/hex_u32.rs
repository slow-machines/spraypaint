//! `hex` and `on_hex` take a `u32`, so a hex colour in code cannot be wrong.

#[cfg(feature = "macros")]
use spraypaint::styled;
use spraypaint::{Color, ColorLevel, Colorize, Style, with_color_level};

const BRAND: Color = Color::hex(0x6c5ce7);
const BANNER: Style = Style::new().hex(0x6c5ce7).on_hex(0x0a141e);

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
    with_color_level(ColorLevel::TrueColor, || {
        let fg = "x".hex(0xff5733).to_string();
        assert_eq!(fg, "\x1b[38;2;255;87;51mx\x1b[0m");
        let bg = "x".on_hex(0x0a141e).to_string();
        assert_eq!(bg, "\x1b[48;2;10;20;30mx\x1b[0m");
    });
}

#[test]
fn styled_chains_take_a_u32() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "x".bold().hex(0xff5733).on_hex(0x0a141e).to_string();
        assert_eq!(s, "\x1b[1m\x1b[38;2;255;87;51m\x1b[48;2;10;20;30mx\x1b[0m");
    });
}

#[cfg(feature = "macros")]
#[test]
fn templates_accept_hex_tokens() {
    with_color_level(ColorLevel::TrueColor, || {
        let orange = "\x1b[38;2;255;136;0ma\x1b[0m";
        assert_eq!(styled!("{hex(#ff8800) a}"), orange);
        assert_eq!(styled!("{hex(ff8800) a}"), orange);
        assert_eq!(styled!("{hex(#f80) a}"), orange);
        assert_eq!(styled!("{hex(#FF8800) a}"), orange);
        let bold = "\x1b[1m\x1b[38;2;255;136;0ma\x1b[0m";
        assert_eq!(styled!("{bold.hex(#ff8800) a}"), bold);
    });
}
