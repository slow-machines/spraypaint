//! Expansion of `paint!` and `styled!`, on `proc_macro2` token streams so the
//! unit tests can inspect what the macros generate.

use proc_macro2::TokenStream;
use quote::quote;
use syn::LitStr;

use crate::codegen::parts_to_exprs;
use crate::input::{PaintInput, PrintMode};
use crate::template::parse_template;

/// The expansion of `paint!(input)`, or a `compile_error!` for bad input.
pub(crate) fn paint(input: TokenStream) -> TokenStream {
    try_paint(input).unwrap_or_else(syn::Error::into_compile_error)
}

/// The expansion of `styled!(input)`, or a `compile_error!` for bad input.
pub(crate) fn styled(input: TokenStream) -> TokenStream {
    try_styled(input).unwrap_or_else(syn::Error::into_compile_error)
}

fn try_paint(input: TokenStream) -> syn::Result<TokenStream> {
    let input: PaintInput = syn::parse2(input)?;
    let parts = parse_template(&input.template, input.template_span)?;
    let exprs = parts_to_exprs(&parts);
    Ok(match input.mode {
        PrintMode::Stdout => print_line(&exprs),
        PrintMode::Inline => print_inline(&exprs),
        PrintMode::Stderr => print_err_line(&exprs),
    })
}

fn try_styled(input: TokenStream) -> syn::Result<TokenStream> {
    let lit: LitStr = syn::parse2(input)?;
    let parts = parse_template(&lit.value(), lit.span())?;
    let exprs = parts_to_exprs(&parts);
    Ok(quote! {
        {
            use ::std::fmt::Write as _;
            let mut __buf = ::std::string::String::new();
            #( ::std::write!(__buf, "{}", #exprs)
                .expect("fmt::Write to String is infallible"); )*
            __buf
        }
    })
}

fn print_line(exprs: &[TokenStream]) -> TokenStream {
    quote! {
        {
            use ::std::io::Write as _;
            #( ::std::print!("{}", #exprs); )*
            ::std::println!();
        }
    }
}

fn print_inline(exprs: &[TokenStream]) -> TokenStream {
    quote! {
        {
            use ::std::io::Write as _;
            #( ::std::print!("{}", #exprs); )*
            let _ = ::std::io::stdout().flush();
        }
    }
}

fn print_err_line(exprs: &[TokenStream]) -> TokenStream {
    quote! {
        {
            #( ::std::eprint!("{}", #exprs); )*
            ::std::eprintln!();
        }
    }
}
