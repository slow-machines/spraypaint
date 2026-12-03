//! Conversions into [`Color`].
//!
//! This module also carries the `compile_fail` doc-tests for the parts of the
//! public types' contract that only a failed build can show.
//!
//! `Color` is `#[non_exhaustive]`, so a `match` needs a wildcard arm:
//!
//! ```compile_fail,E0004
//! use spraypaint::Color;
//! match Color::RED {
//!     Color::Ansi(_) | Color::Xterm(_) | Color::Rgb(..) => {}
//! }
//! ```
//!
//! `Styled::and` was renamed to `Styled::style`:
//!
//! ```compile_fail,E0599
//! use spraypaint::{Colorize, Style};
//! let _ = "x".red().and(Style::new().bold());
//! ```
//!
//! `Style`, `Styled` and `Gradient` are `#[must_use]`. Each of these builds
//! a value and drops it:
//!
//! ```compile_fail
//! #![deny(unused_must_use)]
//! spraypaint::Style::new().bold();
//! ```
//! ```compile_fail
//! #![deny(unused_must_use)]
//! use spraypaint::Colorize;
//! "x".red();
//! ```
//! ```compile_fail
//! #![deny(unused_must_use)]
//! use spraypaint::{Color, Colorize};
//! "x".gradient([Color::RED, Color::BLUE]);
//! ```
//!
//! The same statements build once the value is used:
//!
//! ```
//! #![deny(unused_must_use)]
//! use spraypaint::{Color, Colorize, Style};
//! let _ = Style::new().bold();
//! let _ = "x".red();
//! let _ = "x".gradient([Color::RED, Color::BLUE]);
//! ```

use super::{AnsiColor, Color};

impl From<AnsiColor> for Color {
    /// One of the sixteen ANSI colours.
    ///
    /// ```
    /// use spraypaint::{AnsiColor, Color};
    ///
    /// assert_eq!(Color::from(AnsiColor::Green), Color::GREEN);
    /// ```
    fn from(color: AnsiColor) -> Self {
        Color::Ansi(color)
    }
}

impl From<(u8, u8, u8)> for Color {
    /// A 24-bit colour from `(red, green, blue)`.
    ///
    /// ```
    /// use spraypaint::Color;
    ///
    /// let orange: Color = (255, 136, 0).into();
    /// assert_eq!(orange, Color::rgb(255, 136, 0));
    /// ```
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Color::Rgb(r, g, b)
    }
}
