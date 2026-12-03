//! Template parser: turns a template into a tree of plain text, spans and
//! interpolations.
//!
//! The parser knows nothing about token streams or macro expansion, so the
//! grammar is tested on the tree alone (`parser/tests`). Each part of the
//! grammar has its own file:
//!
//! - `scan`: brace groups, and whether a group is a span or an interpolation.
//! - `interpolation`: the expression and format spec of an interpolation.
//! - `style`: style specs and the style tokens they are made of.
//! - `color`: colour literal tokens.
//! - `tokens`: the table of named style tokens.

mod color;
mod cursor;
mod error;
mod interpolation;
mod scan;
mod style;
mod tokens;

#[cfg(test)]
mod tests;

pub(crate) use error::TemplateError;
pub(crate) use tokens::STYLE_TOKENS;

/// One node of a parsed template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Node {
    /// Plain text, written out as it is.
    Text(String),
    /// `{style text}`: content that carries style tokens.
    Span(SpanNode),
    /// `{expr}`: a value formatted into the output.
    Interpolation(Interpolation),
}

/// A span: its style tokens in the order written, and what it contains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpanNode {
    pub(crate) styles: Vec<StyleToken>,
    pub(crate) content: Vec<Node>,
}

/// An interpolation: the source text of its Rust expression and, for
/// `{expr:spec}`, the format spec written after the colon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Interpolation {
    pub(crate) expr: String,
    /// `None` for `{expr}`; `{expr:}` has the empty spec.
    pub(crate) spec: Option<String>,
}

/// One style token of a span, checked and decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StyleToken {
    /// A token from the style token table, such as `red` or `bold`.
    Named(&'static str),
    /// `rgb(r,g,b)`.
    Rgb(u8, u8, u8),
    /// `hex(#rrggbb)`, as `0xRRGGBB`.
    Hex(u32),
}

/// The tree of `template`, or the first error in it.
pub(crate) fn parse_template(template: &str) -> Result<Vec<Node>, TemplateError> {
    scan::sequence(&mut cursor::Cursor::new(template), false)
}
