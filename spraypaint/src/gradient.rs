//! Per-character color gradient rendering.

use std::fmt;
use std::io::Write as _;

use crate::ansi;
use crate::color::Color;
use crate::detect::ColorLevel;
use crate::detect::stream::stderr_scope;
use crate::style::Style;
use crate::table::style_table;

mod interpolate;
mod palette;

/// Text whose foreground colour changes from one stop to the next, one `char`
/// at a time.
///
/// Created with [`Colorize::gradient`](crate::Colorize::gradient) or
/// [`Gradient::new`]. Any number of stops is valid: none leaves the text
/// plain and one colours it solid.
///
/// ```
/// use spraypaint::{Color, Colorize};
///
/// "Sunset".gradient([Color::RED, Color::YELLOW, Color::MAGENTA]).bold().paint();
/// ```
///
/// Each character's colour is downgraded to the colour level like any other
/// colour: stdout's level, except in [`paint_err`](Gradient::paint_err). The
/// exact colours between stops are not part of the API contract.
#[must_use = "Gradient does nothing until it is displayed or painted"]
#[derive(Debug, Clone, PartialEq)]
pub struct Gradient {
    text: String,
    stops: Vec<Color>,
    base_style: Style,
}

impl Gradient {
    /// A gradient across `text` through `stops`, in order.
    ///
    /// ```
    /// use spraypaint::{Color, ColorLevel, Gradient, with_color_level};
    ///
    /// let stops = [Color::rgb(255, 0, 0), Color::rgb(0, 0, 255)];
    /// let gradient = Gradient::new("ab", stops);
    /// let text = with_color_level(ColorLevel::TrueColor, || gradient.to_string());
    /// assert_eq!(text, "\x1b[38;2;255;0;0ma\x1b[0m\x1b[38;2;0;0;255mb\x1b[0m");
    ///
    /// // No stops: plain text. No colour level: plain text.
    /// assert_eq!(Gradient::new("ab", []).to_string(), "ab");
    /// assert_eq!(with_color_level(ColorLevel::Off, || gradient.to_string()), "ab");
    /// ```
    pub fn new(text: impl Into<String>, stops: impl IntoIterator<Item = Color>) -> Self {
        Self {
            text: text.into(),
            stops: stops.into_iter().collect(),
            base_style: Style::new(),
        }
    }

    /// Layer a [`Style`] under the gradient. The gradient stays the
    /// foreground: it replaces the style's foreground colour wherever the
    /// gradient has a colour.
    ///
    /// ```
    /// use spraypaint::{Color, Gradient, Style};
    ///
    /// const PANEL: Style = Style::new().on_black().bold();
    /// let styled = Gradient::new("title", [Color::CYAN, Color::MAGENTA]).style(PANEL);
    /// let chained = Gradient::new("title", [Color::CYAN, Color::MAGENTA]).on_black().bold();
    /// assert_eq!(styled, chained);
    /// ```
    pub fn style(mut self, style: Style) -> Self {
        self.base_style = self.base_style.merge(style);
        self
    }

    /// Print to stdout with a trailing newline.
    ///
    /// ```
    /// use spraypaint::{Color, Colorize};
    ///
    /// "Red to Cyan".gradient([Color::RED, Color::CYAN]).paint();
    /// ```
    pub fn paint(&self) {
        println!("{self}");
    }

    /// Print to stdout without a trailing newline (flushes immediately).
    ///
    /// ```
    /// use spraypaint::{Color, Colorize};
    ///
    /// "Loading".gradient([Color::YELLOW, Color::GREEN]).paint_inline();
    /// println!(" done");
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
    /// use spraypaint::{Color, Colorize};
    ///
    /// "fatal".gradient([Color::RED, Color::MAGENTA]).bold().paint_err();
    /// ```
    pub fn paint_err(&self) {
        let _scope = stderr_scope();
        eprintln!("{self}");
    }

    /// The style of the character at `t` (0.0 = first, 1.0 = last).
    fn style_at(&self, t: f32) -> Style {
        match interpolate::color_at(&self.stops, t) {
            Some(color) => self.base_style.fg(color),
            None => self.base_style,
        }
    }
}

/// The doc example of the [`Gradient`] method for the style token `$token`.
macro_rules! token_example {
    ($token:ident) => {
        concat!(
            "\n\n```\nuse spraypaint::{Color, Gradient, Style};\n\n",
            "let plain = Gradient::new(\"x\", [Color::RED, Color::BLUE]);\n",
            "let styled = plain.clone().",
            stringify!($token),
            "();\n",
            "assert_eq!(styled, plain.style(Style::new().",
            stringify!($token),
            "()));\n```",
        )
    };
}

/// Generates one [`Gradient`] method per background and attribute style
/// token in the table. Foreground tokens are skipped: the gradient is the
/// foreground.
macro_rules! gradient_methods {
    (
        colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
        attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
    ) => {
        impl Gradient {
            $(
                #[doc = concat!($doc, " background.", token_example!($bg))]
                pub fn $bg(self) -> Self {
                    self.style(Style::new().$bg())
                }
            )*
            $(
                #[doc = concat!($attr_doc, ".", token_example!($attr))]
                pub fn $attr(self) -> Self {
                    self.style(Style::new().$attr())
                }
            )*
        }
    };
}
style_table!(gradient_methods);

impl fmt::Display for Gradient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if crate::detect::render_level() == ColorLevel::Off {
            return f.write_str(&self.text);
        }
        let last = self.text.chars().count().saturating_sub(1);
        for (i, ch) in self.text.chars().enumerate() {
            let t = if last == 0 {
                0.0
            } else {
                i as f32 / last as f32
            };
            let style = self.style_at(t);
            ansi::write_open(f, &style)?;
            write!(f, "{ch}")?;
            ansi::write_close(f, &style)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
