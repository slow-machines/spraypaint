//! Every public item is importable from the crate root (ADR 0008).
//!
//! The other half of the contract, that no module except `prelude` is public,
//! is checked by the `compile_fail` doc-tests on `spraypaint::__private`.

use spraypaint::{
    AnsiColor, Color, ColorLevel, Colorize, Gradient, Stream, Style, Styled, color_level,
    set_color_level, strip_ansi, with_color_level,
};
#[cfg(feature = "macros")]
use spraypaint::{paint, styled};

#[test]
fn ansi_color_is_at_the_root() {
    assert_eq!(Color::Ansi(AnsiColor::Red), Color::RED);
}

#[test]
fn types_are_at_the_root() {
    let styled: Styled<&str> = Style::new().apply("x");
    let gradient: Gradient = "x".gradient([Color::RED, Color::BLUE]);
    let _ = (styled, gradient);
}

#[test]
fn functions_are_at_the_root() {
    let level: ColorLevel = color_level(Stream::Stdout);
    let _: fn(Stream) -> ColorLevel = color_level;
    let _: fn(Option<ColorLevel>) = set_color_level;
    assert_eq!(with_color_level(ColorLevel::Off, || 1), 1);
    assert_eq!(strip_ansi("x"), "x");
    let _ = level;
}

#[cfg(feature = "macros")]
#[test]
fn macros_are_at_the_root() {
    assert!(styled!("{bold x}").contains('x'));
    assert!(styled!(stderr, "{bold x}").contains('x'));
    paint!("");
}

/// Uses nothing but the prelude glob, so it proves what the prelude carries.
mod prelude_only {
    use spraypaint::prelude::*;

    #[test]
    fn prelude_carries_the_common_imports() {
        let style: Style = Style::new().fg(Color::RED);
        assert!(style.apply("x").red().to_string().contains('x'));
    }

    #[cfg(feature = "macros")]
    #[test]
    fn prelude_carries_the_macros() {
        assert!(styled!("{bold x}").contains('x'));
        paint!("");
    }
}
