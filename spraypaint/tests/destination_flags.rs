//! Destination flags as a caller meets them: `stderr` and `inline` combine
//! in any order on `paint!`, and `styled!` takes `stderr`.
//!
//! Each `paint!` form runs in a child process, this test binary started
//! again, so the parent can read what reached stdout and what reached stderr.

#![cfg(feature = "macros")]

use std::process::Command;

use spraypaint::{ColorLevel, paint, styled, with_color_level};

/// Names the `paint!` form the child process runs.
const CHILD: &str = "SPRAYPAINT_DESTINATION_FLAGS_CHILD";
const MARKER: &str = "spray-marker";

/// What the child wrote to stdout and to stderr when it ran `form`.
fn child_output(form: &str) -> (String, String) {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child", "--nocapture", "--test-threads=1"])
        .env(CHILD, form)
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (text(&output.stdout), text(&output.stderr))
}

/// Does nothing in the parent. In a child it runs the form [`CHILD`] names;
/// the forms that abort skip the flush Rust performs at a normal exit.
#[test]
fn child() {
    match std::env::var(CHILD).as_deref() {
        Ok("line") => paint!("{red spray}-marker"),
        Ok("inline") => paint!(inline, "{red spray}-marker"),
        Ok("stderr") => paint!(stderr, "{red spray}-marker"),
        Ok("stderr, inline") => paint!(stderr, inline, "{red spray}-marker"),
        Ok("inline, stderr") => paint!(inline, stderr, "{red spray}-marker"),
        Ok("inline, then abort") => {
            paint!(inline, "{red spray}-marker");
            std::process::abort();
        }
        _ => {}
    }
}

#[test]
fn paint_writes_a_line_to_stdout() {
    let (stdout, stderr) = child_output("line");
    assert!(stdout.contains("spray-marker\n"), "{stdout:?}");
    assert_eq!(stderr, "");
}

#[test]
fn inline_paint_writes_to_stdout_without_a_newline() {
    let (stdout, stderr) = child_output("inline");
    assert!(stdout.contains(MARKER), "{stdout:?}");
    assert!(!stdout.contains("spray-marker\n"), "{stdout:?}");
    assert_eq!(stderr, "");
}

#[test]
fn inline_paint_flushes_stdout() {
    let (stdout, _) = child_output("inline, then abort");
    assert!(stdout.contains(MARKER), "{stdout:?}");
}

#[test]
fn stderr_paint_writes_a_line_to_stderr() {
    let (stdout, stderr) = child_output("stderr");
    assert_eq!(stderr, "spray-marker\n");
    assert!(!stdout.contains(MARKER), "{stdout:?}");
}

#[test]
fn stderr_and_inline_combine_in_either_order() {
    for form in ["stderr, inline", "inline, stderr"] {
        let (stdout, stderr) = child_output(form);
        assert_eq!(stderr, MARKER, "{form}");
        assert!(!stdout.contains(MARKER), "{form}: {stdout:?}");
    }
}

#[test]
fn styled_returns_a_string_with_or_without_stderr() {
    let render = || (styled!("{red a} b"), styled!(stderr, "{red a} b"));
    let (for_stdout, for_stderr) = with_color_level(ColorLevel::Ansi16, render);
    assert_eq!(for_stdout, "\x1b[31ma\x1b[0m b");
    assert_eq!(for_stderr, for_stdout);
}
