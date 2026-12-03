//! Chaining methods on [`Styled`].
//!
//! These are inherent methods so that chaining updates the style in place
//! instead of nesting `Styled<Styled<T>>` through the blanket
//! [`Colorize`](crate::Colorize) impl.

use std::fmt;

use crate::styled::Styled;
use crate::table::style_table;

/// The doc example of the [`Styled`] method for the style token `$token`.
macro_rules! token_example {
    ($token:ident) => {
        concat!(
            "\n\n```\nuse spraypaint::Style;\n\n",
            "let styled = Style::new().apply(\"x\").",
            stringify!($token),
            "();\n",
            "assert_eq!(styled, Style::new().",
            stringify!($token),
            "().apply(\"x\"));\n```",
        )
    };
}

/// Generates one [`Styled`] method per style token in the table.
macro_rules! styled_methods {
    (
        colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
        attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
    ) => {
        impl<T: fmt::Display> Styled<T> {
            $(
                #[doc = concat!($doc, " foreground.", token_example!($fg))]
                pub fn $fg(mut self) -> Self {
                    self.style = self.style.$fg();
                    self
                }
                #[doc = concat!($doc, " background.", token_example!($bg))]
                pub fn $bg(mut self) -> Self {
                    self.style = self.style.$bg();
                    self
                }
            )*
            $(
                #[doc = concat!($attr_doc, ".", token_example!($attr))]
                pub fn $attr(mut self) -> Self {
                    self.style = self.style.$attr();
                    self
                }
            )*
        }
    };
}
style_table!(styled_methods);

impl<T: fmt::Display> Styled<T> {
    /// RGB foreground.
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// let styled = "x".bold().rgb(255, 87, 51);
    /// assert_eq!(styled, Style::new().bold().rgb(255, 87, 51).apply("x"));
    /// ```
    pub fn rgb(mut self, r: u8, g: u8, b: u8) -> Self {
        self.style = self.style.rgb(r, g, b);
        self
    }
    /// RGB background.
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// let styled = "x".bold().on_rgb(10, 20, 30);
    /// assert_eq!(styled, Style::new().bold().on_rgb(10, 20, 30).apply("x"));
    /// ```
    pub fn on_rgb(mut self, r: u8, g: u8, b: u8) -> Self {
        self.style = self.style.on_rgb(r, g, b);
        self
    }
    /// Foreground from a `0xRRGGBB` value; see [`Color::hex`](crate::Color::hex).
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// let styled = "x".bold().hex(0x6c5ce7);
    /// assert_eq!(styled, Style::new().bold().hex(0x6c5ce7).apply("x"));
    /// ```
    pub fn hex(mut self, rgb: u32) -> Self {
        self.style = self.style.hex(rgb);
        self
    }
    /// Background from a `0xRRGGBB` value; see [`Color::hex`](crate::Color::hex).
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// let styled = "x".bold().on_hex(0x0a141e);
    /// assert_eq!(styled, Style::new().bold().on_hex(0x0a141e).apply("x"));
    /// ```
    pub fn on_hex(mut self, rgb: u32) -> Self {
        self.style = self.style.on_hex(rgb);
        self
    }
    /// Foreground from the xterm 256-colour palette.
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// let styled = "x".bold().xterm(202);
    /// assert_eq!(styled, Style::new().bold().xterm(202).apply("x"));
    /// ```
    pub fn xterm(mut self, index: u8) -> Self {
        self.style = self.style.xterm(index);
        self
    }
    /// Background from the xterm 256-colour palette.
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// let styled = "x".bold().on_xterm(17);
    /// assert_eq!(styled, Style::new().bold().on_xterm(17).apply("x"));
    /// ```
    pub fn on_xterm(mut self, index: u8) -> Self {
        self.style = self.style.on_xterm(index);
        self
    }
}
