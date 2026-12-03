//! Expansion of `paint!` and `styled!`: arguments, then the parser, then
//! the code generator. It works on `proc_macro2` token streams so the unit
//! tests can inspect what the macros generate.

use proc_macro2::TokenStream;
use syn::LitStr;

use crate::args::{PaintArgs, StyledArgs};
use crate::codegen::{self, destination};
use crate::parser::parse_template;

/// The expansion of `paint!(input)`, or a `compile_error!` for bad input.
pub(crate) fn paint(input: TokenStream) -> TokenStream {
    try_paint(input).unwrap_or_else(syn::Error::into_compile_error)
}

/// The expansion of `styled!(input)`, or a `compile_error!` for bad input.
pub(crate) fn styled(input: TokenStream) -> TokenStream {
    try_styled(input).unwrap_or_else(syn::Error::into_compile_error)
}

fn try_paint(input: TokenStream) -> syn::Result<TokenStream> {
    let args: PaintArgs = syn::parse2(input)?;
    let exprs = template_exprs(&args.template)?;
    Ok(destination::paint(args.flags, &exprs))
}

fn try_styled(input: TokenStream) -> syn::Result<TokenStream> {
    let args: StyledArgs = syn::parse2(input)?;
    let exprs = template_exprs(&args.template)?;
    Ok(destination::styled(args.stderr, &exprs))
}

/// The expressions for the template in `literal`. A template the parser
/// rejects is an error on the whole literal.
fn template_exprs(literal: &LitStr) -> syn::Result<Vec<TokenStream>> {
    let parsed = parse_template(&literal.value());
    let nodes = parsed.map_err(|error| error.into_syn(literal.span()))?;
    Ok(codegen::exprs(&nodes))
}
