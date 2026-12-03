//! Template parser: turns a template into a tree of plain text, spans and
//! interpolations.
//!
//! The parser knows nothing about token streams or macro expansion, so the
//! grammar is tested on the tree alone (`parser/tests`). Its one question to
//! `syn` is whether a group that reads like a span is a Rust expression
//! (`diagnose`). Each part of the grammar has its own file:
//!
//! - `scan`: brace groups, and whether a group is a span or an interpolation.
//! - `interpolation`: the expression and format spec of an interpolation.
//! - `style`: style specs and the style tokens they are made of.
//! - `color`: colour literal tokens, such as `#ff8800` and `on_rgb(1,2,3)`.
//! - `tokens`: the table of named style tokens.
//! - `diagnose`: mistakes that get an error of their own, such as an unknown
//!   style token; `suggest` finds the nearest valid one.
//! - `error`: the error itself, and where in the template it is.

mod color;
mod cursor;
mod diagnose;
mod error;
mod interpolation;
mod scan;
mod style;
mod suggest;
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
    /// `rgb(r,g,b)`: a foreground.
    Rgb(u8, u8, u8),
    /// `on_rgb(r,g,b)`: a background.
    OnRgb(u8, u8, u8),
    /// `#rgb` or `#rrggbb`: a foreground, as `0xRRGGBB`.
    Hex(u32),
    /// `on_#rgb` or `on_#rrggbb`: a background, as `0xRRGGBB`.
    OnHex(u32),
    /// `xterm(n)`: a foreground from the 256-colour palette.
    Xterm(u8),
    /// `on_xterm(n)`: a background from the 256-colour palette.
    OnXterm(u8),
}

/// The tree of `template`, or the first error in it, with its column.
pub(crate) fn parse_template(template: &str) -> Result<Vec<Node>, TemplateError> {
    let nodes = scan::sequence(&mut cursor::Cursor::new(template), false);
    nodes.map_err(|error| error.located(template))
}
