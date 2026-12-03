//! Plain text outside any brace group.

use super::{parse, span, text};

#[test]
fn an_empty_template_has_no_nodes() {
    assert_eq!(parse(""), []);
}

#[test]
fn text_without_braces_is_one_text_node() {
    assert_eq!(parse("no styling here"), [text("no styling here")]);
}

#[test]
fn whitespace_and_newlines_are_kept() {
    assert_eq!(parse("  a\n\tb  "), [text("  a\n\tb  ")]);
}

#[test]
fn text_is_not_limited_to_ascii() {
    assert_eq!(parse("naïve 日本 ✓"), [text("naïve 日本 ✓")]);
}

#[test]
fn a_closing_brace_outside_a_group_is_text() {
    assert_eq!(parse("a } b"), [text("a } b")]);
    assert_eq!(parse("}"), [text("}")]);
}

#[test]
fn text_around_a_group_is_split_into_nodes() {
    let red = span("red", vec![text("b")]);
    assert_eq!(parse("a {red b} c"), [text("a "), red, text(" c")]);
}
