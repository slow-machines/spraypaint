//! Style specs: the style tokens, joined by `.`, that open a span.

use super::{StyleToken, TemplateError, color, tokens};

/// The first word of a group: the text before the first whitespace or brace.
pub(super) fn leading_word(rest: &str) -> &str {
    let ends_word = |c: char| c.is_whitespace() || c == '{' || c == '}';
    let end = rest.find(ends_word).unwrap_or(rest.len());
    &rest[..end]
}

/// Whether `word` reads as a style spec, which makes its group a span.
///
/// A colour literal only has to start like one; [`parse_spec`] checks it.
pub(super) fn is_spec(word: &str) -> bool {
    word.split('.').all(is_token_shaped)
}

fn is_token_shaped(word: &str) -> bool {
    tokens::named(word).is_some() || word.starts_with("rgb(") || word.starts_with("hex(")
}

/// The style tokens of `spec`, in the order written.
pub(super) fn parse_spec(spec: &str) -> Result<Vec<StyleToken>, TemplateError> {
    let words = spec.split('.').map(str::trim).filter(|w| !w.is_empty());
    words.map(token).collect()
}

/// The style token `word` names, or an error when it names none.
fn token(word: &str) -> Result<StyleToken, TemplateError> {
    if let Some(name) = tokens::named(word) {
        return Ok(StyleToken::Named(name));
    }
    if word.starts_with("hex(") {
        return color::hex_token(word);
    }
    if word.starts_with("rgb(") {
        return color::rgb_token(word);
    }
    Err(unknown(word))
}

fn unknown(word: &str) -> TemplateError {
    TemplateError::new(format!(
        "unknown style `{word}` in paint! template\n\
         hint: valid colors are red, green, blue, yellow, magenta, cyan, white, black\n\
         hint: valid attributes are bold, dim, italic, underline, strikethrough, reverse"
    ))
}
