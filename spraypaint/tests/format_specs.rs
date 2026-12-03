//! Format specs as a caller meets them: `{expr:spec}` formats the value
//! with a standard format spec.

#![cfg(feature = "macros")]

use spraypaint::{ColorLevel, styled, with_color_level};

/// Runs `render` with colour on, so spans show up as escape sequences.
fn colored(render: impl FnOnce() -> String) -> String {
    with_color_level(ColorLevel::TrueColor, render)
}

#[test]
fn a_width_pads_the_value() {
    let (count, name) = (42, "ab");
    assert_eq!(styled!("[{count:5}]"), "[   42]");
    assert_eq!(styled!("[{name:5}]"), "[ab   ]");
    assert_eq!(styled!("[{count:05}]"), "[00042]");
    let width = 4;
    assert_eq!(styled!("[{count:>width$}]"), "[  42]");
}

#[test]
fn an_alignment_places_the_value_in_its_width() {
    let name = "ab";
    assert_eq!(styled!("[{name:<6}]"), "[ab    ]");
    assert_eq!(styled!("[{name:>6}]"), "[    ab]");
    assert_eq!(styled!("[{name:^6}]"), "[  ab  ]");
    assert_eq!(styled!("[{name:*^6}]"), "[**ab**]");
    assert_eq!(styled!("[{name: >4}]"), "[  ab]");
}

#[test]
fn a_precision_rounds_the_value() {
    let ratio = 0.98765_f64;
    assert_eq!(styled!("{ratio:.2}"), "0.99");
    assert_eq!(styled!("[{ratio:8.3}]"), "[   0.988]");
    assert_eq!(styled!("{(ratio * 100.0):.1}%"), "98.8%");
}

#[test]
fn other_format_traits_are_passed_through() {
    let (name, count) = ("ab", 255);
    assert_eq!(styled!("{name:?}"), "\"ab\"");
    assert_eq!(styled!("{count:#x} {count:b}"), "0xff 11111111");
}

#[test]
fn a_path_keeps_its_double_colons() {
    assert_eq!(styled!("{u8::MAX}"), "255");
    assert_eq!(styled!("[{u8::MAX:>5}]"), "[  255]");
    assert_eq!(styled!("{std::f64::consts::PI:.3}"), "3.142");
    assert_eq!(styled!("{Vec::<u8>::new().len():02}"), "00");
}

#[test]
fn a_parenthesised_expression_can_hold_a_colon() {
    assert_eq!(styled!("{(|x: u8| x)(1)}"), "1");
    assert_eq!(styled!("[{(|x: u8| x)(1):>3}]"), "[  1]");
    let wide = { styled!("[{({ let n: u16 = 7; n }):>3}]") };
    assert_eq!(wide, "[  7]");
}

#[test]
fn colons_and_braces_inside_literals_belong_to_the_expression() {
    assert_eq!(styled!(r#"[{"a:b":>5}]"#), "[  a:b]");
    assert_eq!(styled!(r#"{"}".len()}{"{:"}"#), "1{:");
    assert_eq!(styled!("[{':':>3}{'}'}]"), "[  :}]");
    assert_eq!(styled!("{\"a:b\".replace(':', \"-\"):>5}"), "  a-b");
}

#[test]
fn a_format_spec_works_inside_a_span() {
    let (count, ratio) = (42, 0.5_f64);
    let line = colored(|| styled!("{red.bold n={count:>5}} {green {ratio:.2}}"));
    assert!(line.starts_with("\x1b["), "{line:?}");
    assert!(line.contains("n=   42"), "{line:?}");
    assert!(line.contains("0.50"), "{line:?}");
}

#[test]
fn a_variable_named_like_a_style_token_takes_a_format_spec() {
    let red = 7;
    assert_eq!(colored(|| styled!("[{red:>3}]")), "[  7]");
}
