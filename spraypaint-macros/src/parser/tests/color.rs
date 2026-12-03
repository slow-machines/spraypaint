//! Colour literal tokens: `#rrggbb`, `rgb(r,g,b)` and `xterm(n)`, and each
//! after `on_` for the background.

use crate::parser::StyleToken;
use crate::parser::color::literal;

const ORANGE: u32 = 0xff_8800;

fn token(word: &str) -> Option<StyleToken> {
    literal(word).ok()
}

/// The message of the error `word` is rejected with.
fn message(word: &str) -> String {
    match literal(word) {
        Ok(token) => panic!("`{word}` was accepted: {token:?}"),
        Err(error) => error.message().to_owned(),
    }
}

#[test]
fn a_hex_literal_is_three_or_six_digits_after_a_hash() {
    assert_eq!(token("#ff8800"), Some(StyleToken::Hex(ORANGE)));
    assert_eq!(token("#FF8800"), Some(StyleToken::Hex(ORANGE)));
    assert_eq!(token("#f80"), Some(StyleToken::Hex(ORANGE)));
    assert_eq!(token("#000"), Some(StyleToken::Hex(0)));
    assert_eq!(token("on_#ff8800"), Some(StyleToken::OnHex(ORANGE)));
    assert_eq!(token("on_#f80"), Some(StyleToken::OnHex(ORANGE)));
}

#[test]
fn an_rgb_literal_is_three_components() {
    assert_eq!(token("rgb(1,2,3)"), Some(StyleToken::Rgb(1, 2, 3)));
    assert_eq!(token("rgb(255,0,255)"), Some(StyleToken::Rgb(255, 0, 255)));
    assert_eq!(token("on_rgb(1,2,3)"), Some(StyleToken::OnRgb(1, 2, 3)));
}

#[test]
fn an_xterm_literal_is_one_palette_index() {
    assert_eq!(token("xterm(0)"), Some(StyleToken::Xterm(0)));
    assert_eq!(token("xterm(208)"), Some(StyleToken::Xterm(208)));
    assert_eq!(token("on_xterm(255)"), Some(StyleToken::OnXterm(255)));
}

#[test]
fn spaces_are_allowed_inside_the_parentheses() {
    assert_eq!(token("rgb(1, 2, 3)"), Some(StyleToken::Rgb(1, 2, 3)));
    assert_eq!(
        token("on_rgb( 1 ,2 , 3 )"),
        Some(StyleToken::OnRgb(1, 2, 3))
    );
    assert_eq!(token("xterm( 208 )"), Some(StyleToken::Xterm(208)));
    assert_eq!(token("on_xterm(\t17)"), Some(StyleToken::OnXterm(17)));
}

#[test]
fn an_invalid_hex_literal_is_an_error_naming_the_token() {
    let bad = [
        "#", "#ff880", "#ff88001", "#zzzzzz", "#+ff", "#ééé", "##fff",
    ];
    for word in bad.into_iter().chain(["on_#", "on_#12", "#f80x", "# f80"]) {
        let expected = format!("invalid hex colour `{word}` in paint! template");
        assert!(message(word).starts_with(&expected), "{word}");
    }
    let hint = "hint: write three or six hex digits, as in `#f80` or `on_#ff8800`";
    assert!(message("#12345").ends_with(hint));
}

#[test]
fn an_invalid_rgb_literal_is_an_error_naming_the_token() {
    let arity = ["rgb()", "rgb(1,2)", "rgb(1,2,3,4)", "rgb(1,,3)"];
    let range = ["rgb(256,0,0)", "rgb(-1,2,3)", "on_rgb(0,0,999)"];
    let form = ["rgb(a,b,c)", "rgb(1,2,3", "rgb(+1,2,3)", "rgb(1,2,3)x"];
    for word in arity.into_iter().chain(range).chain(form) {
        let expected = format!("invalid rgb colour `{word}` in paint! template");
        assert!(message(word).starts_with(&expected), "{word}");
    }
    let hint = "hint: write three components from 0 to 255, \
        as in `rgb(255,136,0)` or `on_rgb(255, 136, 0)`";
    assert!(message("rgb(1,2)").ends_with(hint));
}

#[test]
fn an_invalid_xterm_literal_is_an_error_naming_the_token() {
    let bad = ["xterm()", "xterm(256)", "xterm(1,2)", "xterm(x)", "xterm(1"];
    for word in bad.into_iter().chain(["on_xterm(300)", "xterm(+1)"]) {
        let expected = format!("invalid xterm colour `{word}` in paint! template");
        assert!(message(word).starts_with(&expected), "{word}");
    }
    let hint = "hint: write one palette index from 0 to 255, \
        as in `xterm(208)` or `on_xterm(208)`";
    assert!(message("xterm(256)").ends_with(hint));
}

#[test]
fn the_hex_token_of_earlier_versions_is_an_error_that_says_what_to_write() {
    let message = message("hex(#ff8800)");
    let expected = "removed style token `hex(#ff8800)` in paint! template\n\
        hint: write the colour as `#ff8800`, or as `on_#ff8800` for a background";
    assert_eq!(message, expected);
}
