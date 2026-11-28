//! Standard traits, conversions and names on the public types
//! (issue #7 resolution, "Per-type decisions").
//!
//! The negative half of the contract (`Styled::and` is gone, `Color` cannot
//! be matched exhaustively, unused builders are flagged) is checked by the
//! `compile_fail` doc-tests in `src/color/convert.rs`.

use std::collections::HashSet;
use std::fmt::Debug;
use std::hash::Hash;

use spraypaint::{AnsiColor, Color, Colorize, Style, Styled};

fn assert_value_type<T: Debug + Clone + Copy + PartialEq + Eq + Hash + Default>() {}
fn assert_eq_type<T: PartialEq + Eq>() {}
fn assert_hash_type<T: Hash + Eq>() {}

#[test]
fn style_has_the_standard_derives() {
    assert_value_type::<Style>();
    assert_eq!(Style::default(), Style::new());
}

#[test]
fn equal_styles_hash_alike() {
    let mut seen = HashSet::new();
    seen.insert(Style::new().red().bold());
    seen.insert(Style::new().bold().red());
    seen.insert(Style::new().red());
    assert_eq!(seen.len(), 2);
}

#[test]
fn styled_compares_value_and_style() {
    assert_eq_type::<Styled<&str>>();
    assert_eq!("x".red().bold(), Style::new().red().bold().apply("x"));
    assert_ne!("x".red(), "x".blue());
    assert_ne!("x".red(), "y".red());
}

#[test]
fn colors_are_hashable() {
    assert_hash_type::<Color>();
    assert_hash_type::<AnsiColor>();
    let seen: HashSet<Color> = [Color::RED, Color::Rgb(1, 2, 3), Color::RED].into();
    assert_eq!(seen.len(), 2);
}

#[test]
fn color_converts_from_ansi_color() {
    assert_eq!(Color::from(AnsiColor::Red), Color::RED);
    let color: Color = AnsiColor::BrightCyan.into();
    assert_eq!(color, Color::Ansi(AnsiColor::BrightCyan));
}

#[test]
fn color_converts_from_rgb_tuple() {
    assert_eq!(Color::from((255, 87, 51)), Color::Rgb(255, 87, 51));
    let color: Color = (0, 0, 0).into();
    assert_eq!(color, Color::rgb(0, 0, 0));
}

#[test]
fn styled_style_layers_onto_the_same_value() {
    let layered: Styled<&str> = "x".red().style(Style::new().bold().on_blue());
    assert_eq!(layered, Style::new().red().bold().on_blue().apply("x"));
}

#[test]
fn styled_style_overrides_colours_and_unions_attributes() {
    let layered = "x".red().italic().style(Style::new().green().bold());
    assert_eq!(layered, Style::new().green().italic().bold().apply("x"));
}
