//! Code generator: turns a parsed template into expressions, and the
//! expressions into the body of a macro expansion.
//!
//! Generated code names the `spraypaint` crate only through
//! `::spraypaint::__private` (ADR 0008). Each concern has its own file:
//!
//! - this file: one expression per node, and how a span wraps its content.
//! - `interpolation`: the expression for an interpolation.
//! - `style`: the method calls for a span's style tokens.
//! - `destination`: writing the expressions to stdout, stderr or a `String`.

pub(crate) mod destination;
mod interpolation;
mod style;

#[cfg(test)]
mod tests;

use proc_macro2::TokenStream;
use quote::quote;

use crate::parser::{Node, SpanNode};

/// One `Display` expression per node, in order.
pub(crate) fn exprs(nodes: &[Node]) -> Vec<TokenStream> {
    nodes.iter().map(expr).collect()
}

fn expr(node: &Node) -> TokenStream {
    match node {
        Node::Text(text) => quote! { #text },
        Node::Interpolation(interpolation) => interpolation::expr(interpolation),
        Node::Span(span) => span_expr(span),
    }
}

/// A span collects its content into a `String` and styles that.
fn span_expr(span: &SpanNode) -> TokenStream {
    let content = exprs(&span.content);
    let method_chain = style::method_chain(&span.styles);
    quote! {
        {
            use ::std::fmt::Write as _;
            use ::spraypaint::__private::Colorize as _;
            let mut __inner = ::std::string::String::new();
            #( ::std::write!(__inner, "{}", #content)
                .expect("fmt::Write to String is infallible"); )*
            __inner #method_chain
        }
    }
}
