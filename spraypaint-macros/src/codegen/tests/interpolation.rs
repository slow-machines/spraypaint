//! Interpolations become formatted expressions.

use quote::quote;

use super::text_of;
use crate::codegen::interpolation::expr;
use crate::parser::Interpolation;

fn generated(source: &str) -> String {
    let expr_source = source.to_owned();
    text_of(&expr(&Interpolation { expr: expr_source }))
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
