//! Every error the parser reports.

use super::error;

#[test]
fn an_interpolation_left_open_is_an_error() {
    assert_eq!(error("{name"), "unclosed `{` in paint! template");
    assert_eq!(error("a { b { c }"), "unclosed `{` in paint! template");
}

#[test]
fn an_interpolation_left_open_inside_a_span_is_an_error() {
    assert_eq!(error("{red a {name"), "unclosed `{` in paint! template");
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
