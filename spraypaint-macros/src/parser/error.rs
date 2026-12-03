//! The error a template is rejected with.
//!
//! A proc macro on stable Rust cannot point inside a string literal
//! (`proc_macro::Literal::subspan` is unstable), so the compile error spans
//! the whole template and the message says where in it the mistake is.

use proc_macro2::Span;

/// What is wrong with a template, in words for the person who wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TemplateError {
    message: String,
    /// Where the offending token starts, in bytes. Until the parser places
    /// the error it may be relative to the part being parsed.
    offset: Option<usize>,
}

impl TemplateError {
    pub(super) fn new(message: impl Into<String>) -> Self {
        let message = message.into();
        let offset = None;
        TemplateError { message, offset }
    }

    /// A group, span or interpolation, with no `}` to close it.
    pub(super) fn unclosed() -> Self {
        Self::new(
            "unclosed `{` in paint! template\n\
             hint: write `{{` for a literal `{`",
        )
    }

    /// A `}` outside every group that is not half of a `}}`.
    pub(super) fn unmatched() -> Self {
        Self::new(
            "unmatched `}` in paint! template\n\
             hint: write `}}` for a literal `}`",
        )
    }

    /// A span with the style spec `spec` and no content.
    pub(super) fn empty_span(spec: &str) -> Self {
        Self::new(format!(
            "empty span `{{{spec} }}` in paint! template\n\
             hint: a span needs content, as in `{{{spec} text}}`; \
             `{{{spec}}}` interpolates the variable `{spec}`"
        ))
    }

    /// This error at `offset`, unless it already has a place.
    pub(super) fn at(mut self, offset: usize) -> Self {
        self.offset = self.offset.or(Some(offset));
        self
    }

    /// This error, whose place was relative to a part of the template, now
    /// relative to what that part is in: the part starts at `base`.
    pub(super) fn within(mut self, base: usize) -> Self {
        self.offset = Some(base + self.offset.unwrap_or(0));
        self
    }

    /// This error with its place in `template` written at the end of the
    /// first line of the message, as a column counted in characters.
    pub(super) fn located(mut self, template: &str) -> Self {
        let before = self.offset.take().and_then(|end| template.get(..end));
        let Some(before) = before else { return self };
        let line = before.matches('\n').count() + 1;
        let column = before.chars().rev().take_while(|c| *c != '\n').count() + 1;
        let lines = if line > 1 {
            format!("line {line}, ")
        } else {
            String::new()
        };
        let headline_end = self.message.find('\n').unwrap_or(self.message.len());
        let place = format!(" at {lines}column {column}");
        self.message.insert_str(headline_end, &place);
        self
    }

    #[cfg(test)]
    pub(crate) fn message(&self) -> &str {
        &self.message
    }

    /// The compile error for a template whose string literal is at `span`.
    pub(crate) fn into_syn(self, span: Span) -> syn::Error {
        syn::Error::new(span, self.message)
    }
}
