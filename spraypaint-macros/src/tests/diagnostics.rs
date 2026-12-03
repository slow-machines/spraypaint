//! Template diagnostics as compile errors: what `paint!` and `styled!`
//! expand to for each mistake.

use proc_macro2::TokenStream;
use quote::quote;

use crate::expand;

/// The text of `expansion`, which must be a `compile_error!`.
fn message(expansion: &TokenStream) -> String {
    let text = expansion.to_string();
    assert!(text.contains("compile_error"), "no compile error: {text}");
    text
}

#[test]
fn an_unknown_style_token_is_a_compile_error_not_a_rust_parse_error() {
    let text = message(&expand::paint(quote! { "{blod x}" }));
    let headline = "unknown style token `blod` in paint! template at column 2";
    assert!(text.contains(headline), "{text}");
    assert!(text.contains("hint: did you mean `bold`?"), "{text}");
    assert!(!text.contains("__buf"), "{text}");
}

#[test]
fn an_empty_group_is_a_compile_error() {
    let text = message(&expand::styled(quote! { "a {} b" }));
    let headline = "empty group `{}` in paint! template at column 3";
    assert!(text.contains(headline), "{text}");
}

#[test]
fn a_reserved_group_is_a_compile_error() {
    let text = message(&expand::styled(quote! { "{@warn x}" }));
    assert!(text.contains("reserved character `@` at the start of a group"));
    let text = message(&expand::paint(quote! { stderr, "{$x}" }));
    assert!(text.contains("reserved character `$` at the start of a group"));
}

#[test]
fn arguments_after_the_template_are_a_compile_error() {
    let text = message(&expand::paint(quote! { "{} {}", a, b }));
    let expected = "paint! takes no arguments after the template, found `, a , b`";
    assert!(text.contains(expected), "{text}");
    let hint = "hint: write each expression inside its braces, as in `{name}`";
    assert!(text.contains(hint), "{text}");
}

#[test]
fn styled_and_the_destination_flags_reject_trailing_arguments_too() {
    let text = message(&expand::styled(quote! { "{}", a }));
    assert!(text.contains("styled! takes no arguments after the template"));
    let text = message(&expand::paint(quote! { stderr, "x", 1 }));
    assert!(text.contains("paint! takes no arguments after the template"));
    let text = message(&expand::styled(quote! { stderr, "x" extra }));
    assert!(text.contains("found `extra`"), "{text}");
}

#[test]
fn a_template_alone_is_still_accepted() {
    let text = expand::paint(quote! { "plain {name}" }).to_string();
    assert!(!text.contains("compile_error"), "{text}");
}
