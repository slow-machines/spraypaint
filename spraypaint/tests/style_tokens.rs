//! Drift test: the style tokens a template accepts are exactly the style
//! tokens in the library's table (ADR 0008).
//!
//! The macro crate is a proc-macro crate and cannot export a plain list, so it
//! exports a hidden macro that expands to its list. That list is the one its
//! template parser consults, so comparing it with the table is sound in both
//! directions.

use spraypaint::__private::STYLE_TOKENS;

/// The tokens of `from` that `other` lacks.
fn missing(from: &[&'static str], other: &[&str]) -> Vec<&'static str> {
    let absent = |token: &&str| !other.contains(token);
    from.iter().copied().filter(absent).collect()
}

#[test]
fn every_template_style_token_is_in_the_table() {
    let accepted = spraypaint_macros::__style_tokens!();
    let unknown = missing(&accepted, STYLE_TOKENS);
    assert!(
        unknown.is_empty(),
        "paint!/styled! accept style tokens the table lacks: {unknown:?}"
    );
}

#[test]
fn every_table_style_token_is_accepted_by_templates() {
    let accepted = spraypaint_macros::__style_tokens!();
    let rejected = missing(STYLE_TOKENS, &accepted);
    assert!(
        rejected.is_empty(),
        "the table has style tokens paint!/styled! reject: {rejected:?}"
    );
}

#[test]
fn neither_list_repeats_a_style_token() {
    let accepted = spraypaint_macros::__style_tokens!();
    assert_eq!(accepted.len(), STYLE_TOKENS.len());
    let mut tokens = STYLE_TOKENS.to_vec();
    tokens.sort_unstable();
    tokens.dedup();
    assert_eq!(tokens.len(), STYLE_TOKENS.len());
}
