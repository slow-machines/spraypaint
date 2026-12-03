//! Where the generated expressions are written, for each combination of
//! destination flags.

use proc_macro2::TokenStream;
use quote::quote;

use super::text_of;
use crate::args::Flags;
use crate::codegen::destination::{paint, styled};

const STDERR_SCOPE: &str = "__private :: stderr_scope ()";

fn exprs() -> Vec<TokenStream> {
    vec![quote! { "a" }, quote! { "b" }]
}

/// The body of a `paint!` expansion with these flags, as text.
fn painted(stderr: bool, inline: bool) -> String {
    text_of(&paint(Flags { stderr, inline }, &exprs()))
}

#[test]
fn paint_prints_each_expression_then_a_newline() {
    let generated = painted(false, false);
    assert_eq!(generated.matches(":: std :: print !").count(), 2);
    assert!(generated.contains(":: std :: println ! ()"), "{generated}");
    assert!(!generated.contains("flush"), "{generated}");
    assert!(!generated.contains(STDERR_SCOPE), "{generated}");
}

#[test]
fn inline_paint_flushes_stdout_and_ends_no_line() {
    let generated = painted(false, true);
    assert_eq!(generated.matches(":: std :: print !").count(), 2);
    assert!(!generated.contains("println"), "{generated}");
    assert!(generated.contains("flush (& mut :: std :: io :: stdout ())"));
    assert!(!generated.contains(STDERR_SCOPE), "{generated}");
}

#[test]
fn stderr_paint_prints_to_stderr_inside_a_stderr_scope() {
    let generated = painted(true, false);
    assert_eq!(generated.matches(":: std :: eprint !").count(), 2);
    assert!(generated.contains(":: std :: eprintln ! ()"), "{generated}");
    assert!(!generated.contains("flush"), "{generated}");
    let scope = generated.find(STDERR_SCOPE).expect("a stderr scope");
    assert!(scope < generated.find("eprint").expect("a print"));
}

#[test]
fn inline_stderr_paint_flushes_stderr_and_ends_no_line() {
    let generated = painted(true, true);
    assert_eq!(generated.matches(":: std :: eprint !").count(), 2);
    assert!(!generated.contains("println"), "{generated}");
    assert!(generated.contains("flush (& mut :: std :: io :: stderr ())"));
    assert!(generated.contains(STDERR_SCOPE), "{generated}");
    assert!(!generated.contains("stdout"), "{generated}");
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
