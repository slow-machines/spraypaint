//! Spans inside spans, and interpolations inside spans.

use super::{interp, parse, span, text};

#[test]
fn a_span_may_contain_a_span() {
    let inner = span("bold.underline", vec![text("spraypaint")]);
    let outer = span("blue", vec![text("Welcome to "), inner]);
    let nodes = parse("{blue Welcome to {bold.underline spraypaint}}");
    assert_eq!(nodes, [outer]);
}

#[test]
fn text_after_a_nested_span_belongs_to_the_outer_span() {
    let inner = span("bold", vec![text("b")]);
    let outer = span("blue", vec![text("a "), inner, text("!")]);
    assert_eq!(parse("{blue a {bold b}!}"), [outer]);
}

#[test]
fn spans_nest_to_any_depth() {
    let third = span("italic", vec![text("c")]);
    let second = span("bold", vec![text("b "), third]);
    let first = span("red", vec![text("a "), second]);
    assert_eq!(parse("{red a {bold b {italic c}}}"), [first]);
}

#[test]
fn a_span_may_contain_an_interpolation() {
    let outer = span("green.bold", vec![interp("name")]);
    let nodes = parse("Hello {green.bold {name}}!");
    assert_eq!(nodes, [text("Hello "), outer, text("!")]);
}

#[test]
fn sibling_spans_are_sibling_nodes() {
    let red = span("red", vec![text("a")]);
    let blue = span("blue", vec![text("b")]);
    assert_eq!(parse("{red a}{blue b}"), [red, blue]);
}
