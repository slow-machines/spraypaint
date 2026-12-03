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

    #[cfg(test)]
    pub(crate) fn message(&self) -> &str {
        &self.message
    }

    /// The compile error for a template whose string literal is at `span`.
    pub(crate) fn into_syn(self, span: Span) -> syn::Error {
        syn::Error::new(span, self.message)
    }
}
