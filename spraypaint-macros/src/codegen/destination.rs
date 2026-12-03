//! Destinations: the code that writes a template's expressions to stdout,
//! to stderr or into a `String`, as the destination flags say.

use proc_macro2::TokenStream;
use quote::quote;

use crate::args::Flags;

/// The body of a `paint!` expansion that prints `exprs` as `flags` say:
/// to stderr, inside a stderr scope, with `stderr`; flushed and with no
/// newline with `inline`.
pub(crate) fn paint(flags: Flags, exprs: &[TokenStream]) -> TokenStream {
    let scope = flags.stderr.then(stderr_scope);
    let print = print_macro(flags);
    let end = line_end(flags);
    quote! {
        {
            #scope
            #( #print!("{}", #exprs); )*
            #end
        }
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

/// The path of the macro that prints one expression to the stream.
fn print_macro(flags: Flags) -> TokenStream {
    if flags.stderr {
        quote! { ::std::eprint }
    } else {
        quote! { ::std::print }
    }
}

/// The statement after the last expression: a newline, or with `inline` a
/// flush of the stream.
fn line_end(flags: Flags) -> TokenStream {
    match (flags.inline, flags.stderr) {
        (false, false) => quote! { ::std::println!(); },
        (false, true) => quote! { ::std::eprintln!(); },
        (true, false) => flush(&quote! { stdout }),
        (true, true) => flush(&quote! { stderr }),
    }
}

/// A statement that flushes `stream`, which is `stdout` or `stderr`.
fn flush(stream: &TokenStream) -> TokenStream {
    quote! { let _ = ::std::io::Write::flush(&mut ::std::io::#stream()); }
}
