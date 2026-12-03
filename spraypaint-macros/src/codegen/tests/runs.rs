//! Nested spans flatten into sibling runs with merged styles (ADR 0006).

use quote::quote;

use super::text_of;
use crate::codegen::exprs;
use crate::parser::{Interpolation, Node, SpanNode, StyleToken};

const OPEN_BLUE: &str = "Open (const { NEW . blue () })";
const CLOSE_BLUE: &str = "Close (const { NEW . blue () })";

fn text(text: &str) -> Node {
    Node::Text(text.to_owned())
}

fn interp(expr: &str) -> Node {
    let expr = expr.to_owned();
    Node::Interpolation(Interpolation { expr, spec: None })
}

fn span(style: &'static str, content: Vec<Node>) -> Node {
    let styles = vec![StyleToken::Named(style)];
    Node::Span(SpanNode { styles, content })
}

/// The expressions for `nodes` as text, without the path to the run helpers
/// and with `NEW` for the empty style.
fn generated(nodes: &[Node]) -> Vec<String> {
    let shorten = |text: String| {
        let text = text.replace(":: spraypaint :: __private :: Style :: new ()", "NEW");
        text.replace(":: spraypaint :: __private :: ", "")
    };
    exprs(nodes).iter().map(text_of).map(shorten).collect()
}

#[test]
fn a_nested_span_becomes_a_sibling_run_with_the_merged_style() {
    let nested = span("blue", vec![text("a"), span("bold", vec![text("b")])]);
    let merged = "const { NEW . blue () . merge (NEW . bold ()) }";
    let expected = [
        OPEN_BLUE.to_owned(),
        text_of(&quote! { "a" }),
        CLOSE_BLUE.to_owned(),
        format!("Open ({merged})"),
        text_of(&quote! { "b" }),
        format!("Close ({merged})"),
    ];
    assert_eq!(generated(&[nested]), expected);
}

#[test]
fn the_outer_run_opens_again_after_a_nested_span() {
    let nested = span("blue", vec![span("bold", vec![text("b")]), text("!")]);
    let generated = generated(&[nested]);
    let tail = &generated[generated.len() - 3..];
    assert_eq!(tail[0], OPEN_BLUE);
    assert_eq!(tail[2], CLOSE_BLUE);
}

#[test]
fn styles_merge_through_every_level_and_a_span_without_text_makes_no_run() {
    let inner = span("underline", vec![text("c")]);
    let nested = span("blue", vec![span("bold", vec![inner])]);
    let style = "NEW . blue () . merge (NEW . bold ()) . merge (NEW . underline ())";
    let generated = generated(&[nested]);
    assert_eq!(generated[0], format!("Open (const {{ {style} }})"));
    assert_eq!(generated.len(), 3, "{generated:?}");
}

#[test]
fn the_run_style_is_emitted_again_after_an_interpolation() {
    let generated = generated(&[span("blue", vec![interp("x"), text("!")])]);
    assert_eq!(generated[0], OPEN_BLUE);
    assert!(generated[1].contains('x'), "{generated:?}");
    assert_eq!(generated[2], OPEN_BLUE);
    assert_eq!(generated.len(), 5, "{generated:?}");
}

#[test]
fn nothing_is_emitted_again_after_an_interpolation_outside_a_span() {
    let generated = generated(&[interp("x"), text("!")]);
    assert_eq!(generated.len(), 2, "{generated:?}");
}

#[test]
fn no_string_is_built_for_a_span() {
    let nested = span("blue", vec![text("a"), span("bold", vec![text("b")])]);
    let generated = generated(&[nested]).concat();
    assert!(!generated.contains("String"), "{generated}");
    assert!(!generated.contains("Colorize"), "{generated}");
}
