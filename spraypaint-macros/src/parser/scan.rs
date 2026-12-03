//! Scanning: splits a template into text and brace groups, and decides
//! whether each group is a span or an interpolation.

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
            '}' if nested => break,
            '{' => sequence.push(group(cursor)?),
            c => sequence.text.push(c),
        }
    }
    Ok(sequence.finish())
}

/// Parses the group whose `{` has been read: a span when its first word is a
/// style spec, an interpolation otherwise.
fn group(cursor: &mut Cursor) -> Result<Node, TemplateError> {
    let word = style::leading_word(cursor.rest());
    if !style::is_spec(word) {
        return interpolation::parse(cursor).map(Node::Interpolation);
    }
    let styles = style::parse_spec(word)?;
    cursor.skip(word.len());
    cursor.eat(' ');
    let content = sequence(cursor, true)?;
    Ok(Node::Span(SpanNode { styles, content }))
}
