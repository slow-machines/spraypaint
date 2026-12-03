//! Style specs: the style tokens, joined by `.`, that open a span.
//!
//! Parentheses group: whitespace and dots inside them belong to the token,
//! as in `rgb(255, 136, 0)`.

use super::{StyleToken, TemplateError, color, tokens};

/// The first word of a group: the text before the first whitespace or brace.
/// Whitespace inside parentheses does not end the word, unless a parenthesis
/// is never closed.
pub(super) fn leading_word(rest: &str) -> &str {
    let ends_word = |c: char| c.is_whitespace() || c == '{' || c == '}';
    let plain_end = || rest.find(ends_word).unwrap_or(rest.len());
    &rest[..grouped_end(rest).unwrap_or_else(plain_end)]
}

/// Where the first word of `rest` ends when whitespace inside parentheses
/// is part of it, or `None` when a parenthesis is left open.
fn grouped_end(rest: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (index, c) in rest.char_indices() {
        match c {
            '{' | '}' => return (depth == 0).then_some(index),
            c if c.is_whitespace() && depth == 0 => return Some(index),
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    (depth == 0).then_some(rest.len())
}

/// Where the dots that join the tokens of `spec` are. A dot inside
/// parentheses joins nothing.
fn dots(spec: &str) -> Vec<usize> {
    let (mut depth, mut dots) = (0usize, Vec::new());
    for (index, c) in spec.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            '.' if depth == 0 => dots.push(index),
            _ => {}
        }
    }
    dots
}

/// The words of `spec` between its dots, each with its offset in `spec`.
fn words(spec: &str) -> Vec<(usize, &str)> {
    let dots = dots(spec);
    let starts = std::iter::once(0).chain(dots.iter().map(|dot| dot + 1));
    let ends = dots.iter().copied().chain([spec.len()]);
    let word = |(start, end)| (start, &spec[start..end]);
    starts.zip(ends).map(word).collect()
}

/// Whether `word` reads as a style spec, which makes its group a span.
///
/// A colour literal only has to start like one; [`parse_spec`] checks it.
pub(super) fn is_spec(word: &str) -> bool {
    words(word)
        .into_iter()
        .all(|(_, word)| is_token_shaped(word))
}

fn is_token_shaped(word: &str) -> bool {
    tokens::named(word).is_some() || color::is_literal_shaped(word)
}

/// The style tokens of `spec`, in the order written.
pub(super) fn parse_spec(spec: &str) -> Result<Vec<StyleToken>, TemplateError> {
    let words = words(spec).into_iter().filter(|(_, w)| !w.is_empty());
    words.map(|(_, word)| token(word)).collect()
}

/// The style token `word` names, or an error when it names none.
fn token(word: &str) -> Result<StyleToken, TemplateError> {
    if let Some(name) = tokens::named(word) {
        return Ok(StyleToken::Named(name));
    }
    if color::is_literal_shaped(word) {
        return color::literal(word);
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
