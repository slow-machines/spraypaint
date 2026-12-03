//! Procedural macros for the `spraypaint` crate.
//!
//! This crate is an implementation detail of `spraypaint`. Do not depend on it
//! directly: use `spraypaint::paint!` and `spraypaint::styled!`, which the
//! `macros` feature of `spraypaint` (on by default) re-exports.
//!
//! # No semver promise for direct use
//!
//! The two crates share one version number and release together, and
//! `spraypaint` depends on this crate with an exact version requirement. What
//! this crate exports, and what its macros expand to, can change in any
//! release. Only the macros as re-exported by `spraypaint` are covered by
//! semantic versioning.
//!
//! # Known limitation
//!
//! The macros expand to `::spraypaint::…` paths. Renaming the dependency in
//! `Cargo.toml` (`paint = { package = "spraypaint", … }`) therefore breaks
//! them: the expansion cannot find the crate under its new name.

mod args;
mod codegen;
mod expand;
mod parser;
#[cfg(test)]
mod tests;

use proc_macro::TokenStream;
use quote::quote;

/// Print styled text to stdout (with trailing newline by default).
///
/// `paint!(stderr, …)` prints to stderr and renders at stderr's colour
/// level; the other forms render at stdout's.
///
/// ```text
/// paint!("template string")
/// paint!(inline, "template string")   // no trailing newline
/// paint!(stderr, "template string")   // stderr + newline
///
/// paint!("{red.bold Error:} something went wrong");
/// paint!("Hello {green.italic world}!");
/// paint!("{blue Welcome to {bold.underline spraypaint}}");
///
/// let name = "world";
/// paint!("Hello {green.bold {name}}!");
///
/// let ratio = 0.4267;
/// paint!("{name:>8}: {cyan {ratio:.2}}");
/// ```
///
/// # Template grammar
///
/// - A brace group is a span only when it starts with a style spec (style
///   tokens joined by `.`) followed by whitespace and content, as in
///   `{red.bold text}`. Every other group is an interpolation: `{name}`, and
///   also `{red}`, which is the variable `red`.
/// - Exactly one whitespace character separates the style spec from the
///   content; further whitespace is content. An empty span such as `{red }`
///   is a compile error.
/// - Parentheses force an interpolation: `{(red + 1)}`.
/// - `{expr:spec}` formats the value with a standard format spec, as in
///   `{count:>5}` and `{ratio:.2}`. The spec starts at the first colon that
///   is not part of `::` and is not inside parentheses, brackets, braces or
///   a string or character literal. An expression with a colon of its own
///   goes in parentheses: `{(|x: u8| x)(1):>3}`.
/// - `{{` and `}}` are literal braces. Inside a span a `}` always closes the
///   span, so a literal `}` is written outside it.
#[proc_macro]
pub fn paint(input: TokenStream) -> TokenStream {
    expand::paint(input.into()).into()
}

/// Return an owned `String` with ANSI styling applied (does not print).
///
/// The string is rendered at stdout's colour level. For text that will be
/// written to stderr, `styled!(stderr, …)` renders at stderr's level.
///
/// ```rust,ignore
/// let msg = styled!("{red.bold Error:} something went wrong");
/// println!("{msg}");
///
/// let warning = styled!(stderr, "{yellow.bold Warning:} disk almost full");
/// eprintln!("{warning}");
/// ```
#[proc_macro]
pub fn styled(input: TokenStream) -> TokenStream {
    expand::styled(input.into()).into()
}

/// Expands to an array of every style token a template accepts.
///
/// Not public API. It exists so the `spraypaint` test suite can compare this
/// crate's list with the library's style token table.
#[doc(hidden)]
#[proc_macro]
pub fn __style_tokens(_input: TokenStream) -> TokenStream {
    let tokens = parser::STYLE_TOKENS;
    quote! { [ #( #tokens ),* ] }.into()
}
