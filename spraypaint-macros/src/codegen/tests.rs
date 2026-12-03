//! Code generator tests: what a tree, built by hand, is turned into.

mod destination;
mod interpolation;
mod nodes;
mod runs;
mod style;

use proc_macro2::TokenStream;

/// `stream` as text, for looking inside generated code.
fn text_of(stream: &TokenStream) -> String {
    stream.to_string()
}
