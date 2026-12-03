//! Diagnostics: the mistakes that would otherwise reach the compiler as a
//! puzzling error about generated code, each reported in the template's own
//! terms.

use super::{TemplateError, style, suggest, tokens};

/// Rejects a group, whose text after the `{` is `rest`, that is empty or
/// starts with a reserved character.
pub(super) fn opening(rest: &str) -> Result<(), TemplateError> {
    match rest.trim_start().chars().next() {
        Some('}') => Err(empty_group()),
        Some(reserved @ ('@' | '$')) => Err(reserved_group(reserved)),
        _ => Ok(()),
    }
}

/// Rejects a group that was written as a span but has an unknown style
/// token: its first word is dotted identifiers followed by whitespace, and
/// its expression `expr` is not Rust. The error's place is relative to
/// `rest`, the group's text after the `{`.
pub(super) fn span_like(rest: &str, expr: &str) -> Result<(), TemplateError> {
    let word = style::leading_word(rest);
    let separated = rest[word.len()..].starts_with(char::is_whitespace);
    if !separated || !is_dotted_identifiers(word) || is_expression(expr) {
        return Ok(());
    }
    style::parse_spec(word).map(drop)
}

fn is_dotted_identifiers(word: &str) -> bool {
    let continues = |c: char| c.is_alphanumeric() || c == '_';
    let starts = |c: char| c.is_alphabetic() || c == '_';
    let is_identifier = |part: &str| part.starts_with(starts) && part.chars().all(continues);
    word.split('.').all(is_identifier)
}

fn is_expression(source: &str) -> bool {
    syn::parse_str::<syn::Expr>(source).is_ok()
}

/// `word` stands where a style token should and names none.
pub(super) fn unknown_token(word: &str) -> TemplateError {
    let suggestion = suggest::nearest(word)
        .map(|token| format!("hint: did you mean `{token}`?\n"))
        .unwrap_or_default();
    let families = families();
    TemplateError::new(format!(
        "unknown style token `{word}` in paint! template\n{suggestion}{families}"
    ))
}

/// Every family of style token, read from the style token table.
fn families() -> String {
    let colors: Vec<_> = tokens::base_colors().collect();
    let attributes: Vec<_> = tokens::attributes().collect();
    let (first, colors, attributes) = (colors[0], colors.join(", "), attributes.join(", "));
    format!(
        "hint: colours are {colors}, and each after `bright_`\n\
         hint: backgrounds are `on_` then a colour, as in `on_{first}`\n\
         hint: attributes are {attributes}\n\
         hint: colour literals are `#rgb`, `#rrggbb`, `rgb(r,g,b)` and `xterm(n)`, \
         and each after `on_`\n\
         hint: a group that is not a span must be a valid Rust expression"
    )
}

/// `{}`: what `format!` fills from its arguments, which a template has none
/// of.
fn empty_group() -> TemplateError {
    TemplateError::new(
        "empty group `{}` in paint! template\n\
         hint: there are no arguments after the template; write the expression \
         inside the braces, as in `{name}`, or `{{}}` for literal braces",
    )
}

/// A group starting with `reserved`, which is kept for later additions to
/// the grammar.
fn reserved_group(reserved: char) -> TemplateError {
    TemplateError::new(format!(
        "reserved character `{reserved}` at the start of a group in paint! template\n\
         hint: groups starting with `@` or `$` are reserved for later versions; \
         write `{{{{` for a literal `{{`"
    ))
}
