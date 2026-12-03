//! Parsing a [`Color`] from text.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use super::Color;

/// The error returned when text does not parse into a [`Color`].
///
/// It is opaque: read it through [`Display`](fmt::Display). Detail may be
/// added later without a breaking change.
///
/// ```
/// use spraypaint::{Color, ParseColorError};
///
/// let parsed: Result<Color, ParseColorError> = "#6c5ce".parse();
/// let error: Box<dyn std::error::Error> = parsed.unwrap_err().into();
/// assert!(error.to_string().contains("hex colour"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseColorError {
    _private: (),
}

impl fmt::Display for ParseColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid hex colour: expected `#rgb` or `#rrggbb`")
    }
}

impl Error for ParseColorError {}

/// Parses a hex colour: `#rgb` or `#rrggbb`, with or without the `#`, in
/// either case. Nothing else is accepted, and no input panics.
///
/// ```
/// use spraypaint::Color;
///
/// assert_eq!("#6c5ce7".parse(), Ok(Color::Rgb(0x6c, 0x5c, 0xe7)));
/// assert_eq!("f00".parse(), Ok(Color::Rgb(255, 0, 0)));
/// assert!("#xyz".parse::<Color>().is_err());
/// ```
impl FromStr for Color {
    type Err = ParseColorError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits = text.strip_prefix('#').unwrap_or(text);
        hex_value(digits)
            .map(Color::hex)
            .ok_or(ParseColorError { _private: () })
    }
}

/// The `0xRRGGBB` value of three or six hex digits.
fn hex_value(digits: &str) -> Option<u32> {
    // `from_str_radix` alone would accept a leading `+`.
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok();
    match digits.len() {
        6 => value,
        3 => value.map(double_digits),
        _ => None,
    }
}

/// Widens `0xRGB` to `0xRRGGBB`.
fn double_digits(short: u32) -> u32 {
    let (r, g, b) = ((short >> 8) & 0xf, (short >> 4) & 0xf, short & 0xf);
    ((r << 16) | (g << 8) | b) * 0x11
}
