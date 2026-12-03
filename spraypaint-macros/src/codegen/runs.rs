//! Runs: a span flattened into stretches of output that each carry one
//! merged style (ADR 0006).
//!
//! A span's own text and interpolations form runs in the span's style,
//! merged with the styles of the spans around it. A nested span ends the
//! current run and makes runs of its own, after which the outer run opens
//! again. Styles are merged as `Style` expressions inside a `const` block,
//! so whatever `style` generates for a style token is merged unseen and at
//! compile time.

use proc_macro2::TokenStream;
use quote::quote;

use super::{interpolation, style};
use crate::parser::{Interpolation, Node, SpanNode, StyleToken};

/// Appends the runs of `span` to `out`. `outer` is the merged style of the
/// spans around it, when there are any.
pub(super) fn span(span: &SpanNode, outer: Option<&TokenStream>, out: &mut Vec<TokenStream>) {
    let style = merged(outer, &span.styles);
    let is_open = false;
    let style = &style;
    let mut run = Run {
        style,
        is_open,
        out,
    };
    for node in &span.content {
        run.node(node);
    }
    run.close();
}

/// The `Style` expression for `tokens` laid over `outer`: colours in
/// `tokens` override, attributes accumulate.
fn merged(outer: Option<&TokenStream>, tokens: &[StyleToken]) -> TokenStream {
    let chain = style::method_chain(tokens);
    let own = quote! { ::spraypaint::__private::Style::new() #chain };
    match outer {
        Some(outer) => quote! { #outer.merge(#own) },
        None => own,
    }
}

/// The run being generated for one span: its style, whether it has been
/// opened, and the expressions generated so far.
struct Run<'a> {
    style: &'a TokenStream,
    is_open: bool,
    out: &'a mut Vec<TokenStream>,
}

impl Run<'_> {
    fn node(&mut self, node: &Node) {
        match node {
            Node::Text(text) => self.push(quote! { #text }),
            Node::Interpolation(interpolation) => self.interpolation(interpolation),
            Node::Span(child) => self.child(child),
        }
    }

    /// Adds `expr` to the run, opening the run first when it is closed.
    fn push(&mut self, expr: TokenStream) {
        if !self.is_open {
            self.out.push(self.opening());
            self.is_open = true;
        }
        self.out.push(expr);
    }

    /// The value, then the run's style again: the value may have been
    /// styled itself and ended with a reset.
    fn interpolation(&mut self, interpolation: &Interpolation) {
        self.push(interpolation::expr(interpolation));
        self.out.push(self.opening());
    }

    /// A nested span ends this run and makes sibling runs of its own.
    fn child(&mut self, child: &SpanNode) {
        self.close();
        span(child, Some(self.style), self.out);
    }

    fn close(&mut self) {
        if self.is_open {
            let style = self.style;
            let closing = quote! { ::spraypaint::__private::Close(const { #style }) };
            self.out.push(closing);
            self.is_open = false;
        }
    }

    fn opening(&self) -> TokenStream {
        let style = self.style;
        quote! { ::spraypaint::__private::Open(const { #style }) }
    }
}
