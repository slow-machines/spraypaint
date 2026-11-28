//! Parsing of the `paint!` argument list.

use proc_macro2::Span;
use syn::{
    Ident, LitStr, Token,
    parse::{Parse, ParseStream},
};

/// Where `paint!` writes, and whether it ends the line.
pub(crate) enum PrintMode {
    Stdout,
    Inline,
    Stderr,
}

/// The arguments of one `paint!` call: an optional mode, then the template.
pub(crate) struct PaintInput {
    pub(crate) mode: PrintMode,
    pub(crate) template: String,
    pub(crate) template_span: Span,
}

impl Parse for PaintInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mode = if input.peek(Ident) {
            parse_mode(input)?
        } else {
            PrintMode::Stdout
        };
        let lit: LitStr = input.parse()?;
        Ok(PaintInput {
            mode,
            template: lit.value(),
            template_span: lit.span(),
        })
    }
}

/// Parses the leading `inline,` or `stderr,`.
fn parse_mode(input: ParseStream) -> syn::Result<PrintMode> {
    let ident: Ident = input.parse()?;
    let _: Token![,] = input.parse()?;
    match ident.to_string().as_str() {
        "inline" => Ok(PrintMode::Inline),
        "stderr" => Ok(PrintMode::Stderr),
        other => Err(syn::Error::new(
            ident.span(),
            format!("unknown paint! mode `{other}`; expected `inline` or `stderr`"),
        )),
    }
}
