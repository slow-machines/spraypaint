//! The impure edge of detection: reads the process environment and asks the
//! operating system about the stream.

use std::io::IsTerminal as _;

use super::{ColorLevel, Stream, precedence};

/// Detects the colour level of `stream` from the process environment and
/// the stream itself.
pub(super) fn detect(stream: Stream) -> ColorLevel {
    precedence::detect_level(os_env, shows_escapes(stream))
}

/// The value of the environment variable `name`, if it is set.
fn os_env(name: &str) -> Option<String> {
    let value = std::env::var_os(name)?;
    Some(value.to_string_lossy().into_owned())
}

/// Whether `stream` is a terminal that will interpret escape sequences. This
/// is the terminal flag of the detection precedence (step 4).
fn shows_escapes(stream: Stream) -> bool {
    is_terminal(stream) && escape_processing_enabled(stream)
}

/// Whether `stream` is attached to a terminal.
fn is_terminal(stream: Stream) -> bool {
    match stream {
        Stream::Stdout => std::io::stdout().is_terminal(),
        Stream::Stderr => std::io::stderr().is_terminal(),
    }
}

/// Whether the terminal behind `stream` has escape processing switched on.
///
/// Every terminal spraypaint detects today interprets escapes without being
/// asked, so this is always true. A platform that has to switch escape
/// processing on (ADR 0009) does it here and returns whether that worked: a
/// failure makes the stream count as not a terminal, so it is Off unless a
/// variable forces colour. It runs once per stream, on first detection.
fn escape_processing_enabled(_stream: Stream) -> bool {
    true
}
