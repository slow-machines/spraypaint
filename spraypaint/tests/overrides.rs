//! Lookup order: scoped override, then process-wide override, then
//! detection.
//!
//! Only [`the_lookup_order`] sets the process-wide override. Every other
//! test here reads levels inside `with_color_level`, which wins over it, so
//! the file's tests run in parallel without a lock.

use std::panic::catch_unwind;

use spraypaint::{ColorLevel, Colorize, Stream, color_level, set_color_level, with_color_level};

const LEVELS: [ColorLevel; 4] = [
    ColorLevel::Off,
    ColorLevel::Ansi16,
    ColorLevel::Ansi256,
    ColorLevel::TrueColor,
];

/// The levels the two streams resolve to.
fn levels() -> [ColorLevel; 2] {
    [color_level(Stream::Stdout), color_level(Stream::Stderr)]
}

/// The level two above `level`, wrapping round: never `level` itself.
fn another(level: ColorLevel) -> ColorLevel {
    LEVELS[(level as usize + 2) % LEVELS.len()]
}

#[test]
fn the_lookup_order() {
    let detected = levels();
    for process_wide in LEVELS {
        set_color_level(Some(process_wide));
        assert_eq!(levels(), [process_wide; 2], "process-wide beats detection");
        let scoped = another(process_wide);
        let inside = with_color_level(scoped, levels);
        assert_eq!(inside, [scoped; 2], "scoped beats process-wide");
        assert_eq!(levels(), [process_wide; 2], "scoped ends with its closure");
    }
    set_color_level(None);
    assert_eq!(levels(), detected, "None returns to detection");
}

#[test]
fn a_scoped_level_decides_what_is_rendered() {
    let plain = with_color_level(ColorLevel::Off, || "x".red().bold().to_string());
    let coloured = with_color_level(ColorLevel::TrueColor, || "x".red().to_string());
    assert_eq!(plain, "x");
    assert_eq!(coloured, "\x1b[31mx\x1b[0m");
}

#[test]
fn nested_scopes_restore_the_outer_level() {
    let after_inner = with_color_level(ColorLevel::Ansi256, || {
        let inner = with_color_level(ColorLevel::Off, levels);
        assert_eq!(inner, [ColorLevel::Off; 2]);
        levels()
    });
    assert_eq!(after_inner, [ColorLevel::Ansi256; 2]);
}

#[test]
fn a_panic_restores_the_outer_level() {
    let outer = with_color_level(ColorLevel::Ansi16, || {
        let inner = || with_color_level(ColorLevel::TrueColor, || panic!("inside"));
        assert!(catch_unwind(inner).is_err());
        levels()
    });
    assert_eq!(outer, [ColorLevel::Ansi16; 2]);
}

#[test]
fn a_scoped_level_stays_on_its_thread() {
    let both = with_color_level(ColorLevel::TrueColor, || {
        let other = std::thread::spawn(|| with_color_level(ColorLevel::Off, levels));
        (levels(), other.join().ok())
    });
    assert_eq!(both.0, [ColorLevel::TrueColor; 2]);
    assert_eq!(both.1, Some([ColorLevel::Off; 2]));
}
