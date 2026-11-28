//! Gradient rendering through the public API.
//!
//! The colour level is process-wide, so every test that renders takes
//! [`LEVEL_LOCK`] through [`at`] before setting it.

use std::sync::{Mutex, MutexGuard};

use spraypaint::{Color, ColorLevel, Colorize, Gradient, Style, set_color_level};

static LEVEL_LOCK: Mutex<()> = Mutex::new(());

/// Set the colour level and hold the lock until the returned guard drops.
fn at(level: ColorLevel) -> MutexGuard<'static, ()> {
    let guard = LEVEL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_color_level(level);
    guard
}

const RED_TO_BLUE: &str =
    "\x1b[38;2;170;0;0ma\x1b[0m\x1b[38;2;85;0;85mb\x1b[0m\x1b[38;2;0;0;170mc\x1b[0m";

#[test]
fn two_stops_render_as_before() {
    let _guard = at(ColorLevel::TrueColor);
    let rendered = "abc".gradient([Color::RED, Color::BLUE]).to_string();
    assert_eq!(rendered, RED_TO_BLUE);
}

#[test]
fn stops_come_from_any_iterator_of_colours() {
    let _guard = at(ColorLevel::TrueColor);
    let from_vec = "abc".gradient(vec![Color::RED, Color::BLUE]).to_string();
    let from_iter = Gradient::new("abc", [Color::BLUE, Color::RED].into_iter().rev());
    assert_eq!(from_vec, RED_TO_BLUE);
    assert_eq!(from_iter.to_string(), RED_TO_BLUE);
}

#[test]
fn three_stops_pass_through_the_middle_stop() {
    let _guard = at(ColorLevel::TrueColor);
    let stops = [
        Color::rgb(255, 0, 0),
        Color::rgb(0, 255, 0),
        Color::rgb(0, 0, 255),
    ];
    let rendered = "abc".gradient(stops).to_string();
    assert_eq!(
        rendered,
        "\x1b[38;2;255;0;0ma\x1b[0m\x1b[38;2;0;255;0mb\x1b[0m\x1b[38;2;0;0;255mc\x1b[0m"
    );
}

#[test]
fn xterm_and_ansi_stops_interpolate_as_before() {
    let _guard = at(ColorLevel::TrueColor);
    let rendered = "The fox".gradient([Color::Xterm(100), Color::BRIGHT_CYAN]);
    let colours = ["135;135;0", "127;155;43", "118;175;85", "110;195;128"];
    let tail = ["102;215;170", "93;235;213", "85;255;255"];
    let expected: String = colours
        .iter()
        .chain(&tail)
        .zip("The fox".chars())
        .map(|(rgb, ch)| format!("\x1b[38;2;{rgb}m{ch}\x1b[0m"))
        .collect();
    assert_eq!(rendered.to_string(), expected);
}

#[test]
fn colour_advances_per_char_not_per_byte() {
    let _guard = at(ColorLevel::TrueColor);
    let rendered = "añz".gradient([Color::RED, Color::BLUE]).to_string();
    assert_eq!(rendered, RED_TO_BLUE.replace('b', "ñ").replace('c', "z"));
}

#[test]
fn each_colour_is_downgraded_to_the_colour_level() {
    let _guard = at(ColorLevel::Ansi16);
    let rendered = "ab".gradient([Color::rgb(255, 0, 0), Color::rgb(0, 0, 255)]);
    assert_eq!(rendered.to_string(), "\x1b[31ma\x1b[0m\x1b[34mb\x1b[0m");
}

#[test]
fn style_and_table_methods_layer_on_the_gradient() {
    let _guard = at(ColorLevel::TrueColor);
    let chained = "x".gradient([Color::rgb(1, 2, 3)]).bold().on_blue();
    let styled = "x"
        .gradient([Color::rgb(1, 2, 3)])
        .style(Style::new().bold().on_blue());
    assert_eq!(chained, styled);
    assert_eq!(
        chained.to_string(),
        "\x1b[1m\x1b[38;2;1;2;3m\x1b[44mx\x1b[0m"
    );
}

#[test]
fn gradient_length_matches_input() {
    let _guard = at(ColorLevel::TrueColor);
    let g = "hello".gradient([Color::RED, Color::CYAN]);
    let rendered = g.to_string();
    assert_eq!(rendered.matches("\x1b[0m").count(), 5);
}

#[test]
fn gradient_no_color_strips_ansi() {
    let _guard = at(ColorLevel::Off);
    let g = "hello".gradient([Color::RED, Color::CYAN]);
    let rendered = g.to_string();
    assert_eq!(rendered, "hello");
}
