//! Every error the parser reports.

use super::error;

/// The message for a `{` at `column` that nothing closes.
fn unclosed(column: usize) -> String {
    format!(
        "unclosed `{{` in paint! template at column {column}\n\
         hint: write `{{{{` for a literal `{{`"
    )
}

/// The message for a `}` at `column` that closes nothing.
fn unmatched(column: usize) -> String {
    format!(
        "unmatched `}}` in paint! template at column {column}\n\
         hint: write `}}}}` for a literal `}}`"
    )
}

#[test]
fn an_interpolation_left_open_is_an_error_at_its_opening_brace() {
    assert_eq!(error("{name"), unclosed(1));
    assert_eq!(error("a { b { c }"), unclosed(3));
    assert_eq!(error("{red a {name"), unclosed(8));
}

#[test]
fn a_span_left_open_is_an_error_at_its_opening_brace() {
    assert_eq!(error("{red text"), unclosed(1));
    assert_eq!(error("{red a {bold b}"), unclosed(1));
    assert_eq!(error("a {"), unclosed(3));
}

#[test]
fn a_closing_brace_with_no_group_to_close_is_an_error() {
    assert_eq!(error("}"), unmatched(1));
    assert_eq!(error("a } b"), unmatched(3));
    assert_eq!(error("{red a}}"), unmatched(8));
    assert_eq!(error("{name}}"), unmatched(7));
}

#[test]
fn an_empty_span_is_an_error() {
    let message = error("{red }");
    assert!(message.starts_with("empty span `{red }` in paint! template at column 1\n"));
    let hint = "hint: a span needs content, as in `{red text}`; \
        `{red}` interpolates the variable `red`";
    assert!(message.contains(hint), "{message}");
}

#[test]
fn a_span_is_empty_whatever_the_separator_or_the_spec() {
    assert!(error("{red\t}").starts_with("empty span"));
    assert!(error("{red\n}").starts_with("empty span"));
    assert!(error("{red.bold }").starts_with("empty span `{red.bold }`"));
    let nested = "empty span `{red }` in paint! template at column 9\n";
    assert!(error("{blue a {red }}").starts_with(nested));
}

#[test]
fn an_invalid_colour_literal_is_an_error_at_the_token() {
    let message = error("{red.#zzz a}");
    let headline = "invalid hex colour `#zzz` in paint! template at column 6\n";
    assert!(message.starts_with(headline), "{message}");
    let message = error("{bold.xterm(256).dim a}");
    let headline = "invalid xterm colour `xterm(256)` in paint! template at column 7\n";
    assert!(message.starts_with(headline), "{message}");
    // A parenthesis left open ends the token at the first whitespace.
    let message = error("{rgb(1, 2 a}");
    let headline = "invalid rgb colour `rgb(1,` in paint! template at column 2\n";
    assert!(message.starts_with(headline), "{message}");
}

#[test]
fn the_removed_hex_token_is_an_error() {
    let message = error("{bold.hex(#ff8800) a}");
    let headline = "removed style token `hex(#ff8800)` in paint! template at column 7\n";
    assert!(message.starts_with(headline), "{message}");
}

#[test]
fn an_error_inside_a_nested_span_is_reported() {
    let message = error("{red a {#12345 b}}");
    let headline = "invalid hex colour `#12345` in paint! template at column 9\n";
    assert!(message.starts_with(headline), "{message}");
}
