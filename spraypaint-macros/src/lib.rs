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

mod codegen;
mod expand;
#[cfg(test)]
mod expansion_guard;
mod hex;
mod input;
#[cfg(test)]
mod stream_scope;
mod template;
mod tokens;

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
/// ```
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
    let tokens = tokens::STYLE_TOKENS;
    quote! { [ #( #tokens ),* ] }.into()
}
