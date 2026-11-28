//! Downgrade: mapping a colour to its nearest equivalent at a lower colour
//! level.

use crate::color::{AnsiColor, Color};
use crate::detect::ColorLevel;

/// The 16 ANSI colours by palette index; a colour's bright variant sits 8
/// places after it.
const ANSI16: [AnsiColor; 16] = [
    AnsiColor::Black,
    AnsiColor::Red,
    AnsiColor::Green,
    AnsiColor::Yellow,
    AnsiColor::Blue,
    AnsiColor::Magenta,
    AnsiColor::Cyan,
    AnsiColor::White,
    AnsiColor::BrightBlack,
    AnsiColor::BrightRed,
    AnsiColor::BrightGreen,
    AnsiColor::BrightYellow,
    AnsiColor::BrightBlue,
    AnsiColor::BrightMagenta,
    AnsiColor::BrightCyan,
    AnsiColor::BrightWhite,
];

/// `color` as the nearest colour that `level` can show.
pub(crate) fn downgrade(color: Color, level: ColorLevel) -> Color {
    match color {
        Color::Rgb(r, g, b) if level < ColorLevel::Ansi256 => Color::Ansi(rgb_to_ansi16(r, g, b)),
        Color::Rgb(r, g, b) if level < ColorLevel::TrueColor => {
            Color::Xterm(rgb_to_xterm256(r, g, b))
        }
        Color::Xterm(idx) if level < ColorLevel::Ansi256 => Color::Ansi(xterm_to_ansi16(idx)),
        other => other,
    }
}

fn xterm_to_ansi16(idx: u8) -> AnsiColor {
    let light = match idx {
        0..=15 => return ANSI16[usize::from(idx)],
        16..=231 => cube_brightness(idx - 16) > 10,
        232..=255 => idx > 243,
    };
    if light {
        AnsiColor::White
    } else {
        AnsiColor::Black
    }
}

/// Weighted sum of the three channel steps of a 6x6x6 colour cube entry.
fn cube_brightness(v: u8) -> u8 {
    (v / 36) * 4 + ((v % 36) / 6) * 2 + (v % 6)
}

fn rgb_to_xterm256(r: u8, g: u8, b: u8) -> u8 {
    let avg = (r as u16 + g as u16 + b as u16) / 3;
    if (r as i16 - avg as i16).abs() < 8
        && (g as i16 - avg as i16).abs() < 8
        && (b as i16 - avg as i16).abs() < 8
        && avg < 248
        && avg > 7
    {
        let gs = ((avg - 8) as f32 / 247.0 * 24.0).round() as u8;
        return 232 + gs.min(23);
    }
    let ri = ((r as f32 / 255.0) * 5.0).round() as u8;
    let gi = ((g as f32 / 255.0) * 5.0).round() as u8;
    let bi = ((b as f32 / 255.0) * 5.0).round() as u8;
    16 + 36 * ri + 6 * gi + bi
}

fn rgb_to_ansi16(r: u8, g: u8, b: u8) -> AnsiColor {
    let bright = (r as u16 + g as u16 + b as u16) > 382;
    let is_gray = (r as i16 - g as i16).abs() < 32 && (g as i16 - b as i16).abs() < 32;
    let dim = if is_gray {
        AnsiColor::BrightBlack
    } else {
        dominant_hue(r, g, b)
    };
    match (bright, is_gray) {
        (false, _) => dim,
        (true, true) => AnsiColor::White,
        (true, false) => ANSI16[dim as usize + 8],
    }
}

/// The non-bright ANSI colour nearest the hue of a colour that is not gray.
fn dominant_hue(r: u8, g: u8, b: u8) -> AnsiColor {
    let secondary = |channel: u8, mixed, pure| if channel > 100 { mixed } else { pure };
    if r > g && r > b {
        secondary(g, AnsiColor::Yellow, AnsiColor::Red)
    } else if g > r && g > b {
        secondary(b, AnsiColor::Cyan, AnsiColor::Green)
    } else if b > r && b > g {
        secondary(r, AnsiColor::Magenta, AnsiColor::Blue)
    } else {
        AnsiColor::Blue
    }
}

#[cfg(test)]
mod tests;
