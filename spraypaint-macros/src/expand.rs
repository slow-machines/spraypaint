//! Expansion of `paint!` and `styled!`, on `proc_macro2` token streams so the
//! unit tests can inspect what the macros generate.

use proc_macro2::TokenStream;
use quote::quote;

use crate::codegen::parts_to_exprs;
use crate::input::{PaintInput, PrintMode, StyledInput};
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
    let input: StyledInput = syn::parse2(input)?;
    let parts = parse_template(&input.template, input.template_span)?;
    let exprs = parts_to_exprs(&parts);
    let scope = input.stderr.then(stderr_scope);
    Ok(quote! {
        {
            use ::std::fmt::Write as _;
            #scope
            let mut __buf = ::std::string::String::new();
            #( ::std::write!(__buf, "{}", #exprs)
                .expect("fmt::Write to String is infallible"); )*
            __buf
        }
    })
}

/// A statement that makes the rest of its block render at stderr's colour
/// level: it holds a stderr scope until the block ends.
fn stderr_scope() -> TokenStream {
    quote! { let __spraypaint_scope = ::spraypaint::__private::stderr_scope(); }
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
    let scope = stderr_scope();
    quote! {
        {
            #scope
            #( ::std::eprint!("{}", #exprs); )*
            ::std::eprintln!();
        }
    }
}
