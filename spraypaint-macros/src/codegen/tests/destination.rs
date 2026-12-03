//! Where the generated expressions are written.

use proc_macro2::TokenStream;
use quote::quote;

use super::text_of;
use crate::args::PrintMode;
use crate::codegen::destination::{paint, styled};

fn exprs() -> Vec<TokenStream> {
    vec![quote! { "a" }, quote! { "b" }]
}

#[test]
fn paint_prints_each_expression_then_a_newline() {
    let generated = text_of(&paint(&PrintMode::Stdout, &exprs()));
    assert_eq!(generated.matches(":: std :: print !").count(), 2);
    assert!(
        generated.contains(":: std :: println ! () ;"),
        "{generated}"
    );
}

#[test]
fn inline_paint_flushes_and_ends_no_line() {
    let generated = text_of(&paint(&PrintMode::Inline, &exprs()));
    assert_eq!(generated.matches(":: std :: print !").count(), 2);
    assert!(!generated.contains("println"), "{generated}");
    assert!(generated.contains("stdout () . flush ()"), "{generated}");
}

#[test]
fn stderr_paint_prints_to_stderr_inside_a_stderr_scope() {
    let generated = text_of(&paint(&PrintMode::Stderr, &exprs()));
    assert_eq!(generated.matches(":: std :: eprint !").count(), 2);
    assert!(
        generated.contains(":: std :: eprintln ! () ;"),
        "{generated}"
    );
    assert!(generated.contains("__private :: stderr_scope ()"));
}

#[test]
fn styled_collects_the_expressions_into_a_string() {
    let generated = text_of(&styled(false, &exprs()));
    assert_eq!(generated.matches(":: std :: write ! (__buf").count(), 2);
    assert!(generated.ends_with("__buf }"), "{generated}");
    assert!(!generated.contains("stderr_scope"), "{generated}");
}

#[test]
fn styled_for_stderr_opens_a_stderr_scope_first() {
    let generated = text_of(&styled(true, &exprs()));
    let scope = generated.find("stderr_scope").expect("a stderr scope");
    let buffer = generated.find("let mut __buf").expect("a buffer");
    assert!(scope < buffer, "{generated}");
}
