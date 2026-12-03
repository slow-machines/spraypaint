//! Color types: ANSI 16, Xterm 256, and 24-bit RGB.

mod convert;
mod named;
mod parse;
pub use parse::ParseColorError;

/// Standard 16-color ANSI palette.
///
/// Each variant is also a [`Color`] constant, such as [`Color::BRIGHT_RED`],
/// and converts into a [`Color`]:
///
/// ```
/// use spraypaint::{AnsiColor, Color};
///
/// assert_eq!(Color::from(AnsiColor::BrightRed), Color::BRIGHT_RED);
/// assert_eq!(Color::Ansi(AnsiColor::Red), Color::RED);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnsiColor {
    /// SGR 30/40
    Black,
    /// SGR 31/41
    Red,
    /// SGR 32/42
    Green,
    /// SGR 33/43
    Yellow,
    /// SGR 34/44
    Blue,
    /// SGR 35/45
    Magenta,
    /// SGR 36/46
    Cyan,
    /// SGR 37/47
    White,
    /// SGR 90/100
    BrightBlack,
    /// SGR 91/101
    BrightRed,
    /// SGR 92/102
    BrightGreen,
    /// SGR 93/103
    BrightYellow,
    /// SGR 94/104
    BrightBlue,
    /// SGR 95/105
    BrightMagenta,
    /// SGR 96/106
    BrightCyan,
    /// SGR 97/107
    BrightWhite,
}

impl AnsiColor {
    pub(crate) fn fg_code(self) -> u8 {
        match self {
            Self::Black => 30,
            Self::Red => 31,
            Self::Green => 32,
            Self::Yellow => 33,
            Self::Blue => 34,
            Self::Magenta => 35,
            Self::Cyan => 36,
            Self::White => 37,
            Self::BrightBlack => 90,
            Self::BrightRed => 91,
            Self::BrightGreen => 92,
            Self::BrightYellow => 93,
            Self::BrightBlue => 94,
            Self::BrightMagenta => 95,
            Self::BrightCyan => 96,
            Self::BrightWhite => 97,
        }
    }

    pub(crate) fn bg_code(self) -> u8 {
        self.fg_code() + 10
    }
}

/// Terminal color: ANSI 16, Xterm 256, or 24-bit RGB.
///
/// A colour is built from a named constant, a constructor or text, and is
/// downgraded to what the terminal can show when it is rendered.
///
/// ```
/// use spraypaint::{Color, Colorize, Style};
///
/// let named = Color::RED;
/// let rgb = Color::rgb(255, 87, 51);
/// let indexed = Color::xterm(202);
/// const BRAND: Color = Color::hex(0xff5733);
/// let parsed: Color = "#ff5733".parse().unwrap();
/// assert_eq!(parsed, BRAND);
/// assert_eq!(rgb, BRAND);
///
/// // A colour goes into a style as a foreground, a background or a
/// // gradient stop.
/// let style = Style::new().fg(named).bg(indexed);
/// assert_eq!(style, Style::new().red().on_xterm(202));
/// let _ = "sunset".gradient([named, rgb, indexed]);
/// ```
///
/// The enum is `#[non_exhaustive]`: a `match` on it needs a wildcard arm.
///
/// ```
/// use spraypaint::Color;
///
/// fn describe(color: Color) -> &'static str {
///     match color {
///         Color::Ansi(_) => "one of the 16 ANSI colours",
///         Color::Xterm(_) => "an index into the 256-colour palette",
///         Color::Rgb(..) => "24-bit",
///         _ => "something newer",
///     }
/// }
/// assert_eq!(describe(Color::xterm(202)), "an index into the 256-colour palette");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Color {
    /// Standard 16-color.
    Ansi(AnsiColor),
    /// Xterm palette index (0–255).
    Xterm(u8),
    /// 24-bit truecolor.
    Rgb(u8, u8, u8),
}

impl Color {
    /// 24-bit RGB.
    ///
    /// ```
    /// use spraypaint::Color;
    ///
    /// const ORANGE: Color = Color::rgb(255, 136, 0);
    /// assert_eq!(ORANGE, Color::Rgb(255, 136, 0));
    /// ```
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Color::Rgb(r, g, b)
    }

    /// Xterm 256-color palette index.
    ///
    /// ```
    /// use spraypaint::Color;
    ///
    /// const NAVY: Color = Color::xterm(17);
    /// assert_eq!(NAVY, Color::Xterm(17));
    /// ```
    pub const fn xterm(index: u8) -> Self {
        Color::Xterm(index)
    }

    /// 24-bit RGB from a `0xRRGGBB` value.
    ///
    /// Only the low 24 bits are used: anything above them is ignored, so
    /// `Color::hex(0xff6c5ce7)` is the same colour as `Color::hex(0x6c5ce7)`.
    /// To read a hex colour from text, parse it: `"#6c5ce7".parse::<Color>()`.
    ///
    /// ```
    /// use spraypaint::Color;
    ///
    /// const BRAND: Color = Color::hex(0x6c5ce7);
    /// assert_eq!(BRAND, Color::Rgb(0x6c, 0x5c, 0xe7));
    /// ```
    pub const fn hex(rgb: u32) -> Self {
        Color::Rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ansi_codes() {
        assert_eq!(AnsiColor::Red.fg_code(), 31);
        assert_eq!(AnsiColor::Red.bg_code(), 41);
        assert_eq!(AnsiColor::BrightBlue.fg_code(), 94);
    }
}
