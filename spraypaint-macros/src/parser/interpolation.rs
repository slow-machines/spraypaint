//! Interpolations: the Rust expression inside `{expr}`, and the format spec
//! of `{expr:spec}`.
//!
//! The expression ends at the first top-level `:` that is not part of `::`,
//! or at the `}` that closes the group. A colon inside parentheses, brackets,
//! braces or a literal belongs to the expression, so an expression with a
//! colon of its own is written in parentheses: `{(|x: u8| x)(1)}`.

mod literal;

use super::cursor::Cursor;
use super::{Interpolation, TemplateError};

/// Parses an interpolation whose `{` has been read, up to and including its
/// closing `}`.
pub(super) fn parse(cursor: &mut Cursor) -> Result<Interpolation, TemplateError> {
    let rest = cursor.rest();
    let end = expr_end(rest).ok_or_else(TemplateError::unclosed)?;
    cursor.skip(end);
    let expr = rest[..end].trim().to_owned();
    let spec = spec(cursor)?;
    Ok(Interpolation { expr, spec })
}

/// Reads what follows the expression: the closing `}`, or a `:`, the format
/// spec and the closing `}`. The spec is kept exactly as written.
fn spec(cursor: &mut Cursor) -> Result<Option<String>, TemplateError> {
    if cursor.eat('}') {
        return Ok(None);
    }
    cursor.bump();
    let rest = cursor.rest();
    let len = rest.find('}').ok_or_else(TemplateError::unclosed)?;
    cursor.skip(len + 1);
    Ok(Some(rest[..len].to_owned()))
}

/// How deep inside the expression's own brackets the scan is.
#[derive(Default)]
struct Depth {
    braces: usize,
    others: usize,
}

impl Depth {
    /// Whether `c`, a `}` or a `:`, ends the expression here. A `}` ends it
    /// outside every brace; a `:` only outside every bracket of any kind.
    fn ends_at(&self, c: char) -> bool {
        self.braces == 0 && (c == '}' || self.others == 0)
    }

    /// Counts `c` when it opens or closes a bracket.
    fn track(&mut self, c: char) {
        match c {
            '{' => self.braces += 1,
            '}' => self.braces = self.braces.saturating_sub(1),
            '(' | '[' => self.others += 1,
            ')' | ']' => self.others = self.others.saturating_sub(1),
            _ => {}
        }
    }
}

/// Where the expression ends in `text`: the index of the `:` that starts
/// the format spec, or of the `}` that closes the group.
fn expr_end(text: &str) -> Option<usize> {
    let mut depth = Depth::default();
    let mut index = 0;
    while let Some(c) = text[index..].chars().next() {
        let path = text[index..].starts_with("::");
        index = match c {
            '"' | '\'' => literal::end(text, index)?,
            ':' if path => index + 2,
            ':' | '}' if depth.ends_at(c) => return Some(index),
            _ => index + c.len_utf8(),
        };
        depth.track(c);
    }
    None
}
