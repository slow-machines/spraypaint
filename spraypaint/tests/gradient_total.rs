//! Gradient totality, derives and flushing through the public API.

use std::process::Command;

use spraypaint::{Color, ColorLevel, Colorize, with_color_level};

#[test]
fn no_stops_render_plain_text() {
    with_color_level(ColorLevel::TrueColor, || {
        assert_eq!("hello".gradient([]).to_string(), "hello");
    });
}

#[test]
fn one_stop_renders_a_solid_colour() {
    with_color_level(ColorLevel::TrueColor, || {
        let rendered = "hi".gradient([Color::rgb(1, 2, 3)]).to_string();
        assert_eq!(rendered, "\x1b[38;2;1;2;3mh\x1b[0m\x1b[38;2;1;2;3mi\x1b[0m");
    });
}

#[test]
fn empty_text_renders_nothing_for_any_number_of_stops() {
    with_color_level(ColorLevel::TrueColor, || {
        assert_eq!("".gradient([]).to_string(), "");
        assert_eq!("".gradient([Color::RED]).to_string(), "");
        assert_eq!("".gradient([Color::RED, Color::BLUE]).to_string(), "");
    });
}

#[test]
fn gradient_is_debug_clone_and_partial_eq() {
    let gradient = "x".gradient([Color::RED, Color::CYAN]);
    assert_eq!(gradient.clone(), gradient);
    assert_ne!(gradient, "x".gradient([Color::RED]));
    assert!(format!("{gradient:?}").contains("Gradient"));
}

const CHILD: &str = "SPRAYPAINT_TEST_PAINT_INLINE_CHILD";
const MARKER: &str = "spray-marker";

/// Runs itself as a child that calls `paint_inline` and then aborts, which
/// skips the flush Rust performs at a normal exit.
#[test]
fn paint_inline_flushes_stdout() {
    if std::env::var_os(CHILD).is_some() {
        MARKER.gradient([]).paint_inline();
        std::process::abort();
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "paint_inline_flushes_stdout", "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&output.stdout).contains(MARKER));
}
