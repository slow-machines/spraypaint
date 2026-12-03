//! Every form with the `stderr` flag renders inside a stderr scope, so it
//! uses stderr's colour level; every other form renders for stdout
//! (ADR 0007).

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

/// The message of the `compile_error!` that `expansion` is.
fn compile_error(expansion: &TokenStream) -> String {
    let text = expansion.to_string();
    assert!(text.contains("compile_error"), "expanded: {text}");
    text
}

#[test]
fn paint_to_stderr_opens_a_stderr_scope() {
    let expansion = expand::paint(quote! { stderr, #TEMPLATE });
    assert!(opens_stderr_scope(&expansion));
}

#[test]
fn inline_paint_to_stderr_opens_a_stderr_scope_in_either_order() {
    let stderr_first = expand::paint(quote! { stderr, inline, #TEMPLATE });
    let inline_first = expand::paint(quote! { inline, stderr, #TEMPLATE });
    assert!(opens_stderr_scope(&stderr_first));
    assert_eq!(stderr_first.to_string(), inline_first.to_string());
    assert!(!stderr_first.to_string().contains("stdout"));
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
fn an_unknown_flag_is_a_compile_error_naming_it() {
    let text = compile_error(&expand::paint(quote! { stderr, stdout, #TEMPLATE }));
    assert!(text.contains("unknown paint! flag `stdout`"), "{text}");
    let text = compile_error(&expand::styled(quote! { inline, #TEMPLATE }));
    assert!(text.contains("unknown styled! flag `inline`"), "{text}");
}

#[test]
fn a_repeated_flag_is_a_compile_error_naming_it() {
    let text = compile_error(&expand::paint(quote! { inline, stderr, inline, #TEMPLATE }));
    assert!(text.contains("repeated paint! flag `inline`"), "{text}");
    let text = compile_error(&expand::styled(quote! { stderr, stderr, #TEMPLATE }));
    assert!(text.contains("repeated styled! flag `stderr`"), "{text}");
}

#[test]
fn a_flag_needs_a_comma_after_it() {
    compile_error(&expand::styled(quote! { stderr #TEMPLATE }));
    compile_error(&expand::paint(quote! { stderr, inline #TEMPLATE }));
}
