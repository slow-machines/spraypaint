//! RGB values of the 16-colour and 256-colour palettes, so that any
//! [`Color`] can be a gradient stop.

use crate::color::{AnsiColor, Color};

/// Red, green and blue components.
pub(super) type Rgb = (u8, u8, u8);

/// The first 16 entries of the 256-colour palette.
const SYSTEM: [Rgb; 16] = [
    (0, 0, 0),
    (128, 0, 0),
    (0, 128, 0),
    (128, 128, 0),
    (0, 0, 128),
    (128, 0, 128),
    (0, 128, 128),
    (192, 192, 192),
    (128, 128, 128),
    (255, 0, 0),
    (0, 255, 0),
    (255, 255, 0),
    (0, 0, 255),
    (255, 0, 255),
    (0, 255, 255),
    (255, 255, 255),
];

pub(super) fn to_rgb(color: Color) -> Rgb {
    match color {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::Xterm(idx) => xterm256_to_rgb(idx),
        Color::Ansi(c) => ansi_to_rgb(c),
    }
}

fn xterm256_to_rgb(idx: u8) -> Rgb {
    match idx {
        0..=15 => SYSTEM[usize::from(idx)],
        16..=231 => cube_to_rgb(idx - 16),
        232..=255 => {
            let level = 8 + (idx - 232) * 10;
            (level, level, level)
        }
    }
}

/// A position in the 6×6×6 colour cube (0–215).
fn cube_to_rgb(v: u8) -> Rgb {
    let scale = |i: u8| if i == 0 { 0 } else { 55 + i * 40 };
    (scale(v / 36), scale((v % 36) / 6), scale(v % 6))
}

/// The SGR code carries one bit per channel: red 1, green 2, blue 4. Normal
/// colours use 0 and 170 for a channel, bright colours 85 and 255.
fn ansi_to_rgb(c: AnsiColor) -> Rgb {
    let code = c.fg_code();
    let (bits, off, on) = if code >= 90 {
        (code - 90, 85, 255)
    } else {
        (code - 30, 0, 170)
    };
    let channel = |bit: u8| if bits & bit == 0 { off } else { on };
    (channel(1), channel(2), channel(4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ansi_colours_keep_their_rgb_values() {
        let expected = [
            (Color::BLACK, (0, 0, 0)),
            (Color::RED, (170, 0, 0)),
            (Color::GREEN, (0, 170, 0)),
            (Color::YELLOW, (170, 170, 0)),
            (Color::BLUE, (0, 0, 170)),
            (Color::MAGENTA, (170, 0, 170)),
            (Color::CYAN, (0, 170, 170)),
            (Color::WHITE, (170, 170, 170)),
            (Color::BRIGHT_BLACK, (85, 85, 85)),
            (Color::BRIGHT_RED, (255, 85, 85)),
            (Color::BRIGHT_GREEN, (85, 255, 85)),
            (Color::BRIGHT_YELLOW, (255, 255, 85)),
            (Color::BRIGHT_BLUE, (85, 85, 255)),
            (Color::BRIGHT_MAGENTA, (255, 85, 255)),
            (Color::BRIGHT_CYAN, (85, 255, 255)),
            (Color::BRIGHT_WHITE, (255, 255, 255)),
        ];
        for (color, rgb) in expected {
            assert_eq!(to_rgb(color), rgb, "{color:?}");
        }
    }

    #[test]
    fn xterm_colours_keep_their_rgb_values() {
        assert_eq!(to_rgb(Color::Xterm(0)), (0, 0, 0));
        assert_eq!(to_rgb(Color::Xterm(7)), (192, 192, 192));
        assert_eq!(to_rgb(Color::Xterm(15)), (255, 255, 255));
        assert_eq!(to_rgb(Color::Xterm(16)), (0, 0, 0));
        assert_eq!(to_rgb(Color::Xterm(100)), (135, 135, 0));
        assert_eq!(to_rgb(Color::Xterm(231)), (255, 255, 255));
        assert_eq!(to_rgb(Color::Xterm(232)), (8, 8, 8));
        assert_eq!(to_rgb(Color::Xterm(255)), (238, 238, 238));
    }

    #[test]
    fn rgb_colours_pass_through() {
        assert_eq!(to_rgb(Color::Rgb(1, 2, 3)), (1, 2, 3));
    }
}
