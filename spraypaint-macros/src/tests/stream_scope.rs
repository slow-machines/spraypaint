//! `paint!(stderr, …)` and `styled!(stderr, …)` render inside a stderr
//! scope, so they use stderr's colour level; every other form renders for
//! stdout (ADR 0007).

use proc_macro2::TokenStream;
use quote::quote;

use crate::expand;

const TEMPLATE: &str = "{red.bold a} {x}";

/// Whether `expansion` opens a stderr scope.
fn opens_stderr_scope(expansion: &TokenStream) -> bool {
    let text = expansion.to_string();
    assert!(!text.contains("compile_error"), "did not expand: {text}");
    text.contains(":: spraypaint :: __private :: stderr_scope ()")
}

#[test]
fn paint_to_stderr_opens_a_stderr_scope() {
    let expansion = expand::paint(quote! { stderr, #TEMPLATE });
    assert!(opens_stderr_scope(&expansion));
}

#[test]
fn styled_for_stderr_opens_a_stderr_scope() {
    let expansion = expand::styled(quote! { stderr, #TEMPLATE });
    assert!(opens_stderr_scope(&expansion));
}

#[test]
fn stdout_forms_open_no_scope() {
    let stdout_forms = [
        expand::paint(quote! { #TEMPLATE }),
        expand::paint(quote! { inline, #TEMPLATE }),
        expand::styled(quote! { #TEMPLATE }),
    ];
    for expansion in stdout_forms {
        assert!(!opens_stderr_scope(&expansion));
    }
}

#[test]
fn styled_rejects_any_stream_but_stderr() {
    let text = expand::styled(quote! { stdout, #TEMPLATE }).to_string();
    assert!(text.contains("compile_error"), "expanded: {text}");
    assert!(text.contains("unknown styled! stream `stdout`"), "{text}");
}

#[test]
fn styled_needs_a_comma_after_the_stream() {
    let text = expand::styled(quote! { stderr #TEMPLATE }).to_string();
    assert!(text.contains("compile_error"), "expanded: {text}");
}
