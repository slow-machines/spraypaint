//! Each stream's level is detected once, on first use, and the two streams
//! are independent.

use std::cell::Cell;

use super::{Cache, detected, fake_detection};
use crate::detect::precedence::detect_level;
use crate::detect::{ColorLevel, Stream};

/// Detection for a process whose stdout is piped and whose stderr is a
/// truecolour terminal.
fn piped_stdout(stream: Stream) -> ColorLevel {
    let env = |name: &str| (name == "COLORTERM").then(|| "truecolor".to_owned());
    detect_level(env, stream == Stream::Stderr)
}

#[test]
fn the_two_streams_resolve_to_different_levels() {
    let cache = Cache::new();
    assert_eq!(cache.level(Stream::Stdout, piped_stdout), ColorLevel::Off);
    assert_eq!(
        cache.level(Stream::Stderr, piped_stdout),
        ColorLevel::TrueColor
    );
}

#[test]
fn each_stream_is_detected_once() {
    let cache = Cache::new();
    let runs = Cell::new(0);
    let counting = |stream| {
        runs.set(runs.get() + 1);
        piped_stdout(stream)
    };
    for _ in 0..3 {
        cache.level(Stream::Stdout, counting);
        cache.level(Stream::Stderr, counting);
    }
    assert_eq!(runs.get(), 2);
}

#[test]
fn the_first_answer_is_kept() {
    let cache = Cache::new();
    cache.level(Stream::Stderr, |_| ColorLevel::Ansi256);
    let later = cache.level(Stream::Stderr, |_| ColorLevel::Off);
    assert_eq!(later, ColorLevel::Ansi256);
}

#[test]
fn a_faked_detection_answers_for_each_stream() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::Ansi16);
    assert_eq!(detected(Stream::Stdout), ColorLevel::Off);
    assert_eq!(detected(Stream::Stderr), ColorLevel::Ansi16);
}

#[test]
fn a_faked_detection_ends_with_its_guard() {
    let real = detected(Stream::Stderr);
    let other = if real == ColorLevel::Off {
        ColorLevel::TrueColor
    } else {
        ColorLevel::Off
    };
    drop(fake_detection(other, other));
    assert_eq!(detected(Stream::Stderr), real);
}
