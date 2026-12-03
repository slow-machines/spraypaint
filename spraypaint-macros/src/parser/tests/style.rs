//! Style specs and the style tokens they are made of.

use crate::parser::style::{is_spec, leading_word, parse_spec};
use crate::parser::{STYLE_TOKENS, StyleToken};

#[test]
fn the_leading_word_ends_at_whitespace_or_a_brace() {
    assert_eq!(leading_word("red.bold text}"), "red.bold");
    assert_eq!(leading_word("red}"), "red");
    assert_eq!(leading_word("red{x}}"), "red");
    assert_eq!(leading_word("red\ttext}"), "red");
    assert_eq!(leading_word(" red}"), "");
    assert_eq!(leading_word("red"), "red");
}

#[test]
fn a_spec_is_style_tokens_joined_by_dots() {
    assert!(is_spec("red"));
    assert!(is_spec("red.bold.on_bright_white"));
    assert!(is_spec("rgb(1,2,3).bold"));
    assert!(is_spec("hex(#ff8800)"));
}

#[test]
fn other_words_are_not_specs() {
    let words = ["", "name", "Red", "red.", ".red", "red..bold", "red.blod"];
    for word in words {
        assert!(!is_spec(word), "{word}");
    }
    assert!(!is_spec("(red"));
}

#[test]
fn a_colour_literal_only_has_to_start_like_one_to_be_a_spec() {
    assert!(is_spec("rgb(1,2"));
    assert!(is_spec("hex("));
}

#[test]
fn every_token_in_the_table_parses_to_itself() {
    for name in STYLE_TOKENS {
        let tokens = parse_spec(name).ok();
        assert_eq!(tokens, Some(vec![StyleToken::Named(name)]));
    }
}

#[test]
fn a_spec_parses_to_its_tokens_in_order() {
    let tokens = parse_spec("bold.rgb(1,2,3).hex(#f80)").ok();
    let expected = [
        StyleToken::Named("bold"),
        StyleToken::Rgb(1, 2, 3),
        StyleToken::Hex(0xff_8800),
    ];
    assert_eq!(tokens, Some(expected.to_vec()));
}

#[test]
fn an_unknown_token_is_an_error_with_hints() {
    let Err(error) = parse_spec("red.blod") else {
        panic!("`blod` was accepted");
    };
    let message = error.message();
    assert!(message.starts_with("unknown style `blod` in paint! template"));
    assert!(message.contains("hint: valid colors are red, green"));
    assert!(message.contains("hint: valid attributes are bold, dim"));
}
