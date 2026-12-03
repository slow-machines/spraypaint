//! String and character literals inside an interpolated expression, which
//! the parser steps over whole: a brace or colon in one is not grammar.

/// The index just past the literal whose opening quote is at `quote`, or
/// `None` for a string literal that is never closed. A `'` that opens no
/// character literal is a lifetime, and only the quote is stepped over.
pub(super) fn end(text: &str, quote: usize) -> Option<usize> {
    let after = quote + 1;
    let body = &text[after..];
    if text[quote..].starts_with('\'') {
        return Some(after + char_len(body));
    }
    let len = match raw_hashes(&text[..quote]) {
        Some(hashes) => raw_len(body, hashes),
        None => escaped_len(body, '"'),
    };
    len.map(|len| after + len)
}

/// The number of `#` in the prefix of a raw string whose opening quote
/// follows `before`, or `None` when the string is not raw.
fn raw_hashes(before: &str) -> Option<usize> {
    let prefix = before.trim_end_matches('#');
    prefix.ends_with('r').then_some(before.len() - prefix.len())
}

/// The length of a raw string's body and its closing quote and `hashes`.
fn raw_len(body: &str, hashes: usize) -> Option<usize> {
    let close = format!("\"{}", "#".repeat(hashes));
    body.find(&close).map(|start| start + close.len())
}

/// The length of a literal's body and its closing `quote`, where a
/// backslash escapes the character after it.
fn escaped_len(body: &str, quote: char) -> Option<usize> {
    let mut chars = body.char_indices();
    while let Some((index, c)) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if c == quote {
            return Some(index + 1);
        }
    }
    None
}

/// The length of a character literal's body and closing quote, or 0 when
/// the `'` before `body` starts a lifetime.
fn char_len(body: &str) -> usize {
    let mut chars = body.chars();
    match (chars.next(), chars.next()) {
        (Some('\\'), _) => escaped_len(body, '\'').unwrap_or(0),
        (Some(c), Some('\'')) => c.len_utf8() + 1,
        _ => 0,
    }
}
