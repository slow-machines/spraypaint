//! Interpolations as formatted expressions.

use proc_macro2::TokenStream;
use quote::quote;

use crate::parser::Interpolation;

/// The expression that formats the interpolated value.
pub(super) fn expr(interpolation: &Interpolation) -> TokenStream {
    let source = &interpolation.expr;
    match source.parse::<TokenStream>() {
        Ok(tokens) => quote! { &::std::format!("{}", #tokens) },
        Err(error) => does_not_lex(source, &error),
    }
}

/// A `compile_error!` in place of an expression that is not Rust tokens.
fn does_not_lex(source: &str, error: &proc_macro2::LexError) -> TokenStream {
    let message = format!("invalid expression `{source}` in paint!/styled! template: {error}");
    quote! { { compile_error!(#message); "" } }
}
