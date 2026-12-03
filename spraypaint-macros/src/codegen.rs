//! Code generator: turns a parsed template into expressions, and the
//! expressions into the body of a macro expansion.
//!
//! Generated code names the `spraypaint` crate only through
//! `::spraypaint::__private` (ADR 0008). Each concern has its own file:
//!
//! - this file: the `Display` expressions for a template, in output order.
//! - `runs`: a span flattened into runs, each with one merged style.
//! - `interpolation`: the expression for an interpolation.
//! - `style`: the method calls for a span's style tokens.
//! - `destination`: writing the expressions to stdout, stderr or a `String`.

pub(crate) mod destination;
mod interpolation;
mod runs;
mod style;

#[cfg(test)]
mod tests;

use proc_macro2::TokenStream;
use quote::quote;

use crate::parser::Node;

/// The `Display` expressions that render `nodes`, in output order.
///
/// Text and interpolations outside every span are one expression each. A
/// span becomes sibling runs: nothing is collected into a `String`, so each
/// expression is written straight to the destination.
pub(crate) fn exprs(nodes: &[Node]) -> Vec<TokenStream> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Text(text) => out.push(quote! { #text }),
            Node::Interpolation(interpolation) => out.push(interpolation::expr(interpolation)),
            Node::Span(span) => runs::span(span, None, &mut out),
        }
    }
    out
}
