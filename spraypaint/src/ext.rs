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

/// The doc example of the [`Colorize`] method for the style token `$token`.
macro_rules! token_example {
    ($token:ident) => {
        concat!(
            "\n\n```\nuse spraypaint::{Colorize, Style};\n\n",
            "let styled = \"x\".",
            stringify!($token),
            "();\n",
            "assert_eq!(styled, Style::new().",
            stringify!($token),
            "().apply(\"x\"));\n```",
        )
    };
}

/// Generates one [`Colorize`] method per style token in the table.
macro_rules! colorize_methods {
    (
        colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
        attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
    ) => {
        $(
            #[doc = concat!($doc, " foreground.", token_example!($fg))]
            fn $fg(self) -> Styled<Self> {
                self.style(Style::new().$fg())
            }
            #[doc = concat!($doc, " background.", token_example!($bg))]
            fn $bg(self) -> Styled<Self> {
                self.style(Style::new().$bg())
            }
        )*
        $(
            #[doc = concat!($attr_doc, ".", token_example!($attr))]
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
///
/// ```
/// use spraypaint::{ColorLevel, Colorize, with_color_level};
///
/// // Print directly...
/// "Warning".yellow().on_red().italic().paint();
/// 42_i32.green().bold().paint();
///
/// // ...or keep the value and format it later.
/// let status = true.cyan();
/// let line = with_color_level(ColorLevel::Ansi16, || format!("ready: {status}"));
/// assert_eq!(line, "ready: \x1b[36mtrue\x1b[0m");
/// ```
pub trait Colorize: fmt::Display + Sized {
    /// Wrap with a [`Style`].
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// const ERROR: Style = Style::new().red().bold();
    /// assert_eq!("failed".style(ERROR), "failed".red().bold());
    /// ```
    fn style(self, s: Style) -> Styled<Self> {
        Styled::new(self, s)
    }

    // Named colours, backgrounds and attributes: one method per style token.
    style_table!(colorize_methods);

    /// 24-bit RGB foreground.
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// assert_eq!("x".rgb(255, 87, 51), Style::new().rgb(255, 87, 51).apply("x"));
    /// ```
    fn rgb(self, r: u8, g: u8, b: u8) -> Styled<Self> {
        self.style(Style::new().rgb(r, g, b))
    }

    /// Foreground from a `0xRRGGBB` value, as in `.hex(0x6c5ce7)`. Only the
    /// low 24 bits are used; see [`Color::hex`].
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// assert_eq!("x".hex(0x6c5ce7), Style::new().hex(0x6c5ce7).apply("x"));
    /// ```
    fn hex(self, rgb: u32) -> Styled<Self> {
        self.style(Style::new().hex(rgb))
    }

    /// Xterm 256-color foreground (0–255).
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// assert_eq!("x".xterm(202), Style::new().xterm(202).apply("x"));
    /// ```
    fn xterm(self, idx: u8) -> Styled<Self> {
        self.style(Style::new().xterm(idx))
    }

    /// 24-bit RGB background.
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// assert_eq!("x".on_rgb(10, 20, 30), Style::new().on_rgb(10, 20, 30).apply("x"));
    /// ```
    fn on_rgb(self, r: u8, g: u8, b: u8) -> Styled<Self> {
        self.style(Style::new().on_rgb(r, g, b))
    }

    /// Background from a `0xRRGGBB` value, as in `.on_hex(0x6c5ce7)`. Only the
    /// low 24 bits are used; see [`Color::hex`].
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// assert_eq!("x".on_hex(0x0a141e), Style::new().on_hex(0x0a141e).apply("x"));
    /// ```
    fn on_hex(self, rgb: u32) -> Styled<Self> {
        self.style(Style::new().on_hex(rgb))
    }

    /// Xterm 256-color background (0–255).
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// assert_eq!("x".on_xterm(17), Style::new().on_xterm(17).apply("x"));
    /// ```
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
