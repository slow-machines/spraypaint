//! The argument lists of `paint!` and `styled!`.

mod errors;

use proc_macro2::TokenStream;
use quote::quote;

use super::{Flags, PaintArgs, StyledArgs};

/// The flags and the template text of a `paint!` call.
fn paint(input: TokenStream) -> syn::Result<(Flags, String)> {
    let args: PaintArgs = syn::parse2(input)?;
    Ok((args.flags, args.template.value()))
}

/// Whether a `styled!` call renders for stderr.
fn styled(input: TokenStream) -> syn::Result<bool> {
    let args: StyledArgs = syn::parse2(input)?;
    Ok(args.stderr)
}

/// The flags with `stderr` and `inline` set as given.
fn flags(stderr: bool, inline: bool) -> Flags {
    Flags { stderr, inline }
}

#[test]
fn paint_takes_a_template_and_no_flags() {
    let (parsed, template) = paint(quote! { "a {red b}" }).expect("valid arguments");
    assert_eq!(parsed, flags(false, false));
    assert_eq!(template, "a {red b}");
}

#[test]
fn paint_takes_one_flag_before_the_template() {
    let inline = paint(quote! { inline, "a" }).expect("valid arguments");
    assert_eq!(inline.0, flags(false, true));
    let stderr = paint(quote! { stderr, "a" }).expect("valid arguments");
    assert_eq!(stderr.0, flags(true, false));
}

#[test]
fn paint_flags_combine_in_any_order() {
    let stderr_first = paint(quote! { stderr, inline, "a" }).expect("valid arguments");
    let inline_first = paint(quote! { inline, stderr, "a" }).expect("valid arguments");
    assert_eq!(stderr_first.0, flags(true, true));
    assert_eq!(inline_first, stderr_first);
}

#[test]
fn the_template_must_be_a_string_literal() {
    assert!(paint(quote! { 42 }).is_err());
    assert!(paint(quote! {}).is_err());
    assert!(paint(quote! { stderr, inline, }).is_err());
    assert!(styled(quote! { stderr, 42 }).is_err());
}

#[test]
fn styled_takes_a_template_and_an_optional_stderr() {
    assert_eq!(styled(quote! { "a" }).ok(), Some(false));
    assert_eq!(styled(quote! { stderr, "a" }).ok(), Some(true));
}
