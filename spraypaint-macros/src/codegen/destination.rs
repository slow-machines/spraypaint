//! Destinations: the code that writes a template's expressions to stdout,
//! to stderr or into a `String`.

use proc_macro2::TokenStream;
use quote::quote;

use crate::args::PrintMode;

/// The body of a `paint!` expansion that prints `exprs` as `mode` says.
pub(crate) fn paint(mode: &PrintMode, exprs: &[TokenStream]) -> TokenStream {
    match mode {
        PrintMode::Stdout => print_line(exprs),
        PrintMode::Inline => print_inline(exprs),
        PrintMode::Stderr => print_err_line(exprs),
    }
}

/// The body of a `styled!` expansion: `exprs` collected into a `String`,
/// rendered at stderr's colour level when `stderr` is set.
pub(crate) fn styled(stderr: bool, exprs: &[TokenStream]) -> TokenStream {
    let scope = stderr.then(stderr_scope);
    quote! {
        {
            use ::std::fmt::Write as _;
            #scope
            let mut __buf = ::std::string::String::new();
            #( ::std::write!(__buf, "{}", #exprs)
                .expect("fmt::Write to String is infallible"); )*
            __buf
        }
    }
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
