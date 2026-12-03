//! Style tokens as method calls on the span's content.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::parser::StyleToken;

/// The calls for `tokens` in order, as in `.red().bold()`.
pub(super) fn method_chain(tokens: &[StyleToken]) -> TokenStream {
    let calls = tokens.iter().map(call);
    quote! { #( #calls )* }
}

/// The method call for one style token. Colour literals were decoded by the
/// parser, so the generated call cannot fail.
fn call(token: &StyleToken) -> TokenStream {
    match *token {
        StyleToken::Named(name) => {
            let method = format_ident!("{name}");
            quote! { .#method() }
        }
        StyleToken::Rgb(r, g, b) => quote! { .rgb(#r, #g, #b) },
        StyleToken::OnRgb(r, g, b) => quote! { .on_rgb(#r, #g, #b) },
        StyleToken::Hex(value) => quote! { .hex(#value) },
        StyleToken::OnHex(value) => quote! { .on_hex(#value) },
        StyleToken::Xterm(index) => quote! { .xterm(#index) },
        StyleToken::OnXterm(index) => quote! { .on_xterm(#index) },
    }
}
