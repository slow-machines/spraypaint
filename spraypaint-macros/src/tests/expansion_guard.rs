//! Guard: `paint!` and `styled!` name the `spraypaint` crate only through
//! `::spraypaint::__private`, never through the public API (ADR 0008).
//!
//! The public surface can then change without breaking code the macros have
//! already generated in a downstream crate.

use proc_macro2::{TokenStream, TokenTree};
use quote::quote;

use crate::expand;

/// A template with a literal, an interpolation, nested spans and every kind
/// of style token, so each branch of the code generator runs.
const TEMPLATE: &str = "plain {red.bold a {on_blue b} {x}} {rgb(1,2,3) c} {hex(#ff8800) d} {x}";

/// Every expansion the two macros can produce for [`TEMPLATE`].
fn expansions() -> Vec<TokenStream> {
    vec![
        expand::paint(quote! { #TEMPLATE }),
        expand::paint(quote! { inline, #TEMPLATE }),
        expand::paint(quote! { stderr, #TEMPLATE }),
        expand::paint(quote! { stderr, inline, #TEMPLATE }),
        expand::paint(quote! { inline, stderr, #TEMPLATE }),
        expand::styled(quote! { #TEMPLATE }),
        expand::styled(quote! { stderr, #TEMPLATE }),
    ]
}

/// Appends the identifiers and punctuation of `stream` to `out`, descending
/// into groups. Literals become `<lit>` so template text cannot look like a
/// path.
fn flatten(stream: TokenStream, out: &mut Vec<String>) {
    for tree in stream {
        match tree {
            TokenTree::Group(group) => flatten(group.stream(), out),
            TokenTree::Literal(_) => out.push("<lit>".to_owned()),
            other => out.push(other.to_string()),
        }
    }
}

/// The path segment that follows each `spraypaint ::` in `stream`.
fn segments_after_crate(stream: TokenStream) -> Vec<String> {
    let mut tokens = Vec::new();
    flatten(stream, &mut tokens);
    let names_crate = |w: &&[String]| w[0] == "spraypaint" && w[1] == ":" && w[2] == ":";
    let segment = |w: &[String]| w[3].clone();
    tokens.windows(4).filter(names_crate).map(segment).collect()
}

#[test]
fn expansions_reach_the_crate_only_through_private() {
    for expansion in expansions() {
        let text = expansion.to_string();
        assert!(!text.contains("compile_error"), "did not expand: {text}");
        let segments = segments_after_crate(expansion);
        assert!(!segments.is_empty(), "no spraypaint path found in: {text}");
        assert!(
            segments.iter().all(|s| s == "__private"),
            "expansion uses a public spraypaint path: {text}"
        );
    }
}

#[test]
fn the_guard_sees_paths_inside_nested_groups() {
    let stream = quote! { { use ::spraypaint::Colorize as _; (::spraypaint::__private::X) } };
    assert_eq!(segments_after_crate(stream), ["Colorize", "__private"]);
}

#[test]
fn the_guard_ignores_template_text() {
    let stream = quote! { "::spraypaint::Colorize" };
    assert!(segments_after_crate(stream).is_empty());
}
