//! Spans: `{style text}`.

use super::{parse, span, text};

#[test]
fn a_style_token_then_text_is_a_span() {
    assert_eq!(parse("{red Error:}"), [span("red", vec![text("Error:")])]);
}

#[test]
fn style_tokens_are_joined_by_dots() {
    let nodes = parse("{red.bold.on_white x}");
    assert_eq!(nodes, [span("red.bold.on_white", vec![text("x")])]);
}

#[test]
fn one_whitespace_character_after_the_spec_is_the_separator() {
    assert_eq!(parse("{red x}"), [span("red", vec![text("x")])]);
    assert_eq!(parse("{red\tx}"), [span("red", vec![text("x")])]);
    assert_eq!(parse("{red\nx}"), [span("red", vec![text("x")])]);
}

#[test]
fn whitespace_after_the_separator_is_content() {
    assert_eq!(parse("{red  x }"), [span("red", vec![text(" x ")])]);
    assert_eq!(parse("{red \tx}"), [span("red", vec![text("\tx")])]);
    assert_eq!(parse("{red\n  x}"), [span("red", vec![text("  x")])]);
}

#[test]
fn a_span_may_hold_nothing_but_whitespace() {
    assert_eq!(parse("{on_red  }"), [span("on_red", vec![text(" ")])]);
}

#[test]
fn colour_literals_are_style_tokens() {
    let nodes = parse("{rgb(1,2,3).#ff8800 x}");
    assert_eq!(nodes, [span("rgb(1,2,3).#ff8800", vec![text("x")])]);
    let nodes = parse("{on_rgb(1, 2, 3).xterm( 7 )  x}");
    assert_eq!(nodes, [span("on_rgb(1,2,3).xterm(7)", vec![text(" x")])]);
}

#[test]
fn text_follows_a_closed_span() {
    let red = span("red", vec![text("a")]);
    assert_eq!(parse("{red a} b"), [red, text(" b")]);
}
