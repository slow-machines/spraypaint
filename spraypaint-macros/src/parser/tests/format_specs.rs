//! Format specs: `{expr:spec}`, and where the expression ends.

use super::{error, interp, interp_spec, parse, span, text};

#[test]
fn a_format_spec_follows_the_first_top_level_colon() {
    assert_eq!(parse("{count:>5}"), [interp_spec("count", ">5")]);
    assert_eq!(parse("{ratio:.2}"), [interp_spec("ratio", ".2")]);
    let nodes = parse("{a:<4}|{b:^4}");
    let expected = [interp_spec("a", "<4"), text("|"), interp_spec("b", "^4")];
    assert_eq!(nodes, expected);
}

#[test]
fn the_spec_is_kept_as_written_and_the_expression_is_trimmed() {
    assert_eq!(parse("{x: >5}"), [interp_spec("x", " >5")]);
    assert_eq!(parse("{ x :08.3}"), [interp_spec("x", "08.3")]);
    assert_eq!(parse("{x:?}"), [interp_spec("x", "?")]);
    assert_eq!(parse("{x:}"), [interp_spec("x", "")]);
    assert_eq!(parse("{:>5}"), [interp_spec("", ">5")]);
}

#[test]
fn a_path_separator_does_not_start_a_spec() {
    assert_eq!(parse("{u8::MAX}"), [interp("u8::MAX")]);
    assert_eq!(parse("{u8::MAX:>5}"), [interp_spec("u8::MAX", ">5")]);
    let len = "Vec::<u8>::new().len()";
    assert_eq!(
        parse("{Vec::<u8>::new().len():03}"),
        [interp_spec(len, "03")]
    );
    let pi = "::std::f64::consts::PI";
    assert_eq!(
        parse("{::std::f64::consts::PI:.3}"),
        [interp_spec(pi, ".3")]
    );
}

#[test]
fn colons_inside_brackets_and_braces_do_not_start_a_spec() {
    assert_eq!(parse("{f(a: b)}"), [interp("f(a: b)")]);
    assert_eq!(parse("{a[b: c]:>2}"), [interp_spec("a[b: c]", ">2")]);
    let field = "P { x: 1 }.x";
    assert_eq!(parse("{P { x: 1 }.x}"), [interp(field)]);
    assert_eq!(parse("{P { x: 1 }.x:>2}"), [interp_spec(field, ">2")]);
    let block = "f({ let n: u8 = 1; n })";
    assert_eq!(
        parse("{f({ let n: u8 = 1; n }):>2}"),
        [interp_spec(block, ">2")]
    );
}

#[test]
fn colons_inside_string_literals_do_not_start_a_spec() {
    assert_eq!(parse(r#"{"a:b"}"#), [interp(r#""a:b""#)]);
    assert_eq!(parse(r#"{"a:b":>5}"#), [interp_spec(r#""a:b""#, ">5")]);
    let escaped = r#""a\":b""#;
    assert_eq!(parse(r#"{"a\":b":>5}"#), [interp_spec(escaped, ">5")]);
    let raw = r##"r#"a":b"#"##;
    assert_eq!(parse(r##"{r#"a":b"#:>5}"##), [interp_spec(raw, ">5")]);
    assert_eq!(parse(r##"{r#"a":b"#}"##), [interp(raw)]);
}

#[test]
fn colons_inside_character_literals_do_not_start_a_spec() {
    assert_eq!(parse("{':'}"), [interp("':'")]);
    assert_eq!(parse("{':':>3}"), [interp_spec("':'", ">3")]);
    assert_eq!(parse(r"{'\'':>3}"), [interp_spec(r"'\''", ">3")]);
    assert_eq!(parse(r"{'\u{3a}':>3}"), [interp_spec(r"'\u{3a}'", ">3")]);
}

#[test]
fn a_lifetime_is_not_a_character_literal() {
    let cast = "x as &'static str";
    assert_eq!(parse("{x as &'static str:>3}"), [interp_spec(cast, ">3")]);
    assert_eq!(parse("{f::<'a>(x):>3}"), [interp_spec("f::<'a>(x)", ">3")]);
}

#[test]
fn parentheses_allow_an_expression_with_a_top_level_colon() {
    let call = "(|x: u8| x)(1)";
    assert_eq!(parse("{(|x: u8| x)(1)}"), [interp(call)]);
    assert_eq!(parse("{(|x: u8| x)(1):>3}"), [interp_spec(call, ">3")]);
    assert_eq!(parse("{|x: u8| x}"), [interp_spec("|x", " u8| x")]);
}

#[test]
fn a_format_spec_works_inside_a_span_and_on_a_style_token_name() {
    let inner = vec![text("n="), interp_spec("count", ">5")];
    assert_eq!(parse("{red n={count:>5}}"), [span("red", inner)]);
    assert_eq!(parse("{red:>5}"), [interp_spec("red", ">5")]);
    assert_eq!(parse("{red.bold:>5}"), [interp_spec("red.bold", ">5")]);
}

#[test]
fn a_spec_or_a_string_literal_left_open_is_an_error() {
    assert!(error("{x:>5").starts_with("unclosed `{`"));
    assert!(error("{x:").starts_with("unclosed `{`"));
    assert!(error(r#"{"abc}"#).starts_with("unclosed `{`"));
}
