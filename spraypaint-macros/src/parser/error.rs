//! The error a template is rejected with.

use proc_macro2::Span;

/// What is wrong with a template, in words for the person who wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TemplateError {
    message: String,
}

impl TemplateError {
    pub(super) fn new(message: impl Into<String>) -> Self {
        let message = message.into();
        TemplateError { message }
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

    #[cfg(test)]
    pub(crate) fn message(&self) -> &str {
        &self.message
    }

    /// The compile error for a template whose string literal is at `span`.
    pub(crate) fn into_syn(self, span: Span) -> syn::Error {
        syn::Error::new(span, self.message)
    }
}
