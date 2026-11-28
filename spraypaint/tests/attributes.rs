//! Exact escape sequences for attributes and combined styles.

use spraypaint::{ColorLevel, Colorize, Style, with_color_level};

#[test]
fn bold_attribute() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "bold".bold().to_string();
        assert_eq!(s, "\x1b[1mbold\x1b[0m");
    });
}

#[test]
fn italic_attribute() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "italic".italic().to_string();
        assert_eq!(s, "\x1b[3mitalic\x1b[0m");
    });
}

#[test]
fn underline_attribute() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "under".underline().to_string();
        assert_eq!(s, "\x1b[4munder\x1b[0m");
    });
}

#[test]
fn strikethrough_attribute() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "strike".strikethrough().to_string();
        assert_eq!(s, "\x1b[9mstrike\x1b[0m");
    });
}

#[test]
fn bold_red() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "error".red().bold().to_string();
        assert_eq!(s, "\x1b[1;31merror\x1b[0m");
    });
}

#[test]
fn red_on_blue_italic() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = "warn".red().on_blue().italic().to_string();
        assert_eq!(s, "\x1b[3;31;44mwarn\x1b[0m");
    });
}

#[test]
fn style_builder() {
    with_color_level(ColorLevel::TrueColor, || {
        let sty = Style::new().green().bold().underline();
        let s = sty.apply("go").to_string();
        assert_eq!(s, "\x1b[1;4;32mgo\x1b[0m");
    });
}

#[test]
fn colorize_on_integer() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = 42_i32.red().to_string();
        assert_eq!(s, "\x1b[31m42\x1b[0m");
    });
}

#[test]
fn colorize_on_string_type() {
    with_color_level(ColorLevel::TrueColor, || {
        let owned = String::from("owned");
        let s = owned.green().bold().to_string();
        assert_eq!(s, "\x1b[1;32mowned\x1b[0m");
    });
}
