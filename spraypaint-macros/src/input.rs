//! Parsing of the `paint!` and `styled!` argument lists.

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

/// The arguments of one `styled!` call: an optional `stderr,`, then the
/// template.
pub(crate) struct StyledInput {
    /// Whether the string is rendered for stderr.
    pub(crate) stderr: bool,
    pub(crate) template: String,
    pub(crate) template_span: Span,
}

impl Parse for StyledInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let stderr = input.peek(Ident);
        if stderr {
            parse_stderr(input)?;
        }
        let lit: LitStr = input.parse()?;
        Ok(StyledInput {
            stderr,
            template: lit.value(),
            template_span: lit.span(),
        })
    }
}

/// Parses the leading `stderr,` of `styled!`.
fn parse_stderr(input: ParseStream) -> syn::Result<()> {
    let ident: Ident = input.parse()?;
    let _: Token![,] = input.parse()?;
    if ident == "stderr" {
        return Ok(());
    }
    let message = format!("unknown styled! stream `{ident}`; expected `stderr`");
    Err(syn::Error::new(ident.span(), message))
}
