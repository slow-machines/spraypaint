//! Colour level detection, per stream.
//!
//! Each stream's level is detected on first use and cached;
//! [`set_color_level`] overrides both. The module is split by concern:
//!
//! - `precedence`: the six-step table, a pure function of an environment
//!   lookup and a terminal flag.
//! - `depth`: step 6 of the table, with the platform-specific signals.
//! - `probe`: the impure edge that reads the real environment and stream.
//! - `cache`: one detected level per stream.
//! - `overrides`: levels set by the caller, which beat detection.
//! - `stream`: which stream the current render is for.

mod cache;
mod depth;
mod overrides;
mod precedence;
mod probe;
pub(crate) mod stream;

#[cfg(test)]
pub(crate) use cache::fake_detection;

/// An environment lookup: the value of a variable, or `None` when it is unset.
type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The tier of colour capability a terminal has. Ordered: a higher level
/// shows every colour a lower one does.
///
/// A colour the level cannot show is downgraded to its nearest equivalent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum ColorLevel {
    /// No escape sequences at all, including bold and underline.
    Off = 0,
    /// The 16 ANSI colours.
    Ansi16 = 1,
    /// The 256-colour palette.
    Ansi256 = 2,
    /// 24-bit truecolour.
    TrueColor = 3,
}

/// One of the two destinations a colour level is tracked for.
///
/// stdout and stderr each have their own level, so a program whose stdout is
/// piped still gets colour on a terminal stderr, and the reverse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stream {
    /// Standard output. Bare `Display` renders at this stream's level.
    Stdout,
    /// Standard error. `paint!(stderr, …)`, `styled!(stderr, …)` and
    /// `.paint_err()` render at this stream's level.
    Stderr,
}

/// The colour level `stream` resolves to.
///
/// A level set with [`set_color_level`] wins. Otherwise the level is
/// detected, once per stream, and cached: the environment and the stream are
/// read on the first call and never again.
///
/// Detection follows this precedence. An empty variable counts as unset.
///
/// 1. `NO_COLOR` set: [`ColorLevel::Off`].
/// 2. `FORCE_COLOR`: `0` or `false` is Off; `1` or `true` is Ansi16; `2` is
///    Ansi256; `3` is TrueColor; any other value is Ansi16.
/// 3. `CLICOLOR_FORCE` set and not `0`: colour is on, at the depth from
///    step 6.
/// 4. The stream is not a terminal: Off.
/// 5. `TERM=dumb` or `CLICOLOR=0`: Off.
/// 6. Depth: `COLORTERM` of `truecolor` or `24bit` is TrueColor; `TERM`
///    containing `256color` is Ansi256; otherwise Ansi16. On Windows,
///    `WT_SESSION` or `TERM_PROGRAM=vscode` is also TrueColor.
///
/// A stream that is piped or redirected therefore carries no escape
/// sequences unless `FORCE_COLOR` or `CLICOLOR_FORCE` asks for them. `CI` is
/// not a signal.
///
/// ```
/// use spraypaint::{ColorLevel, Stream, color_level};
///
/// if color_level(Stream::Stderr) == ColorLevel::Off {
///     // stderr is piped, or the user asked for no colour.
/// }
/// ```
#[must_use]
pub fn color_level(stream: Stream) -> ColorLevel {
    overrides::process_wide().unwrap_or_else(|| cache::detected(stream))
}

/// Force a colour level for both streams, for the whole process, bypassing
/// detection.
pub fn set_color_level(level: ColorLevel) {
    overrides::set_process_wide(Some(level));
}

/// The level the render in progress on this thread uses: stdout's, unless a
/// stderr scope is open.
pub(crate) fn render_level() -> ColorLevel {
    color_level(stream::current())
}

#[cfg(test)]
mod tests;
