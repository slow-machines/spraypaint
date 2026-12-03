//! The span-or-interpolation rule: a group is a span only when its first
//! word is a style spec followed by whitespace and content.

use super::{interp, parse, span, text};

#[test]
fn a_style_spec_then_whitespace_then_content_is_a_span() {
    assert_eq!(parse("{red text}"), [span("red", vec![text("text")])]);
}

#[test]
fn a_style_spec_alone_is_an_interpolation() {
    assert_eq!(parse("{red}"), [interp("red")]);
    assert_eq!(parse("{bold}"), [interp("bold")]);
    assert_eq!(parse("{red.bold}"), [interp("red.bold")]);
}

#[test]
fn a_style_spec_not_followed_by_whitespace_is_an_interpolation() {
    assert_eq!(parse("{red{x}}"), [interp("red{x}")]);
    assert_eq!(parse("{red+1}"), [interp("red+1")]);
}

#[test]
fn parentheses_force_an_interpolation() {
    assert_eq!(parse("{(red + 1)}"), [interp("(red + 1)")]);
    assert_eq!(parse("{(bold as u8)}"), [interp("(bold as u8)")]);
}

#[test]
fn without_parentheses_a_style_token_name_opens_a_span() {
    assert_eq!(parse("{red + 1}"), [span("red", vec![text("+ 1")])]);
}

#[test]
fn the_rule_holds_inside_a_span() {
    let outer = span("red", vec![text("a "), interp("bold")]);
    assert_eq!(parse("{red a {bold}}"), [outer]);
    let inner = span("bold", vec![text("b")]);
    assert_eq!(parse("{red {bold b}}"), [span("red", vec![inner])]);
}

#[test]
fn an_interpolation_is_enough_content_for_a_span() {
    assert_eq!(parse("{red {red}}"), [span("red", vec![interp("red")])]);
}
