//! `Styled<T>` — wraps a value with a [`Style`], emitting ANSI on display.

use std::fmt;
use std::io::Write as _;

use crate::ansi;
use crate::style::Style;

/// A `Display` value paired with a [`Style`]. ANSI codes are emitted lazily
/// in the [`fmt::Display`] impl — no allocation until formatted.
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
    pub fn paint(&self) {
        println!("{self}");
    }

    /// Print to stdout without a trailing newline (flushes immediately).
    pub fn paint_inline(&self) {
        print!("{self}");
        let _ = std::io::stdout().flush();
    }

    /// Print to stderr with a trailing newline.
    pub fn paint_err(&self) {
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
mod tests {
    use std::sync::{Mutex, MutexGuard};

    use super::*;
    use crate::detect::{ColorLevel, set_color_level};

    // The colour level is process-wide; the lock stops these tests racing.
    static LEVEL_LOCK: Mutex<()> = Mutex::new(());

    fn at(level: ColorLevel) -> MutexGuard<'static, ()> {
        let guard = LEVEL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_color_level(level);
        guard
    }

    #[test]
    fn display_contains_reset() {
        let _guard = at(ColorLevel::TrueColor);
        let s = Style::new().red().bold().apply("hello");
        let rendered = s.to_string();
        assert!(rendered.contains("\x1b["), "should contain escape");
        assert!(rendered.contains("\x1b[0m"), "should contain reset");
        assert!(rendered.contains("hello"), "should contain text");
    }

    #[test]
    fn no_color_strips_ansi() {
        let _guard = at(ColorLevel::None);
        let s = Style::new().red().bold().apply("hello");
        let rendered = s.to_string();
        assert_eq!(rendered, "hello");
    }
}
