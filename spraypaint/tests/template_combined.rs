//! The 0.4 template features working together in one template.
#![cfg(feature = "macros")]

use spraypaint::{ColorLevel, styled, with_color_level};

fn truecolor(render: impl FnOnce() -> String) -> String {
    with_color_level(ColorLevel::TrueColor, render)
}

#[test]
fn colour_literals_merge_into_nested_runs() {
    let s = truecolor(|| styled!("{#ff8800 a{on_xterm(17).bold b}c}"));
    let outer = "\x1b[38;2;255;136;0m";
    let inner = "\x1b[1m\x1b[38;2;255;136;0m\x1b[48;5;17m";
    assert_eq!(s, format!("{outer}a\x1b[0m{inner}b\x1b[0m{outer}c\x1b[0m"));
}

#[test]
fn an_inner_colour_literal_overrides_the_outer_foreground() {
    let s = truecolor(|| styled!("{red {rgb(1, 2, 3) x}}"));
    assert_eq!(s, "\x1b[38;2;1;2;3mx\x1b[0m");
}

#[test]
fn a_format_spec_works_inside_a_nested_colour_literal_span() {
    let ratio = 0.5_f64;
    let s = truecolor(|| styled!("{bold {xterm(208) {ratio:>6.2}}}"));
    assert!(s.contains("  0.50"), "{s:?}");
    assert!(s.starts_with("\x1b[1m\x1b[38;5;208m"), "{s:?}");
}

#[test]
fn everything_is_plain_when_colour_is_off() {
    let n = 7;
    let render = || styled!(stderr, "{{{#f80 a {on_#000.bold {n:03}}}}}");
    let s = with_color_level(ColorLevel::Off, render);
    assert_eq!(s, "{a 007}");
}
