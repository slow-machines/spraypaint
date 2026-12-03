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
    assert_eq!(parse("{ {x} }"), [interp("{x}")]);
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
fn a_brace_inside_a_string_literal_does_not_close_the_group() {
    assert_eq!(parse(r#"{f("}")}"#), [interp(r#"f("}")"#)]);
    assert_eq!(parse(r#"{f("{")} x"#), [interp(r#"f("{")"#), text(" x")]);
    assert_eq!(parse(r##"{r#"}"#}"##), [interp(r##"r#"}"#"##)]);
}

#[test]
fn a_brace_inside_a_character_literal_does_not_close_the_group() {
    assert_eq!(parse("{'}'}"), [interp("'}'")]);
    assert_eq!(parse("{'{'} x"), [interp("'{'"), text(" x")]);
}
