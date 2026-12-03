//! [`Style`] builders that take a colour as a number: `rgb`, `hex` and
//! `xterm`, and each after `on_` for the background.
//!
//! These are the methods the template's colour literal tokens expand to.

use super::Style;
use crate::color::Color;

impl Style {
    /// Foreground from RGB.
    ///
    /// ```
    /// use spraypaint::{Color, Style};
    ///
    /// const STYLE: Style = Style::new().rgb(255, 136, 0);
    /// assert_eq!(STYLE, Style::new().fg(Color::Rgb(255, 136, 0)));
    /// ```
    pub const fn rgb(self, r: u8, g: u8, b: u8) -> Self {
        self.fg(Color::Rgb(r, g, b))
    }

    /// Foreground from a `0xRRGGBB` value. Only the low 24 bits are used;
    /// see [`Color::hex`].
    ///
    /// ```
    /// use spraypaint::{Color, Style};
    ///
    /// const STYLE: Style = Style::new().hex(0xff8800);
    /// assert_eq!(STYLE, Style::new().fg(Color::Rgb(255, 136, 0)));
    /// ```
    pub const fn hex(self, rgb: u32) -> Self {
        self.fg(Color::hex(rgb))
    }

    /// Foreground from the xterm 256-colour palette.
    ///
    /// ```
    /// use spraypaint::{Color, Style};
    ///
    /// const STYLE: Style = Style::new().xterm(208);
    /// assert_eq!(STYLE, Style::new().fg(Color::Xterm(208)));
    /// ```
    pub const fn xterm(self, index: u8) -> Self {
        self.fg(Color::Xterm(index))
    }

    /// Background from RGB.
    ///
    /// ```
    /// use spraypaint::{Color, Style};
    ///
    /// const STYLE: Style = Style::new().on_rgb(10, 20, 30);
    /// assert_eq!(STYLE, Style::new().bg(Color::Rgb(10, 20, 30)));
    /// ```
    pub const fn on_rgb(self, r: u8, g: u8, b: u8) -> Self {
        self.bg(Color::Rgb(r, g, b))
    }

    /// Background from a `0xRRGGBB` value. Only the low 24 bits are used;
    /// see [`Color::hex`].
    ///
    /// ```
    /// use spraypaint::{Color, Style};
    ///
    /// const STYLE: Style = Style::new().on_hex(0x0a141e);
    /// assert_eq!(STYLE, Style::new().bg(Color::Rgb(10, 20, 30)));
    /// ```
    pub const fn on_hex(self, rgb: u32) -> Self {
        self.bg(Color::hex(rgb))
    }

    /// Background from the xterm 256-colour palette.
    ///
    /// ```
    /// use spraypaint::{Color, Style};
    ///
    /// const STYLE: Style = Style::new().on_xterm(17);
    /// assert_eq!(STYLE, Style::new().bg(Color::Xterm(17)));
    /// ```
    pub const fn on_xterm(self, index: u8) -> Self {
        self.bg(Color::Xterm(index))
    }
}
