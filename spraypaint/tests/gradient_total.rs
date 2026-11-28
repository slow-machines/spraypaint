//! Gradient totality, derives and flushing through the public API.
//!
//! The colour level is process-wide, so every test that renders takes
//! [`LEVEL_LOCK`] through [`at`] before setting it.

use std::process::Command;
use std::sync::{Mutex, MutexGuard};

use spraypaint::{Color, ColorLevel, Colorize, set_color_level};

static LEVEL_LOCK: Mutex<()> = Mutex::new(());

/// Set the colour level and hold the lock until the returned guard drops.
fn at(level: ColorLevel) -> MutexGuard<'static, ()> {
    let guard = LEVEL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_color_level(level);
    guard
}

#[test]
fn no_stops_render_plain_text() {
    let _guard = at(ColorLevel::TrueColor);
    assert_eq!("hello".gradient([]).to_string(), "hello");
}

#[test]
fn one_stop_renders_a_solid_colour() {
    let _guard = at(ColorLevel::TrueColor);
    let rendered = "hi".gradient([Color::rgb(1, 2, 3)]).to_string();
    assert_eq!(rendered, "\x1b[38;2;1;2;3mh\x1b[0m\x1b[38;2;1;2;3mi\x1b[0m");
}

#[test]
fn empty_text_renders_nothing_for_any_number_of_stops() {
    let _guard = at(ColorLevel::TrueColor);
    assert_eq!("".gradient([]).to_string(), "");
    assert_eq!("".gradient([Color::RED]).to_string(), "");
    assert_eq!("".gradient([Color::RED, Color::BLUE]).to_string(), "");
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
