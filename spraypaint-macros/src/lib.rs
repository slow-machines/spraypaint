//! Procedural macros for the `spraypaint` crate.
//!
//! This crate is not intended to be used directly; import from `spraypaint` instead.

mod codegen;
mod expand;
#[cfg(test)]
mod expansion_guard;
mod hex;
mod input;
mod template;
mod tokens;

use proc_macro::TokenStream;
use quote::quote;

/// Print styled text to stdout (with trailing newline by default).
///
/// ```text
/// paint!("template string")
/// paint!(inline, "template string")   // no trailing newline
/// paint!(stderr, "template string")   // stderr + newline
///
/// paint!("{red.bold Error:} something went wrong");
/// paint!("Hello {green.italic world}!");
/// paint!("{blue Welcome to {bold.underline spraypaint}}");
///
/// let name = "world";
/// paint!("Hello {green.bold {name}}!");
/// ```
#[proc_macro]
pub fn paint(input: TokenStream) -> TokenStream {
    expand::paint(input.into()).into()
}

/// Return an owned `String` with ANSI styling applied (does not print).
///
/// ```rust,ignore
/// let msg = styled!("{red.bold Error:} something went wrong");
/// eprintln!("{msg}");
/// ```
#[proc_macro]
pub fn styled(input: TokenStream) -> TokenStream {
    expand::styled(input.into()).into()
}

/// Expands to an array of every style token a template accepts.
///
/// Not public API. It exists so the `spraypaint` test suite can compare this
/// crate's list with the library's style token table.
#[doc(hidden)]
#[proc_macro]
pub fn __style_tokens(_input: TokenStream) -> TokenStream {
    let tokens = tokens::STYLE_TOKENS;
    quote! { [ #( #tokens ),* ] }.into()
}
