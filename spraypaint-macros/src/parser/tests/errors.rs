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
fn an_invalid_hex_colour_is_an_error() {
    let message = error("{red.hex(#zzz) a}");
    assert!(message.starts_with("invalid hex colour `hex(#zzz)` in paint! template"));
    let hint = "hint: write three or six hex digits";
    assert!(message.contains(hint), "{message}");
}

#[test]
fn an_invalid_rgb_colour_is_an_error() {
    let message = error("{rgb(1,2) a}");
    assert!(message.starts_with("invalid rgb colour `rgb(1,2)` in paint! template"));
    assert!(message.contains("hint: write three channels"), "{message}");
}

#[test]
fn an_error_inside_a_nested_span_is_reported() {
    let message = error("{red a {hex(#12345) b}}");
    assert!(message.starts_with("invalid hex colour `hex(#12345)`"));
}
