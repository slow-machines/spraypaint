//! Colour literal tokens: `hex(#rrggbb)` and `rgb(r,g,b)`.

use crate::parser::StyleToken;
use crate::parser::color::{hex_token, rgb_token};

fn hex(token: &str) -> Option<StyleToken> {
    hex_token(token).ok()
}

fn rgb(token: &str) -> Option<StyleToken> {
    rgb_token(token).ok()
}

#[test]
fn valid_hex_tokens_have_a_value() {
    let orange = Some(StyleToken::Hex(0xff_8800));
    assert_eq!(hex("hex(#ff8800)"), orange);
    assert_eq!(hex("hex(FF8800)"), orange);
    assert_eq!(hex("hex(#f80)"), orange);
    assert_eq!(hex("hex(000)"), Some(StyleToken::Hex(0)));
}

#[test]
fn invalid_hex_tokens_are_errors() {
    let bad = [
        "hex()",
        "hex(#)",
        "hex(#ff880)",
        "hex(#ff88001)",
        "hex(#zzzzzz)",
        "hex(+ff)",
        "hex(#ééé)",
        "hex(日本)",
        "hex(#ff8800",
        "hex(#fff)x",
    ];
    for token in bad {
        assert_eq!(hex(token), None, "{token}");
    }
}

#[test]
fn valid_rgb_tokens_have_three_channels() {
    assert_eq!(rgb("rgb(1,2,3)"), Some(StyleToken::Rgb(1, 2, 3)));
    assert_eq!(rgb("rgb(255,0,255)"), Some(StyleToken::Rgb(255, 0, 255)));
}

#[test]
fn invalid_rgb_tokens_are_errors() {
    let bad = ["rgb()", "rgb(1,2)", "rgb(1,2,3,4)", "rgb(256,0,0)"];
    for token in bad {
        assert_eq!(rgb(token), None, "{token}");
    }
    assert_eq!(rgb("rgb(a,b,c)"), None);
    assert_eq!(rgb("rgb(1,2,3"), None);
}

#[test]
fn an_invalid_literal_is_named_in_its_error() {
    let Err(error) = hex_token("hex(#12345)") else {
        panic!("accepted");
    };
    assert!(error.message().contains("`hex(#12345)`"));
    let Err(error) = rgb_token("rgb(256,0,0)") else {
        panic!("accepted");
    };
    assert!(error.message().contains("`rgb(256,0,0)`"));
}
