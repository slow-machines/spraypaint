//! Interpolations: the Rust expression inside `{expr}`.

use super::cursor::Cursor;
use super::{Interpolation, TemplateError};

/// Parses an interpolation whose `{` has been read, up to and including its
/// closing `}`.
pub(super) fn parse(cursor: &mut Cursor) -> Result<Interpolation, TemplateError> {
    let source = source(cursor)?;
    let expr = source.trim().to_owned();
    Ok(Interpolation { expr })
}

/// Reads the text between the braces, and the closing brace after it.
fn source<'a>(cursor: &mut Cursor<'a>) -> Result<&'a str, TemplateError> {
    let rest = cursor.rest();
    let len = closing_brace(rest).ok_or_else(unclosed)?;
    cursor.skip(len + 1);
    Ok(&rest[..len])
}

/// Where the `}` that closes the group is in `text`. Braces inside the
/// expression are matched, so a block expression stays whole.
fn closing_brace(text: &str) -> Option<usize> {
    let mut depth = 1usize;
    for (index, c) in text.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(index);
        }
    }
    None
}

fn unclosed() -> TemplateError {
    TemplateError::new("unclosed `{` in paint! template")
}
