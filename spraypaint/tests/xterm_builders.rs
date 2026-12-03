//! The xterm palette builders, `xterm` and `on_xterm`, exist on `Style`,
//! `Styled` and `Colorize`, as the `rgb` and `hex` builders do. The template
//! tokens `xterm(n)` and `on_xterm(n)` expand to them.

use spraypaint::{Color, ColorLevel, Colorize, Style, Styled, with_color_level};

const PANEL: Style = Style::new().xterm(208).on_xterm(17);

/// Renders with 256 colours on, so palette indices are written as they are.
fn ansi256(render: impl FnOnce() -> String) -> String {
    with_color_level(ColorLevel::Ansi256, render)
}

#[test]
fn style_builders_are_const_and_set_each_ground() {
    let expected = Style::new().fg(Color::xterm(208)).bg(Color::xterm(17));
    assert_eq!(PANEL, expected);
}

#[test]
fn colorize_sets_an_xterm_background() {
    let rendered = ansi256(|| "x".on_xterm(17).to_string());
    assert_eq!(rendered, "\x1b[48;5;17mx\x1b[0m");
}

#[test]
fn a_styled_chain_updates_its_style_in_place() {
    let chained: Styled<&str> = "x".bold().xterm(208).on_xterm(17);
    let rendered = ansi256(|| chained.to_string());
    assert_eq!(rendered, "\x1b[1m\x1b[38;5;208m\x1b[48;5;17mx\x1b[0m");
}

#[test]
fn a_later_xterm_colour_replaces_an_earlier_colour() {
    let rendered = ansi256(|| "x".red().xterm(208).to_string());
    assert_eq!(rendered, "\x1b[38;5;208mx\x1b[0m");
}
