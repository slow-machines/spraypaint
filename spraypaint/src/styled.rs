//! `Styled<T>` — wraps a value with a [`Style`], emitting ANSI on display.

use std::fmt;
use std::io::Write as _;

use crate::ansi;
use crate::detect::stream::stderr_scope;
use crate::style::Style;

/// A `Display` value paired with a [`Style`]. ANSI codes are emitted lazily
/// in the [`fmt::Display`] impl — no allocation until formatted.
///
/// Made by any [`Colorize`](crate::Colorize) method or by
/// [`Style::apply`]; further style methods chain on it.
///
/// ```
/// use spraypaint::{ColorLevel, Colorize, Styled, with_color_level};
///
/// let status: Styled<&str> = "OK".green().bold();
/// let line = with_color_level(ColorLevel::Ansi16, || format!("[{status}]"));
/// assert_eq!(line, "[\x1b[1;32mOK\x1b[0m]");
///
/// // A width in the format spec pads the value, not the escapes.
/// let padded = with_color_level(ColorLevel::Ansi16, || format!("{:>4}", "x".red()));
/// assert_eq!(padded, "\x1b[31m   x\x1b[0m");
/// ```
///
/// # Which stream's colour level
///
/// A `Display` impl cannot see where its output is going, so it renders at
/// stdout's colour level. That is right for `println!`, `format!` and
/// [`paint`](Styled::paint), and it means `eprintln!("{}", x.red())` uses
/// **stdout's** level, not stderr's: if stdout is piped and stderr is a
/// terminal, the text arrives on stderr plain. To render at stderr's level,
/// use [`paint_err`](Styled::paint_err), `paint!(stderr, …)` or
/// `styled!(stderr, …)`.
///
/// # Nesting
///
/// A styled value does not scan what it wraps, and it ends with a full
/// reset. So `format!("{}", inner.red()).blue()` loses the blue after
/// `inner`. To nest styles, write a template: `paint!` and `styled!` merge
/// the styles of nested spans at compile time, as in
/// `styled!("{blue before {red {inner}} after}")`.
#[must_use = "Styled does nothing until it is displayed or painted"]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Styled<T> {
    pub(crate) inner: T,
    pub(crate) style: Style,
}

impl<T: fmt::Display> Styled<T> {
    pub(crate) const fn new(inner: T, style: Style) -> Self {
        Self { inner, style }
    }

    /// Print to stdout with a trailing newline.
    ///
    /// ```
    /// use spraypaint::Colorize;
    ///
    /// "done".green().paint();
    /// ```
    pub fn paint(&self) {
        println!("{self}");
    }

    /// Print to stdout without a trailing newline (flushes immediately).
    ///
    /// ```
    /// use spraypaint::Colorize;
    ///
    /// "Loading".yellow().paint_inline();
    /// "...".dim().paint_inline();
    /// " done".green().paint();
    /// ```
    pub fn paint_inline(&self) {
        print!("{self}");
        let _ = std::io::stdout().flush();
    }

    /// Print to stderr with a trailing newline, at stderr's colour level.
    ///
    /// Unlike `eprintln!("{}", self)`, which renders at stdout's level.
    ///
    /// ```
    /// use spraypaint::Colorize;
    ///
    /// "fatal: disk full".red().bold().paint_err();
    /// ```
    pub fn paint_err(&self) {
        let _scope = stderr_scope();
        eprintln!("{self}");
    }
}

impl<T: fmt::Display> fmt::Display for Styled<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ansi::write_open(f, &self.style)?;
        self.inner.fmt(f)?;
        ansi::write_close(f, &self.style)
    }
}

impl<T: fmt::Display> Styled<T> {
    /// Layer an additional [`Style`] on top of the current one: its colours
    /// override, its attributes are added.
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// const EMPHASIS: Style = Style::new().bold().underline();
    /// assert_eq!("x".red().style(EMPHASIS), EMPHASIS.red().apply("x"));
    /// ```
    pub fn style(mut self, extra: Style) -> Self {
        self.style = self.style.merge(extra);
        self
    }
}

#[cfg(test)]
mod tests;
