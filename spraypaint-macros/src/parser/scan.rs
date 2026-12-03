//! Scanning: splits a template into text and brace groups, and decides
//! whether each group is a span or an interpolation.
//!
//! - `{{` is a literal `{` anywhere in text; `}}` is a literal `}` outside
//!   spans. Inside a span a `}` always closes the innermost span, which is
//!   what lets nested groups end in `}}`.
//! - A group is a span when its first word is a style spec followed by
//!   whitespace: exactly one whitespace character separates the spec from
//!   the content. Every other group is an interpolation.

use super::cursor::Cursor;
use super::{Node, SpanNode, TemplateError, interpolation, style};

/// The nodes of one sequence, with the text read since the last group.
#[derive(Default)]
struct Sequence {
    nodes: Vec<Node>,
    text: String,
}

impl Sequence {
    /// Adds `node` after the text read so far.
    fn push(&mut self, node: Node) {
        self.flush();
        self.nodes.push(node);
    }

    /// Moves the text read so far, if any, into a text node.
    fn flush(&mut self) {
        if !self.text.is_empty() {
            let text = std::mem::take(&mut self.text);
            self.nodes.push(Node::Text(text));
        }
    }

    fn finish(mut self) -> Vec<Node> {
        self.flush();
        self.nodes
    }
}

/// Parses nodes up to the end of the template or, inside a span (`nested`),
/// up to and including the `}` that closes it.
pub(super) fn sequence(cursor: &mut Cursor, nested: bool) -> Result<Vec<Node>, TemplateError> {
    let mut sequence = Sequence::default();
    while let Some(c) = cursor.bump() {
        match c {
            '{' if cursor.eat('{') => sequence.text.push('{'),
            '{' => sequence.push(group(cursor)?),
            '}' if nested => return Ok(sequence.finish()),
            '}' if cursor.eat('}') => sequence.text.push('}'),
            '}' => return Err(TemplateError::unmatched()),
            c => sequence.text.push(c),
        }
    }
    if nested {
        return Err(TemplateError::unclosed());
    }
    Ok(sequence.finish())
}

/// Parses the group whose `{` has been read.
fn group(cursor: &mut Cursor) -> Result<Node, TemplateError> {
    match span_spec(cursor.rest()) {
        Some(spec) => span(cursor, spec).map(Node::Span),
        None => interpolation::parse(cursor).map(Node::Interpolation),
    }
}

/// The style spec that opens the group starting at `rest`, when the group
/// is a span: its first word is a style spec and whitespace follows it.
fn span_spec(rest: &str) -> Option<&str> {
    let word = style::leading_word(rest);
    let separated = rest[word.len()..].starts_with(char::is_whitespace);
    (separated && style::is_spec(word)).then_some(word)
}

/// Parses the span that opens with `spec`: one separator, then content up
/// to the closing `}`.
fn span(cursor: &mut Cursor, spec: &str) -> Result<SpanNode, TemplateError> {
    let styles = style::parse_spec(spec)?;
    cursor.skip(spec.len());
    cursor.bump();
    let content = sequence(cursor, true)?;
    if content.is_empty() {
        return Err(TemplateError::empty_span(spec));
    }
    Ok(SpanNode { styles, content })
}
