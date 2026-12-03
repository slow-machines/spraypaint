//! Parser tests: the template grammar, pinned on the tree the parser
//! produces. No macro is expanded here.

mod color;
mod diagnostics;
mod errors;
mod escapes;
mod format_specs;
mod interpolations;
mod nesting;
mod rule;
mod spans;
mod style;
mod suggest;
mod text;
mod tokens;

use super::{Interpolation, Node, SpanNode, parse_template};

/// The tree of `template`, which must parse.
fn parse(template: &str) -> Vec<Node> {
    match parse_template(template) {
        Ok(nodes) => nodes,
        Err(error) => panic!("`{template}` did not parse: {}", error.message()),
    }
}

/// The message of the error `template` is rejected with.
fn error(template: &str) -> String {
    match parse_template(template) {
        Ok(nodes) => panic!("`{template}` parsed: {nodes:?}"),
        Err(error) => error.message().to_owned(),
    }
}

/// A plain text node.
fn text(text: &str) -> Node {
    Node::Text(text.to_owned())
}

/// An interpolation of the expression `expr`.
fn interp(expr: &str) -> Node {
    let (expr, spec) = (expr.to_owned(), None);
    Node::Interpolation(Interpolation { expr, spec })
}

/// An interpolation of the expression `expr` with the format spec `spec`.
fn interp_spec(expr: &str, spec: &str) -> Node {
    let (expr, spec) = (expr.to_owned(), Some(spec.to_owned()));
    Node::Interpolation(Interpolation { expr, spec })
}

/// A span carrying the style spec `spec` around `content`.
fn span(spec: &str, content: Vec<Node>) -> Node {
    let styles = super::style::parse_spec(spec).expect("a valid style spec");
    Node::Span(SpanNode { styles, content })
}
