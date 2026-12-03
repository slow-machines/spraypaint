//! The argument lists of `paint!` and `styled!`.

use proc_macro2::TokenStream;
use quote::quote;

use super::{PaintArgs, PrintMode, StyledArgs};

fn paint(input: TokenStream) -> syn::Result<PaintArgs> {
    syn::parse2(input)
}

fn styled(input: TokenStream) -> syn::Result<StyledArgs> {
    syn::parse2(input)
}

/// The message of the error `result` holds.
fn message<T>(result: syn::Result<T>) -> String {
    match result {
        Ok(_) => panic!("the arguments were accepted"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn paint_takes_a_template_and_prints_to_stdout() {
    let args = paint(quote! { "a {red b}" }).expect("valid arguments");
    assert_eq!(args.mode, PrintMode::Stdout);
    assert_eq!(args.template.value(), "a {red b}");
}

#[test]
fn paint_takes_a_mode_before_the_template() {
    let inline = paint(quote! { inline, "a" }).expect("valid arguments");
    assert_eq!(inline.mode, PrintMode::Inline);
    let stderr = paint(quote! { stderr, "a" }).expect("valid arguments");
    assert_eq!(stderr.mode, PrintMode::Stderr);
}

#[test]
fn paint_rejects_an_unknown_mode() {
    let message = message(paint(quote! { stdout, "a" }));
    let expected = "unknown paint! mode `stdout`; expected `inline` or `stderr`";
    assert_eq!(message, expected);
}

#[test]
fn paint_needs_a_comma_after_the_mode() {
    assert!(paint(quote! { inline "a" }).is_err());
}

#[test]
fn the_template_must_be_a_string_literal() {
    assert!(paint(quote! { 42 }).is_err());
    assert!(paint(quote! {}).is_err());
    assert!(styled(quote! { inline, 42 }).is_err());
}

#[test]
fn styled_takes_a_template_and_an_optional_stderr() {
    let plain = styled(quote! { "a" }).expect("valid arguments");
    assert!(!plain.stderr);
    let stderr = styled(quote! { stderr, "a" }).expect("valid arguments");
    assert!(stderr.stderr);
    assert_eq!(stderr.template.value(), "a");
}

#[test]
fn styled_rejects_any_stream_but_stderr() {
    let message = message(styled(quote! { inline, "a" }));
    assert_eq!(
        message,
        "unknown styled! stream `inline`; expected `stderr`"
    );
}
