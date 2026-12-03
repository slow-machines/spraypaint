//! The families of the style token table, as the diagnostics describe them.

use crate::parser::STYLE_TOKENS;
use crate::parser::tokens::{attributes, base_colors, named};

#[test]
fn the_base_colours_are_the_eight_of_the_table() {
    let colors: Vec<_> = base_colors().collect();
    let expected = "black red green yellow blue magenta cyan white";
    assert_eq!(colors.join(" "), expected);
}

#[test]
fn the_attributes_are_the_tokens_that_are_not_colours() {
    let attributes: Vec<_> = attributes().collect();
    let expected = "bold dim italic underline blink blink_fast reverse hidden strikethrough";
    assert_eq!(attributes.join(" "), expected);
}

/// The diagnostics say "each after `bright_`" and "`on_` then a colour"
/// instead of listing 32 tokens. This is what makes that true.
#[test]
fn every_token_is_a_base_colour_with_its_prefixes_or_an_attribute() {
    let mut described: Vec<String> = attributes().map(str::to_owned).collect();
    for color in base_colors() {
        let bright = format!("bright_{color}");
        described.extend([format!("on_{color}"), format!("on_{bright}")]);
        described.extend([color.to_owned(), bright]);
    }
    assert_eq!(described.len(), STYLE_TOKENS.len());
    for token in &described {
        assert!(named(token).is_some(), "`{token}` is not in the table");
    }
}
