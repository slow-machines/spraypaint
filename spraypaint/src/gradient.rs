//! Per-character color gradient rendering.

use std::fmt;
use std::io::Write as _;

use crate::ansi;
use crate::color::Color;
use crate::detect::ColorLevel;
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
/// colour. The exact colours between stops are not part of the API contract.
#[must_use = "Gradient does nothing until it is displayed or painted"]
#[derive(Debug, Clone, PartialEq)]
pub struct Gradient {
    text: String,
    stops: Vec<Color>,
    base_style: Style,
}

impl Gradient {
    /// A gradient across `text` through `stops`, in order.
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
    pub fn style(mut self, style: Style) -> Self {
        self.base_style = self.base_style.merge(style);
        self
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

    /// The style of the character at `t` (0.0 = first, 1.0 = last).
    fn style_at(&self, t: f32) -> Style {
        match interpolate::color_at(&self.stops, t) {
            Some(color) => self.base_style.fg(color),
            None => self.base_style,
        }
    }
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
                #[doc = concat!($doc, " background.")]
                pub fn $bg(self) -> Self {
                    self.style(Style::new().$bg())
                }
            )*
            $(
                #[doc = concat!($attr_doc, ".")]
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
        if crate::detect::color_level() == ColorLevel::None {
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
mod tests {
    use super::*;

    /// Generates the test that calls every background and attribute style
    /// token on [`Gradient`].
    macro_rules! parity_tests {
        (
            colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
            attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
        ) => {
            #[test]
            fn every_background_and_attribute_token_is_a_method() {
                let plain = || Gradient::new("x", []);
                $(assert_eq!(plain().$bg().base_style, Style::new().$bg());)*
                $(assert_eq!(plain().$attr().base_style, Style::new().$attr());)*
            }
        };
    }
    style_table!(parity_tests);

    #[test]
    fn style_merges_onto_earlier_styles() {
        let gradient = Gradient::new("x", []).bold().style(Style::new().on_red());
        assert_eq!(gradient.base_style, Style::new().bold().on_red());
    }
}
