//! [`Colorize`] extension trait — adds styling methods to any [`fmt::Display`] type.
//!
//! ```
//! use spraypaint::Colorize;
//!
//! "Hello world".green().bold().paint();
//! "Warning".yellow().on_red().italic().paint();
//! ```

use std::fmt;

use crate::color::Color;
use crate::gradient::Gradient;
use crate::style::Style;
use crate::styled::Styled;
use crate::table::style_table;

/// Generates one [`Colorize`] method per style token in the table.
macro_rules! colorize_methods {
    (
        colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
        attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
    ) => {
        $(
            #[doc = concat!($doc, " foreground.")]
            fn $fg(self) -> Styled<Self> {
                self.style(Style::new().$fg())
            }
            #[doc = concat!($doc, " background.")]
            fn $bg(self) -> Styled<Self> {
                self.style(Style::new().$bg())
            }
        )*
        $(
            #[doc = concat!($attr_doc, ".")]
            fn $attr(self) -> Styled<Self> {
                self.style(Style::new().$attr())
            }
        )*
    };
}

/// Adds terminal styling to any [`fmt::Display`] type via a blanket impl.
///
/// Returns [`Styled<Self>`] (or [`Gradient`] for `.gradient()`), both of which
/// implement `Display` and expose `.paint()` for direct output.
pub trait Colorize: fmt::Display + Sized {
    /// Wrap with a [`Style`].
    fn style(self, s: Style) -> Styled<Self> {
        Styled::new(self, s)
    }

    // Named colours, backgrounds and attributes: one method per style token.
    style_table!(colorize_methods);

    /// 24-bit RGB foreground.
    fn rgb(self, r: u8, g: u8, b: u8) -> Styled<Self> {
        self.style(Style::new().rgb(r, g, b))
    }

    /// Foreground from a `0xRRGGBB` value, as in `.hex(0x6c5ce7)`. Only the
    /// low 24 bits are used; see [`Color::hex`].
    fn hex(self, rgb: u32) -> Styled<Self> {
        self.style(Style::new().hex(rgb))
    }

    /// Xterm 256-color foreground (0–255).
    fn xterm(self, idx: u8) -> Styled<Self> {
        self.style(Style::new().xterm(idx))
    }

    /// 24-bit RGB background.
    fn on_rgb(self, r: u8, g: u8, b: u8) -> Styled<Self> {
        self.style(Style::new().on_rgb(r, g, b))
    }

    /// Background from a `0xRRGGBB` value, as in `.on_hex(0x6c5ce7)`. Only the
    /// low 24 bits are used; see [`Color::hex`].
    fn on_hex(self, rgb: u32) -> Styled<Self> {
        self.style(Style::new().on_hex(rgb))
    }

    /// Xterm 256-color background (0–255).
    fn on_xterm(self, idx: u8) -> Styled<Self> {
        self.style(Style::new().on_xterm(idx))
    }

    // Gradient

    /// Colour gradient through `stops` across the displayed characters.
    ///
    /// Any number of stops is valid: none leaves the text plain and one
    /// colours it solid.
    ///
    /// ```
    /// use spraypaint::{Color, Colorize};
    ///
    /// "Red to Cyan".gradient([Color::RED, Color::CYAN]).paint();
    /// ```
    fn gradient(self, stops: impl IntoIterator<Item = Color>) -> Gradient {
        Gradient::new(self.to_string(), stops)
    }
}

impl<T: fmt::Display> Colorize for T {}
