//! Colour level detection, per stream.
//!
//! Each stream's level is detected on first use and cached. A caller can
//! override both streams, for the process with [`set_color_level`] or for
//! one closure on one thread with [`with_color_level`]. The lookup order is
//! scoped override, then process-wide override, then detection.
//!
//! The module is split by concern:
//!
//! - `precedence`: the six-step table, a pure function of an environment
//!   lookup and a terminal flag.
//! - `depth`: step 6 of the table, with the platform-specific signals.
//! - `probe`: the impure edge that reads the real environment and stream.
//! - `cache`: one detected level per stream.
//! - `overrides`: levels set by the caller, which beat detection.
//! - `stream`: which stream the current render is for.

mod cache;
mod console;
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
///
/// ```
/// use spraypaint::{ColorLevel, Colorize, with_color_level};
///
/// assert!(ColorLevel::Off < ColorLevel::Ansi16);
/// assert!(ColorLevel::Ansi256 < ColorLevel::TrueColor);
///
/// let orange = || "x".rgb(255, 87, 51).to_string();
/// assert_eq!(with_color_level(ColorLevel::Off, orange), "x");
/// assert_eq!(with_color_level(ColorLevel::Ansi16, orange), "\x1b[91mx\x1b[0m");
/// assert_eq!(with_color_level(ColorLevel::Ansi256, orange), "\x1b[38;5;209mx\x1b[0m");
/// let truecolor = with_color_level(ColorLevel::TrueColor, orange);
/// assert_eq!(truecolor, "\x1b[38;2;255;87;51mx\x1b[0m");
/// ```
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
///
/// ```
/// use spraypaint::{ColorLevel, Stream, color_level, with_color_level};
///
/// // An override covers both streams.
/// with_color_level(ColorLevel::Ansi256, || {
///     assert_eq!(color_level(Stream::Stdout), ColorLevel::Ansi256);
///     assert_eq!(color_level(Stream::Stderr), ColorLevel::Ansi256);
/// });
/// ```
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
/// The lookup order is:
///
/// 1. the level of a [`with_color_level`] closure running on this thread;
/// 2. the level set for the process with [`set_color_level`];
/// 3. the detected level.
///
/// Detection happens once per stream and is cached: the environment and the
/// stream are read on the first call that gets that far, and never again.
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
    let overridden = overrides::scoped().or_else(overrides::process_wide);
    overridden.unwrap_or_else(|| cache::detected(stream))
}

/// Override the colour level of both streams for the whole process, or
/// return to detection with `None`.
///
/// `Some(level)` makes every thread render at `level`, whatever the
/// environment says. `None` removes the override: each stream goes back to
/// its detected level, which is still cached.
///
/// A [`with_color_level`] closure takes precedence over this on its thread.
///
/// ```
/// use spraypaint::{ColorLevel, Colorize, set_color_level};
///
/// // A `--color=never` flag:
/// set_color_level(Some(ColorLevel::Off));
/// assert_eq!("plain".red().bold().to_string(), "plain");
///
/// // Back to what the terminal supports:
/// set_color_level(None);
/// ```
pub fn set_color_level(level: Option<ColorLevel>) {
    overrides::set_process_wide(level);
}

/// Run `f` with the colour level of both streams overridden to `level` on
/// the current thread, and return what `f` returns.
///
/// The override lasts for the closure only. Whatever was in force before
/// (an outer `with_color_level`, the process-wide override or detection) is
/// back when it returns, and also when it panics. Other threads are not
/// affected, including threads `f` spawns.
///
/// This is the way to pin the level in a test: tests run in parallel, and a
/// scoped override cannot leak from one into another.
///
/// ```
/// use spraypaint::{ColorLevel, Colorize, with_color_level};
///
/// let plain = with_color_level(ColorLevel::Off, || "x".red().to_string());
/// assert_eq!(plain, "x");
///
/// let coloured = with_color_level(ColorLevel::Ansi16, || "x".red().to_string());
/// assert_eq!(coloured, "\x1b[31mx\x1b[0m");
/// ```
pub fn with_color_level<R>(level: ColorLevel, f: impl FnOnce() -> R) -> R {
    overrides::with_scoped(level, f)
}

/// The level the render in progress on this thread uses: stdout's, unless a
/// stderr scope is open.
pub(crate) fn render_level() -> ColorLevel {
    color_level(stream::current())
}

#[cfg(test)]
mod tests;
