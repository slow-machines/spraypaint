//! Interpolations as formatted expressions.

use proc_macro2::TokenStream;
use quote::quote;

use crate::parser::Interpolation;

/// How an interpolation is formatted: one placeholder for a format string,
/// and the value that fills it.
pub(crate) struct Formatting {
    /// `{}`, or `{:spec}` when the interpolation has a format spec.
    pub(crate) placeholder: String,
    /// The interpolated expression, or a `compile_error!` standing in for it.
    pub(crate) value: TokenStream,
}

/// The placeholder and value for `interpolation`, to put in any format
/// string: `write!(out, #placeholder, #value)`.
pub(crate) fn formatting(interpolation: &Interpolation) -> Formatting {
    let source = &interpolation.expr;
    let value = match source.parse::<TokenStream>() {
        Ok(tokens) => tokens,
        Err(error) => does_not_lex(source, &error),
    };
    let placeholder = placeholder(interpolation.spec.as_deref());
    Formatting { placeholder, value }
}

/// `{}` with the format spec, when there is one, after a colon.
fn placeholder(spec: Option<&str>) -> String {
    match spec {
        Some(spec) => format!("{{:{spec}}}"),
        None => "{}".to_owned(),
    }
}

/// The expression that formats the interpolated value on its own.
pub(super) fn expr(interpolation: &Interpolation) -> TokenStream {
    let Formatting { placeholder, value } = formatting(interpolation);
    quote! { &::std::format!(#placeholder, #value) }
}

/// A `compile_error!` in place of an expression that is not Rust tokens.
fn does_not_lex(source: &str, error: &proc_macro2::LexError) -> TokenStream {
    let message = format!("invalid expression `{source}` in paint!/styled! template: {error}");
    quote! { { compile_error!(#message); "" } }
}
