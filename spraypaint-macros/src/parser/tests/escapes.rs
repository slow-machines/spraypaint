//! Brace escapes: `{{` and `}}` are literal braces.

use super::{interp, parse, span, text};

#[test]
fn doubled_braces_are_literal_braces() {
    assert_eq!(parse("{{"), [text("{")]);
    assert_eq!(parse("}}"), [text("}")]);
    assert_eq!(parse("{{}}"), [text("{}")]);
}

#[test]
fn literal_braces_join_the_text_around_them() {
    assert_eq!(parse("a {{b}} c"), [text("a {b} c")]);
    assert_eq!(parse("fn main() {{ }}"), [text("fn main() { }")]);
}

#[test]
fn escaped_braces_never_open_a_group() {
    assert_eq!(parse("{{red x}}"), [text("{red x}")]);
    assert_eq!(parse("{{name}}"), [text("{name}")]);
}

#[test]
fn a_group_may_sit_between_literal_braces() {
    let nodes = parse("{{{name}}}");
    assert_eq!(nodes, [text("{"), interp("name"), text("}")]);
}

#[test]
fn an_opening_brace_is_escaped_inside_a_span_too() {
    assert_eq!(parse("{red {{x}"), [span("red", vec![text("{x")])]);
    assert_eq!(parse("{red a{{}"), [span("red", vec![text("a{")])]);
}

#[test]
fn inside_a_span_a_closing_brace_always_closes_it() {
    let red = span("red", vec![text("a")]);
    assert_eq!(parse("{red a}}}"), [red, text("}")]);
}

#[test]
fn nested_groups_close_with_adjacent_braces() {
    let inner = span("bold", vec![interp("name")]);
    let outer = span("red", vec![text("a "), inner]);
    assert_eq!(parse("{red a {bold {name}}}"), [outer]);
}
