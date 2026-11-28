//! The colour of a gradient at a position along it.

use super::palette::to_rgb;
use crate::color::Color;

/// The colour at `t` (0.0 = first stop, 1.0 = last stop).
///
/// Total: no stops give no colour, and one stop gives that colour unchanged.
pub(super) fn color_at(stops: &[Color], t: f32) -> Option<Color> {
    match stops {
        [] => None,
        [only] => Some(*only),
        _ => Some(interpolate(stops, t)),
    }
}

/// Linear interpolation in RGB. Needs at least two stops.
fn interpolate(stops: &[Color], t: f32) -> Color {
    let segments = stops.len() - 1;
    let scaled = t * segments as f32;
    let segment = (scaled.floor() as usize).min(segments - 1);
    let local_t = scaled - segment as f32;

    let a = to_rgb(stops[segment]);
    let b = to_rgb(stops[segment + 1]);

    let r = lerp(a.0, b.0, local_t);
    let g = lerp(a.1, b.1, local_t);
    let bl = lerp(a.2, b.2, local_t);

    Color::Rgb(r, g, bl)
}

fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolate_midpoint() {
        let stops = vec![Color::Rgb(0, 0, 0), Color::Rgb(100, 200, 50)];
        let mid = interpolate(&stops, 0.5);
        assert_eq!(mid, Color::Rgb(50, 100, 25));
    }

    #[test]
    fn interpolate_start_end() {
        let stops = vec![Color::Rgb(255, 0, 0), Color::Rgb(0, 0, 255)];
        assert_eq!(interpolate(&stops, 0.0), Color::Rgb(255, 0, 0));
        assert_eq!(interpolate(&stops, 1.0), Color::Rgb(0, 0, 255));
    }

    #[test]
    fn multi_stop_three_colors() {
        let stops = vec![
            Color::Rgb(255, 0, 0),
            Color::Rgb(0, 255, 0),
            Color::Rgb(0, 0, 255),
        ];
        let c = interpolate(&stops, 0.25);
        assert_eq!(c, Color::Rgb(128, 128, 0));
    }

    #[test]
    fn no_stops_have_no_colour() {
        assert_eq!(color_at(&[], 0.0), None);
        assert_eq!(color_at(&[], 1.0), None);
    }

    #[test]
    fn one_stop_is_that_colour_everywhere() {
        assert_eq!(color_at(&[Color::RED], 0.0), Some(Color::RED));
        assert_eq!(color_at(&[Color::Xterm(9)], 1.0), Some(Color::Xterm(9)));
    }

    #[test]
    fn two_stops_interpolate() {
        let stops = [Color::Rgb(0, 0, 0), Color::Rgb(100, 200, 50)];
        assert_eq!(color_at(&stops, 0.5), Some(Color::Rgb(50, 100, 25)));
    }
}
