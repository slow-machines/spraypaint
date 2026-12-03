//! Interpolations: `{expr}`.

use super::{interp, parse, text};

#[test]
fn a_group_that_is_not_a_span_is_an_interpolation() {
    assert_eq!(parse("{name}"), [interp("name")]);
    let nodes = parse("v{version}!");
    assert_eq!(nodes, [text("v"), interp("version"), text("!")]);
}

#[test]
fn the_expression_is_any_text_up_to_the_closing_brace() {
    assert_eq!(parse("{a + b * 2}"), [interp("a + b * 2")]);
    assert_eq!(parse("{items.len()}"), [interp("items.len()")]);
}

#[test]
fn whitespace_around_the_expression_is_dropped() {
    assert_eq!(parse("{  name\t}"), [interp("name")]);
}

#[test]
fn braces_inside_the_expression_are_matched() {
    let block = "if ok { 1 } else { 2 }";
    assert_eq!(parse("{ if ok { 1 } else { 2 } }"), [interp(block)]);
    assert_eq!(parse("{{x}}"), [interp("{x}")]);
}

#[test]
fn an_empty_group_is_an_empty_interpolation() {
    assert_eq!(parse("{}"), [interp("")]);
    assert_eq!(parse("{ }"), [interp("")]);
}

#[test]
fn a_first_word_that_is_not_a_style_spec_makes_an_interpolation() {
    assert_eq!(parse("{blod x}"), [interp("blod x")]);
    assert_eq!(parse("{red.blod x}"), [interp("red.blod x")]);
    assert_eq!(parse("{red. x}"), [interp("red. x")]);
    assert_eq!(parse("{Red x}"), [interp("Red x")]);
}

#[test]
fn a_group_that_starts_with_whitespace_is_an_interpolation() {
    assert_eq!(parse("{ red x}"), [interp("red x")]);
}

#[test]
fn parentheses_keep_a_style_token_name_an_expression() {
    assert_eq!(parse("{(red + 1)}"), [interp("(red + 1)")]);
}
