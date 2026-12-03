//! Chaining methods on [`Styled`].
//!
//! These are inherent methods so that chaining updates the style in place
//! instead of nesting `Styled<Styled<T>>` through the blanket
//! [`Colorize`](crate::Colorize) impl.

use std::fmt;

use crate::styled::Styled;
use crate::table::style_table;

/// Generates one [`Styled`] method per style token in the table.
macro_rules! styled_methods {
    (
        colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
        attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
    ) => {
        impl<T: fmt::Display> Styled<T> {
            $(
                #[doc = concat!($doc, " foreground.")]
                pub fn $fg(mut self) -> Self {
                    self.style = self.style.$fg();
                    self
                }
                #[doc = concat!($doc, " background.")]
                pub fn $bg(mut self) -> Self {
                    self.style = self.style.$bg();
                    self
                }
            )*
            $(
                #[doc = concat!($attr_doc, ".")]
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
    pub fn rgb(mut self, r: u8, g: u8, b: u8) -> Self {
        self.style = self.style.rgb(r, g, b);
        self
    }
    /// RGB background.
    pub fn on_rgb(mut self, r: u8, g: u8, b: u8) -> Self {
        self.style = self.style.on_rgb(r, g, b);
        self
    }
    /// Foreground from a `0xRRGGBB` value; see [`Color::hex`](crate::Color::hex).
    pub fn hex(mut self, rgb: u32) -> Self {
        self.style = self.style.hex(rgb);
        self
    }
    /// Background from a `0xRRGGBB` value; see [`Color::hex`](crate::Color::hex).
    pub fn on_hex(mut self, rgb: u32) -> Self {
        self.style = self.style.on_hex(rgb);
        self
    }
    /// Foreground from the xterm 256-colour palette.
    pub fn xterm(mut self, index: u8) -> Self {
        self.style = self.style.xterm(index);
        self
    }
    /// Background from the xterm 256-colour palette.
    pub fn on_xterm(mut self, index: u8) -> Self {
        self.style = self.style.on_xterm(index);
        self
    }
}
