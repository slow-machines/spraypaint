//! Macro arguments: what comes before the template in a `paint!` or
//! `styled!` call, and so where the output goes.

#[cfg(test)]
mod tests;

use syn::{
    Ident, LitStr, Token,
    parse::{Parse, ParseStream},
};

/// Where `paint!` writes, and whether it ends the line.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PrintMode {
    Stdout,
    Inline,
    Stderr,
}

/// The arguments of one `paint!` call: an optional mode, then the template.
pub(crate) struct PaintArgs {
    pub(crate) mode: PrintMode,
    pub(crate) template: LitStr,
}

impl Parse for PaintArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mode = if input.peek(Ident) {
            parse_mode(input)?
        } else {
            PrintMode::Stdout
        };
        let template = input.parse()?;
        no_trailing_arguments(input, "paint!")?;
        Ok(PaintArgs { mode, template })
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
pub(crate) struct StyledArgs {
    /// Whether the string is rendered for stderr.
    pub(crate) stderr: bool,
    pub(crate) template: LitStr,
}

impl Parse for StyledArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let stderr = input.peek(Ident);
        if stderr {
            parse_stderr(input)?;
        }
        let template = input.parse()?;
        no_trailing_arguments(input, "styled!")?;
        Ok(StyledArgs { stderr, template })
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

/// Rejects anything after the template of the macro `name`: a template
/// takes its values inline, not from trailing arguments as `format!` does.
fn no_trailing_arguments(input: ParseStream, name: &str) -> syn::Result<()> {
    let rest: proc_macro2::TokenStream = input.parse()?;
    if rest.is_empty() {
        return Ok(());
    }
    let message = format!(
        "{name} takes no arguments after the template, found `{rest}`\n\
         hint: write each expression inside its braces, as in `{{name}}`; \
         `{{}}` filled from an argument list is not supported"
    );
    Err(syn::Error::new_spanned(rest, message))
}
