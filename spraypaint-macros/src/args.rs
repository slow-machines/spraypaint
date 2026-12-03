//! Macro arguments: the destination flags that come before the template in
//! a `paint!` or `styled!` call, and the template.

#[cfg(test)]
mod tests;

use syn::{
    Ident, LitStr, Token,
    parse::{Parse, ParseStream},
};

/// The destination flags of one call. They combine in any order, and each
/// is given at most once.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Flags {
    /// `stderr`: the output is for stderr, and is rendered at its colour
    /// level.
    pub(crate) stderr: bool,
    /// `inline`: no newline ends the output, and the stream is flushed.
    pub(crate) inline: bool,
}

/// A macro by name, and the flags it accepts.
struct Accepts {
    name: &'static str,
    flags: &'static [&'static str],
}

const PAINT: Accepts = Accepts {
    name: "paint!",
    flags: &["inline", "stderr"],
};

const STYLED: Accepts = Accepts {
    name: "styled!",
    flags: &["stderr"],
};

/// The arguments of one `paint!` call: its flags, then the template.
pub(crate) struct PaintArgs {
    pub(crate) flags: Flags,
    pub(crate) template: LitStr,
}

impl Parse for PaintArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let flags = parse_flags(input, &PAINT)?;
        let template = input.parse()?;
        no_trailing_arguments(input, "paint!")?;
        Ok(PaintArgs { flags, template })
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
        let stderr = parse_flags(input, &STYLED)?.stderr;
        let template = input.parse()?;
        no_trailing_arguments(input, "styled!")?;
        Ok(StyledArgs { stderr, template })
    }
}

/// Parses the leading `flag,` groups, each a flag that `accepts` allows and
/// that has not been given before.
fn parse_flags(input: ParseStream, accepts: &Accepts) -> syn::Result<Flags> {
    let mut given = Vec::new();
    while input.peek(Ident) {
        let ident: Ident = input.parse()?;
        let flag = checked(&ident, &given, accepts)?;
        let _: Token![,] = input.parse()?;
        given.push(flag);
    }
    let stderr = given.contains(&"stderr");
    let inline = given.contains(&"inline");
    Ok(Flags { stderr, inline })
}

/// The flag `ident` names, or an error that names it when the macro has no
/// such flag or it is in `given` already.
fn checked(ident: &Ident, given: &[&str], accepts: &Accepts) -> syn::Result<&'static str> {
    let name = accepts.name;
    let is_named = |flag: &&&str| ident == **flag;
    let Some(flag) = accepts.flags.iter().find(is_named) else {
        let expected = accepts.flags.join("` or `");
        let message = format!("unknown {name} flag `{ident}`; expected `{expected}`");
        return Err(syn::Error::new(ident.span(), message));
    };
    if given.contains(flag) {
        let message = format!("repeated {name} flag `{ident}`; a flag is given once");
        return Err(syn::Error::new(ident.span(), message));
    }
    Ok(flag)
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
