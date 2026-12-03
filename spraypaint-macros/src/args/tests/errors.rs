//! Flags the macros reject, and what the error says.

use quote::quote;

use super::{paint, styled};

/// The message of the error `result` holds.
fn message<T>(result: syn::Result<T>) -> String {
    match result {
        Ok(_) => panic!("the arguments were accepted"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn an_unknown_flag_is_an_error_that_names_it() {
    let expected = "unknown paint! flag `stdout`; expected `inline` or `stderr`";
    assert_eq!(message(paint(quote! { stdout, "a" })), expected);
    assert_eq!(message(paint(quote! { inline, stdout, "a" })), expected);
    let expected = "unknown styled! flag `inline`; expected `stderr`";
    assert_eq!(message(styled(quote! { inline, "a" })), expected);
}

#[test]
fn a_repeated_flag_is_an_error_that_names_it() {
    let expected = "repeated paint! flag `inline`; a flag is given once";
    assert_eq!(message(paint(quote! { inline, inline, "a" })), expected);
    assert_eq!(
        message(paint(quote! { inline, stderr, inline, "a" })),
        expected
    );
    let expected = "repeated styled! flag `stderr`; a flag is given once";
    assert_eq!(message(styled(quote! { stderr, stderr, "a" })), expected);
}

#[test]
fn a_flag_is_checked_before_its_comma() {
    let message = message(paint(quote! { stdout "a" }));
    assert!(
        message.contains("unknown paint! flag `stdout`"),
        "{message}"
    );
}

#[test]
fn a_flag_needs_a_comma_after_it() {
    assert!(paint(quote! { inline "a" }).is_err());
    assert!(paint(quote! { stderr, inline "a" }).is_err());
    assert!(styled(quote! { stderr "a" }).is_err());
}
