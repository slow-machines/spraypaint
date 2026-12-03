//! One expression per top-level node.

use quote::quote;

use super::text_of;
use crate::codegen::exprs;
use crate::parser::{Interpolation, Node, SpanNode, StyleToken};

fn text(text: &str) -> Node {
    Node::Text(text.to_owned())
}

fn interp(expr: &str) -> Node {
    let (expr, spec) = (expr.to_owned(), None);
    Node::Interpolation(Interpolation { expr, spec })
}

fn bold(content: Vec<Node>) -> Node {
    let styles = vec![StyleToken::Named("bold")];
    Node::Span(SpanNode { styles, content })
}

#[test]
fn there_is_one_expression_per_node() {
    let nodes = [text("a"), interp("x"), bold(vec![text("b")])];
    assert_eq!(exprs(&nodes).len(), 3);
    assert!(exprs(&[]).is_empty());
}

#[test]
fn text_becomes_a_string_literal() {
    let generated = exprs(&[text("plain {text}")]);
    assert_eq!(text_of(&generated[0]), text_of(&quote! { "plain {text}" }));
}

#[test]
fn a_span_writes_its_content_then_applies_its_styles() {
    let generated = text_of(&exprs(&[bold(vec![text("b")])])[0]);
    assert!(generated.contains("let mut __inner"), "{generated}");
    assert!(
        generated.contains(r#"(__inner , "{}" , "b")"#),
        "{generated}"
    );
    assert!(generated.ends_with("__inner . bold () }"), "{generated}");
}

#[test]
fn a_span_reaches_colorize_through_private() {
    let generated = text_of(&exprs(&[bold(vec![])])[0]);
    let import = "use :: spraypaint :: __private :: Colorize as _ ;";
    assert!(generated.contains(import), "{generated}");
}

#[test]
fn a_nested_span_is_generated_inside_its_parent() {
    let nested = bold(vec![text("a"), bold(vec![interp("x")])]);
    let generated = text_of(&exprs(&[nested])[0]);
    assert_eq!(generated.matches("let mut __inner").count(), 2);
    assert!(generated.contains(r#"format ! ("{}" , x)"#), "{generated}");
}
