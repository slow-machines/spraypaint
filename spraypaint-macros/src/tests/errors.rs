//! A template the parser rejects expands to a `compile_error!`.

use quote::quote;

use crate::expand;

fn expansion(template: &str) -> String {
    expand::styled(quote! { #template }).to_string()
}

#[test]
fn valid_hex_expands_to_the_u32_form() {
    let text = expansion("{#ff8800 a}");
    assert!(!text.contains("compile_error"), "{text}");
    assert!(text.contains(". hex (16746496u32)"), "{text}");
    assert!(!text.contains("ff8800"), "{text}");
}

#[test]
fn an_invalid_hex_literal_is_a_compile_error() {
    let bad = ["{#zzz a}", "{#12345 a}", "{red.#ééé a}", "{on_# a}"];
    for template in bad {
        let text = expansion(template);
        assert!(text.contains("compile_error"), "{template}: {text}");
        assert!(text.contains("invalid hex colour"), "{template}: {text}");
    }
}

#[test]
fn an_invalid_rgb_or_xterm_literal_is_a_compile_error() {
    let text = expansion("{rgb(1, 2) a}");
    assert!(text.contains("compile_error"), "{text}");
    assert!(text.contains("invalid rgb colour `rgb(1, 2)`"), "{text}");
    let text = expansion("{on_xterm(256) a}");
    assert!(text.contains("compile_error"), "{text}");
    assert!(
        text.contains("invalid xterm colour `on_xterm(256)`"),
        "{text}"
    );
}

#[test]
fn the_removed_hex_token_is_a_compile_error() {
    let text = expansion("{hex(#ff8800) a}");
    assert!(text.contains("compile_error"), "{text}");
    assert!(
        text.contains("removed style token `hex(#ff8800)`"),
        "{text}"
    );
}

#[test]
fn an_unclosed_group_is_a_compile_error() {
    let text = expand::paint(quote! { "{name" }).to_string();
    assert!(text.contains("compile_error"), "{text}");
    assert!(text.contains("unclosed `{` in paint! template"), "{text}");
}

#[test]
fn a_parser_error_replaces_the_whole_expansion() {
    let text = expansion("{#zzz a}");
    assert!(!text.contains("__buf"), "{text}");
}

#[test]
fn an_empty_span_is_a_compile_error() {
    let text = expansion("{red }");
    assert!(text.contains("compile_error"), "{text}");
    assert!(text.contains("empty span `{red }`"), "{text}");
}

#[test]
fn an_unmatched_closing_brace_is_a_compile_error() {
    let text = expansion("a } b");
    assert!(text.contains("compile_error"), "{text}");
    assert!(text.contains("unmatched `}` in paint! template"), "{text}");
}
