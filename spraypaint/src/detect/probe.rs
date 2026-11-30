//! The impure edge of detection: reads the process environment and asks the
//! operating system about the stream.

use std::io::IsTerminal as _;

use super::{ColorLevel, Stream, console, precedence};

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
///
/// On Windows this switches escape processing on (ADR 0009). When that
/// fails the stream counts as not a terminal, so it is Off unless a variable
/// forces colour. It runs once per stream, on first detection.
fn shows_escapes(stream: Stream) -> bool {
    is_terminal(stream) && console::shows_escapes(&os_env)
}

/// Whether `stream` is attached to a terminal.
fn is_terminal(stream: Stream) -> bool {
    match stream {
        Stream::Stdout => std::io::stdout().is_terminal(),
        Stream::Stderr => std::io::stderr().is_terminal(),
    }
}
