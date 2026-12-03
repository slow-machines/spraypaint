//! Interpolations become formatted expressions.

use quote::quote;

use super::text_of;
use crate::codegen::interpolation::{expr, formatting};
use crate::parser::Interpolation;

fn interpolation(source: &str, spec: Option<&str>) -> Interpolation {
    let (expr, spec) = (source.to_owned(), spec.map(str::to_owned));
    Interpolation { expr, spec }
}

fn generated(source: &str) -> String {
    text_of(&expr(&interpolation(source, None)))
}

#[test]
fn an_expression_is_formatted_with_display() {
    let expected = quote! { &::std::format!("{}", name) };
    assert_eq!(generated("name"), text_of(&expected));
}

#[test]
fn the_expression_is_passed_through_whole() {
    let expected = quote! { &::std::format!("{}", items.len() + 1) };
    assert_eq!(generated("items.len() + 1"), text_of(&expected));
}

#[test]
fn an_empty_expression_is_left_for_rustc_to_reject() {
    let expected = quote! { &::std::format!("{}",) };
    assert_eq!(generated(""), text_of(&expected));
}

#[test]
fn an_expression_that_does_not_lex_is_a_compile_error() {
    let generated = generated("a)");
    assert!(generated.contains("compile_error !"), "{generated}");
    let message = "invalid expression `a)` in paint!/styled! template";
    assert!(generated.contains(message), "{generated}");
}

#[test]
fn a_format_spec_goes_into_the_placeholder() {
    let generated = text_of(&expr(&interpolation("count", Some(">5"))));
    let expected = quote! { &::std::format!("{:>5}", count) };
    assert_eq!(generated, text_of(&expected));
}

#[test]
fn formatting_is_a_placeholder_and_the_value_for_it() {
    let plain = formatting(&interpolation("a + 1", None));
    assert_eq!(plain.placeholder, "{}");
    assert_eq!(text_of(&plain.value), text_of(&quote! { a + 1 }));
    let precise = formatting(&interpolation("ratio", Some(".2")));
    assert_eq!(precise.placeholder, "{:.2}");
    assert_eq!(text_of(&precise.value), "ratio");
}

#[test]
fn an_empty_format_spec_is_passed_through() {
    assert_eq!(formatting(&interpolation("x", Some(""))).placeholder, "{:}");
}

#[test]
fn an_expression_that_does_not_lex_keeps_its_format_spec() {
    let broken = formatting(&interpolation("a)", Some(">5")));
    assert_eq!(broken.placeholder, "{:>5}");
    assert!(text_of(&broken.value).contains("compile_error !"));
}
