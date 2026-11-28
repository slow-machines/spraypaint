//! Exact bytes when attributes, a downgraded foreground and a downgraded
//! background meet in one style, at every colour level.

use spraypaint::{Color, ColorLevel, Style, with_color_level};

fn mixed() -> String {
    let style = Style::new().bold().strikethrough().rgb(255, 87, 51);
    style.bg(Color::xterm(202)).apply("x").to_string()
}

#[test]
fn mixed_style_at_truecolor() {
    with_color_level(ColorLevel::TrueColor, || {
        assert_eq!(
            mixed(),
            "\x1b[1;9m\x1b[38;2;255;87;51m\x1b[48;5;202mx\x1b[0m"
        );
    });
}

#[test]
fn mixed_style_at_xterm256() {
    with_color_level(ColorLevel::Ansi256, || {
        assert_eq!(mixed(), "\x1b[1;9m\x1b[38;5;209m\x1b[48;5;202mx\x1b[0m");
    });
}

#[test]
fn mixed_style_at_basic16() {
    with_color_level(ColorLevel::Ansi16, || {
        assert_eq!(mixed(), "\x1b[1;9;91;47mx\x1b[0m");
    });
}

#[test]
fn all_attributes_render_in_sgr_order() {
    with_color_level(ColorLevel::Ansi16, || {
        let style = Style::new().strikethrough().hidden().reverse().blink_fast();
        let style = style.blink().underline().italic().dim().bold();
        let rendered = style.on_bright_white().red().apply("x").to_string();
        assert_eq!(rendered, "\x1b[1;2;3;4;5;6;7;8;9;31;107mx\x1b[0m");
    });
}

#[test]
fn ansi_then_extended_colour_flushes_the_ansi_code_first() {
    with_color_level(ColorLevel::TrueColor, || {
        let rendered = Style::new().red().on_rgb(1, 2, 3).apply("x").to_string();
        assert_eq!(rendered, "\x1b[31m\x1b[48;2;1;2;3mx\x1b[0m");
        let rendered = Style::new().rgb(1, 2, 3).on_red().apply("x").to_string();
        assert_eq!(rendered, "\x1b[38;2;1;2;3m\x1b[41mx\x1b[0m");
    });
}
