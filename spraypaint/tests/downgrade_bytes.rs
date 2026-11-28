//! Exact bytes when attributes, a downgraded foreground and a downgraded
//! background meet in one style, at every colour level.

use std::sync::{Mutex, MutexGuard};

use spraypaint::{Color, ColorLevel, Style, set_color_level};

static LEVEL_LOCK: Mutex<()> = Mutex::new(());

/// Set the colour level and hold the lock until the returned guard drops.
fn at(level: ColorLevel) -> MutexGuard<'static, ()> {
    let guard = LEVEL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_color_level(level);
    guard
}

fn mixed() -> String {
    let style = Style::new().bold().strikethrough().rgb(255, 87, 51);
    style.bg(Color::xterm(202)).apply("x").to_string()
}

#[test]
fn mixed_style_at_truecolor() {
    let _guard = at(ColorLevel::TrueColor);
    assert_eq!(
        mixed(),
        "\x1b[1;9m\x1b[38;2;255;87;51m\x1b[48;5;202mx\x1b[0m"
    );
}

#[test]
fn mixed_style_at_xterm256() {
    let _guard = at(ColorLevel::Xterm256);
    assert_eq!(mixed(), "\x1b[1;9m\x1b[38;5;209m\x1b[48;5;202mx\x1b[0m");
}

#[test]
fn mixed_style_at_basic16() {
    let _guard = at(ColorLevel::Basic16);
    assert_eq!(mixed(), "\x1b[1;9;91;47mx\x1b[0m");
}

#[test]
fn all_attributes_render_in_sgr_order() {
    let _guard = at(ColorLevel::Basic16);
    let style = Style::new().strikethrough().hidden().reverse().blink_fast();
    let style = style.blink().underline().italic().dim().bold();
    let rendered = style.on_bright_white().red().apply("x").to_string();
    assert_eq!(rendered, "\x1b[1;2;3;4;5;6;7;8;9;31;107mx\x1b[0m");
}

#[test]
fn ansi_then_extended_colour_flushes_the_ansi_code_first() {
    let _guard = at(ColorLevel::TrueColor);
    let rendered = Style::new().red().on_rgb(1, 2, 3).apply("x").to_string();
    assert_eq!(rendered, "\x1b[31m\x1b[48;2;1;2;3mx\x1b[0m");
    let rendered = Style::new().rgb(1, 2, 3).on_red().apply("x").to_string();
    assert_eq!(rendered, "\x1b[38;2;1;2;3m\x1b[41mx\x1b[0m");
}
