//! Code generation: turns parsed template parts into expressions.

use proc_macro2::Span;
use quote::quote;

use crate::hex::{hex_token_value, invalid_hex_message};
use crate::template::Part;

pub(crate) fn parts_to_exprs(parts: &[Part]) -> Vec<proc_macro2::TokenStream> {
    parts.iter().map(part_to_expr).collect()
}

fn part_to_expr(part: &Part) -> proc_macro2::TokenStream {
    match part {
        Part::Literal(s) => {
            quote! { #s }
        }

        Part::Expr(e) => {
            let tokens: proc_macro2::TokenStream = match e.parse() {
                Ok(t) => t,
                Err(lex_err) => {
                    let msg =
                        format!("invalid expression `{e}` in paint!/styled! template: {lex_err}");
                    return quote! { { compile_error!(#msg); "" } };
                }
            };
            quote! { &::std::format!("{}", #tokens) }
        }

        Part::Styled { styles, inner } => {
            let inner_exprs = parts_to_exprs(inner);
            let method_chain = build_method_chain(styles);

            quote! {
                {
                    use ::std::fmt::Write as _;
                    use ::spraypaint::__private::Colorize as _;
                    let mut __inner = ::std::string::String::new();
                    #( ::std::write!(__inner, "{}", #inner_exprs)
                        .expect("fmt::Write to String is infallible"); )*
                    __inner #method_chain
                }
            }
        }
    }
}

/// Produces `.red().bold().italic()` etc.
fn build_method_chain(styles: &[String]) -> proc_macro2::TokenStream {
    let calls = styles.iter().map(|style| style_call(style));
    quote! { #( #calls )* }
}

/// The method call for one style token.
fn style_call(style: &str) -> proc_macro2::TokenStream {
    if let Some(call) = rgb_call(style).or_else(|| hex_call(style)) {
        return call;
    }
    let ident = proc_macro2::Ident::new(style, Span::call_site());
    quote! { .#ident() }
}

/// `.rgb(r, g, b)` for an `rgb(r,g,b)` token with three `u8` channels.
fn rgb_call(style: &str) -> Option<proc_macro2::TokenStream> {
    let inner = style.strip_prefix("rgb(")?.strip_suffix(')')?;
    let channels = inner.split(',').map(|c| c.trim().parse::<u8>().ok());
    let channels: Vec<u8> = channels.collect::<Option<_>>()?;
    let [r, g, b] = channels[..] else {
        return None;
    };
    Some(quote! { .rgb(#r, #g, #b) })
}

/// `.hex(0xRRGGBB)` for a `hex(...)` token. The digits are parsed here, at
/// compile time, so the generated call takes a `u32` and cannot fail.
fn hex_call(style: &str) -> Option<proc_macro2::TokenStream> {
    Some(match hex_token_value(style)? {
        Some(value) => quote! { .hex(#value) },
        // Unreachable: `tokens::parse_style_spec` rejects these first.
        None => {
            let msg = invalid_hex_message(style);
            quote! { .hex({ compile_error!(#msg); 0u32 }) }
        }
    })
}
