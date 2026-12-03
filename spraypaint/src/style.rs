//! [`Style`]: composable foreground, background, and text attributes.

use crate::color::Color;
use crate::table::style_table;

mod attrs;
mod literal;
pub(crate) use attrs::Attrs;

/// Foreground + background + attributes bundle. `Copy` and composable.
///
/// A style is built once, in a `const` if wanted, and applied to any number
/// of values.
///
/// ```
/// use spraypaint::{ColorLevel, Style, with_color_level};
///
/// const ERROR: Style = Style::new().red().bold();
///
/// let line = with_color_level(ColorLevel::Ansi16, || ERROR.apply("failed").to_string());
/// assert_eq!(line, "\x1b[1;31mfailed\x1b[0m");
/// ```
#[must_use = "Style is a builder; assign or use the result"]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Style {
    pub(crate) fg: Option<Color>,
    pub(crate) bg: Option<Color>,
    pub(crate) attrs: Attrs,
}

impl Style {
    /// Empty style: applying it changes nothing.
    ///
    /// ```
    /// use spraypaint::{ColorLevel, Style, with_color_level};
    ///
    /// assert_eq!(Style::new(), Style::default());
    /// let text = with_color_level(ColorLevel::TrueColor, || Style::new().apply("x").to_string());
    /// assert_eq!(text, "x");
    /// ```
    pub const fn new() -> Self {
        Self {
            fg: None,
            bg: None,
            attrs: Attrs::NONE,
        }
    }

    /// Foreground color. A later foreground replaces an earlier one.
    ///
    /// ```
    /// use spraypaint::{Color, Style};
    ///
    /// let style = Style::new().fg(Color::RED).fg(Color::rgb(255, 136, 0));
    /// assert_eq!(style, Style::new().rgb(255, 136, 0));
    /// ```
    pub const fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Background color. A later background replaces an earlier one.
    ///
    /// ```
    /// use spraypaint::{Color, Style};
    ///
    /// let style = Style::new().bg(Color::xterm(17));
    /// assert_eq!(style, Style::new().on_xterm(17));
    /// ```
    pub const fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Overlay `other` onto `self` (colors override, attributes union).
    ///
    /// ```
    /// use spraypaint::Style;
    ///
    /// let base = Style::new().red().on_white().bold();
    /// let merged = base.merge(Style::new().blue().italic());
    /// assert_eq!(merged, Style::new().blue().on_white().bold().italic());
    /// ```
    pub const fn merge(mut self, other: Style) -> Self {
        if other.fg.is_some() {
            self.fg = other.fg;
        }
        if other.bg.is_some() {
            self.bg = other.bg;
        }
        self.attrs = self.attrs.union(other.attrs);
        self
    }

    /// Wrap `val` in a [`Styled<T>`](crate::Styled) with this style.
    ///
    /// ```
    /// use spraypaint::{Colorize, Style};
    ///
    /// const WARN: Style = Style::new().yellow().bold();
    /// assert_eq!(WARN.apply(42), 42.yellow().bold());
    /// WARN.apply("careful").paint();
    /// ```
    pub const fn apply<T: std::fmt::Display>(self, val: T) -> crate::styled::Styled<T> {
        crate::styled::Styled::new(val, self)
    }
}

/// The doc example of the named colour builder `$token`, which sets the
/// `$ground` (`fg` or `bg`) to `Color::$color`.
macro_rules! color_example {
    ($token:ident $ground:ident $color:ident) => {
        concat!(
            "\n\n```\nuse spraypaint::{Color, Style};\n\n",
            "const STYLE: Style = Style::new().",
            stringify!($token),
            "();\n",
            "assert_eq!(STYLE, Style::new().",
            stringify!($ground),
            "(Color::",
            stringify!($color),
            "));\n```",
        )
    };
}

/// The doc example of the attribute builder `$token`.
macro_rules! attr_example {
    ($token:ident) => {
        concat!(
            "\n\n```\nuse spraypaint::{Colorize, Style};\n\n",
            "const STYLE: Style = Style::new().",
            stringify!($token),
            "();\n",
            "assert_eq!(STYLE.apply(\"x\"), \"x\".",
            stringify!($token),
            "());\n```",
        )
    };
}

/// Generates the named colour, background and attribute builders from the
/// style token table.
macro_rules! style_methods {
    (
        colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
        attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
    ) => {
        impl Style {
            $(
                #[doc = concat!($doc, " foreground.", color_example!($fg fg $color))]
                pub const fn $fg(self) -> Self {
                    self.fg(Color::$color)
                }
                #[doc = concat!($doc, " background.", color_example!($bg bg $color))]
                pub const fn $bg(self) -> Self {
                    self.bg(Color::$color)
                }
            )*
            $(
                #[doc = concat!($attr_doc, ".", attr_example!($attr))]
                pub const fn $attr(mut self) -> Self {
                    self.attrs = self.attrs.union(Attrs::$flag);
                    self
                }
            )*
        }
    };
}
style_table!(style_methods);

#[cfg(test)]
mod tests;
