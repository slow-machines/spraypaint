//! Spans: `{style text}`.

use super::{interp, parse, span, text};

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
fn one_space_after_the_spec_is_the_separator() {
    assert_eq!(parse("{red  x }"), [span("red", vec![text(" x ")])]);
}

#[test]
fn only_a_space_is_a_separator() {
    assert_eq!(parse("{red\tx}"), [span("red", vec![text("\tx")])]);
    assert_eq!(parse("{red\nx}"), [span("red", vec![text("\nx")])]);
}

#[test]
fn a_style_spec_alone_is_an_empty_span() {
    assert_eq!(parse("{red}"), [span("red", vec![])]);
    assert_eq!(parse("{red }"), [span("red", vec![])]);
    assert_eq!(parse("{red.bold}"), [span("red.bold", vec![])]);
}

#[test]
fn a_span_needs_no_space_before_a_nested_group() {
    assert_eq!(parse("{red{x}}"), [span("red", vec![interp("x")])]);
}

#[test]
fn a_span_left_open_ends_with_the_template() {
    assert_eq!(parse("{red text"), [span("red", vec![text("text")])]);
    assert_eq!(parse("{red"), [span("red", vec![])]);
}

#[test]
fn colour_literals_are_style_tokens() {
    let nodes = parse("{rgb(1,2,3).hex(#ff8800) x}");
    assert_eq!(nodes, [span("rgb(1,2,3).hex(#ff8800)", vec![text("x")])]);
}

#[test]
fn a_closing_brace_after_a_span_is_text() {
    let red = span("red", vec![text("a")]);
    assert_eq!(parse("{red a}}"), [red, text("}")]);
}
