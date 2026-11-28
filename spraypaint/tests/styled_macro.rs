//! `styled!` renders a template to a `String`.

#![cfg(feature = "macros")]

use spraypaint::{ColorLevel, styled, with_color_level};

#[test]
fn styled_macro_literal() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = styled!("{red.bold Error:} all good");
        assert!(s.contains("\x1b[1;31mError:\x1b[0m"));
        assert!(s.contains(" all good"));
    });
}

#[test]
fn styled_macro_nested() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = styled!("{blue Welcome to {bold.underline spraypaint}}");
        assert!(s.contains("spraypaint"));
        assert!(s.contains("\x1b["));
    });
}

#[test]
fn styled_macro_with_expression() {
    with_color_level(ColorLevel::TrueColor, || {
        let name = "world";
        let s = styled!("Hello {green {name}}!");
        assert!(s.contains("world"));
        assert!(s.contains("\x1b[32m"));
    });
}

#[test]
fn styled_macro_plain_text() {
    with_color_level(ColorLevel::TrueColor, || {
        let s = styled!("no styling here");
        assert_eq!(s, "no styling here");
    });
}
