//! [`Style`]: composable foreground, background, and text attributes.

use crate::color::Color;
use crate::table::style_table;

mod attrs;
pub(crate) use attrs::Attrs;

/// Foreground + background + attributes bundle. `Copy` and composable.
///
/// ```
/// use spraypaint::{Style, Color};
/// let s = Style::new().fg(Color::RED).bold().underline();
/// ```
#[must_use = "Style is a builder; assign or use the result"]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Style {
    pub(crate) fg: Option<Color>,
    pub(crate) bg: Option<Color>,
    pub(crate) attrs: Attrs,
}

impl Style {
    /// Empty style.
    pub const fn new() -> Self {
        Self {
            fg: None,
            bg: None,
            attrs: Attrs::NONE,
        }
    }

    /// Foreground color.
    pub const fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Background color.
    pub const fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Foreground from RGB.
    pub const fn rgb(self, r: u8, g: u8, b: u8) -> Self {
        self.fg(Color::Rgb(r, g, b))
    }

    /// Foreground from hex (`#RRGGBB` or `#RGB`). No-op on invalid input
    /// (debug-asserts in dev builds).
    pub fn hex(self, hex: &str) -> Self {
        if let Some(c) = Color::from_hex(hex) {
            self.fg(c)
        } else {
            debug_assert!(false, "invalid hex color: {hex}");
            self
        }
    }

    /// Background from RGB.
    pub const fn on_rgb(self, r: u8, g: u8, b: u8) -> Self {
        self.bg(Color::Rgb(r, g, b))
    }

    /// Background from hex. Same no-op/assert behavior as [`hex`](Self::hex).
    pub fn on_hex(self, hex: &str) -> Self {
        if let Some(c) = Color::from_hex(hex) {
            self.bg(c)
        } else {
            debug_assert!(false, "invalid hex color: {hex}");
            self
        }
    }

    /// Overlay `other` onto `self` (colors override, attributes union).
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
    pub const fn apply<T: std::fmt::Display>(self, val: T) -> crate::styled::Styled<T> {
        crate::styled::Styled::new(val, self)
    }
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
                #[doc = concat!($doc, " foreground.")]
                pub const fn $fg(self) -> Self {
                    self.fg(Color::$color)
                }
                #[doc = concat!($doc, " background.")]
                pub const fn $bg(self) -> Self {
                    self.bg(Color::$color)
                }
            )*
            $(
                #[doc = concat!($attr_doc, ".")]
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
