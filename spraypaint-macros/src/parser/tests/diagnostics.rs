//! Diagnostics: what a mistake in a template is reported as. Each message
//! names the offending token and its column.

use super::{error, interp, parse};

/// The hints that end every "unknown style token" message.
const FAMILIES: &str = "\
hint: colours are black, red, green, yellow, blue, magenta, cyan, white, and each after `bright_`
hint: backgrounds are `on_` then a colour, as in `on_black`
hint: attributes are bold, dim, italic, underline, blink, blink_fast, reverse, hidden, strikethrough
hint: colour literals are `#rgb`, `#rrggbb`, `rgb(r,g,b)` and `xterm(n)`, and each after `on_`
hint: a group that is not a span must be a valid Rust expression";

#[test]
fn an_unknown_style_token_is_named_with_the_nearest_one_and_the_families() {
    let expected = format!(
        "unknown style token `blod` in paint! template at column 2\n\
         hint: did you mean `bold`?\n{FAMILIES}"
    );
    assert_eq!(error("{blod x}"), expected);
}

#[test]
fn a_token_with_no_near_neighbour_gets_no_suggestion() {
    let headline = "unknown style token `wibble` in paint! template at column 2";
    assert_eq!(error("{wibble x}"), format!("{headline}\n{FAMILIES}"));
}

#[test]
fn the_unknown_token_of_a_longer_spec_is_reported_at_its_own_column() {
    let message = error("ab {red.blod x}");
    let headline = "unknown style token `blod` in paint! template at column 9\n";
    assert!(message.starts_with(headline), "{message}");
    let message = error("{red a {bold.itallic b}}");
    let headline = "unknown style token `itallic` in paint! template at column 14\n\
        hint: did you mean `italic`?";
    assert!(message.starts_with(headline), "{message}");
}

#[test]
fn a_group_that_is_a_valid_expression_stays_an_interpolation() {
    assert_eq!(parse("{blod}"), [interp("blod")]);
    assert_eq!(parse("{blod.len}"), [interp("blod.len")]);
    assert_eq!(parse("{count as u8}"), [interp("count as u8")]);
    assert_eq!(parse("{name + 1}"), [interp("name + 1")]);
    assert_eq!(parse("{ok || done}"), [interp("ok || done")]);
}

#[test]
fn a_first_word_that_is_not_dotted_identifiers_is_left_to_the_compiler() {
    assert_eq!(parse("{blod+ x}"), [interp("blod+ x")]);
    assert_eq!(parse("{red. x}"), [interp("red. x")]);
    assert_eq!(parse("{9lives x}"), [interp("9lives x")]);
    assert_eq!(parse("{ blod x}"), [interp("blod x")]);
}

#[test]
fn an_empty_group_is_an_error_that_explains_inline_interpolation() {
    let expected = "empty group `{}` in paint! template at column 1\n\
        hint: there are no arguments after the template; write the \
        expression inside the braces, as in `{name}`, or `{{}}` for literal braces";
    assert_eq!(error("{}"), expected);
    let headline = "empty group `{}` in paint! template at column 3\n";
    assert!(error("a { } b").starts_with(headline));
    let headline = "empty group `{}` in paint! template at column 8\n";
    assert!(error("{red a {}}").starts_with(headline));
}

#[test]
fn a_group_starting_with_a_reserved_character_is_an_error() {
    let expected = "reserved character `@` at the start of a group \
        in paint! template at column 1\n\
        hint: groups starting with `@` or `$` are reserved for later versions; \
        write `{{` for a literal `{`";
    assert_eq!(error("{@warn x}"), expected);
    let message = error("cost {$price}");
    let headline = "reserved character `$` at the start of a group \
        in paint! template at column 6\n";
    assert!(message.starts_with(headline), "{message}");
}

#[test]
fn a_column_counts_characters_and_restarts_on_each_line() {
    let message = error("é{blod x}");
    let place = "in paint! template at column 3\n";
    assert!(message.contains(place), "{message}");
    let message = error("ab\n  {blod x}");
    let place = "in paint! template at line 2, column 4\n";
    assert!(message.contains(place), "{message}");
    let message = error("a\nb\n{red }");
    let headline = "empty span `{red }` in paint! template at line 3, column 1\n";
    assert!(message.starts_with(headline), "{message}");
}
