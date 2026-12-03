//! Every error the parser reports.

use super::error;

const UNCLOSED: &str = "unclosed `{` in paint! template\n\
    hint: write `{{` for a literal `{`";

const UNMATCHED: &str = "unmatched `}` in paint! template\n\
    hint: write `}}` for a literal `}`";

#[test]
fn an_interpolation_left_open_is_an_error() {
    assert_eq!(error("{name"), UNCLOSED);
    assert_eq!(error("a { b { c }"), UNCLOSED);
    assert_eq!(error("{red a {name"), UNCLOSED);
}

#[test]
fn a_span_left_open_is_an_error() {
    assert_eq!(error("{red text"), UNCLOSED);
    assert_eq!(error("{red a {bold b}"), UNCLOSED);
    assert_eq!(error("a {"), UNCLOSED);
}

#[test]
fn a_closing_brace_with_no_group_to_close_is_an_error() {
    assert_eq!(error("}"), UNMATCHED);
    assert_eq!(error("a } b"), UNMATCHED);
    assert_eq!(error("{red a}}"), UNMATCHED);
    assert_eq!(error("{name}}"), UNMATCHED);
}

#[test]
fn an_empty_span_is_an_error() {
    let message = error("{red }");
    assert!(message.starts_with("empty span `{red }` in paint! template"));
    let hint = "hint: a span needs content, as in `{red text}`; \
        `{red}` interpolates the variable `red`";
    assert!(message.contains(hint), "{message}");
}

#[test]
fn a_span_is_empty_whatever_the_separator_or_the_spec() {
    assert!(error("{red\t}").starts_with("empty span"));
    assert!(error("{red\n}").starts_with("empty span"));
    assert!(error("{red.bold }").starts_with("empty span `{red.bold }`"));
    assert!(error("{blue a {red }}").starts_with("empty span `{red }`"));
}

#[test]
fn an_invalid_colour_literal_is_an_error_naming_the_token() {
    let message = error("{red.#zzz a}");
    assert!(message.starts_with("invalid hex colour `#zzz` in paint! template"));
    let message = error("{on_rgb(1, 2) a}");
    assert!(message.starts_with("invalid rgb colour `on_rgb(1, 2)` in paint!"));
    let message = error("{xterm(256).bold a}");
    assert!(message.starts_with("invalid xterm colour `xterm(256)` in paint!"));
}

#[test]
fn a_literal_whose_parenthesis_is_left_open_is_an_error() {
    let message = error("{rgb(1, 2 a}");
    assert!(message.starts_with("invalid rgb colour `rgb(1,` in paint! template"));
    let message = error("{xterm(7 a}");
    assert!(message.starts_with("invalid xterm colour `xterm(7` in paint!"));
}

#[test]
fn the_removed_hex_token_is_an_error() {
    let message = error("{bold.hex(#ff8800) a}");
    assert!(message.starts_with("removed style token `hex(#ff8800)` in paint!"));
}

#[test]
fn an_error_inside_a_nested_span_is_reported() {
    let message = error("{red a {#12345 b}}");
    assert!(message.starts_with("invalid hex colour `#12345`"));
}
