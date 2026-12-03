//! A tree becomes `Display` expressions in output order: text, values, and
//! the opening and closing of each run.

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

/// The expressions for `nodes`, each as text.
fn generated(nodes: &[Node]) -> Vec<String> {
    exprs(nodes).iter().map(text_of).collect()
}

#[test]
fn text_and_interpolations_outside_a_span_are_one_expression_each() {
    let generated = generated(&[text("plain {text}"), interp("x")]);
    assert_eq!(generated[0], text_of(&quote! { "plain {text}" }));
    assert_eq!(generated.len(), 2, "{generated:?}");
    assert!(exprs(&[]).is_empty());
}

#[test]
fn a_span_is_a_run_that_opens_and_closes_around_its_content() {
    let generated = generated(&[bold(vec![text("b")])]);
    let style = quote! { const { ::spraypaint::__private::Style::new().bold() } };
    let open = text_of(&quote! { ::spraypaint::__private::Open(#style) });
    let close = text_of(&quote! { ::spraypaint::__private::Close(#style) });
    assert_eq!(generated, [open, text_of(&quote! { "b" }), close]);
}

#[test]
fn an_empty_span_makes_no_run() {
    assert!(exprs(&[bold(vec![])]).is_empty());
}
