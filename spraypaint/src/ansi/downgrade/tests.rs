//! Unit tests for the downgrade tables.

use super::*;

#[test]
fn xterm256_from_rgb() {
    let idx = rgb_to_xterm256(255, 0, 0);
    assert_eq!(idx, 196);
}

#[test]
fn grayscale_ramp() {
    let idx = rgb_to_xterm256(128, 128, 128);
    assert!(idx >= 232, "expected grayscale, got {idx}");
}

#[test]
fn a_colour_the_level_can_show_is_unchanged() {
    let rgb = Color::Rgb(255, 87, 51);
    assert_eq!(downgrade(rgb, ColorLevel::TrueColor), rgb);
    assert_eq!(
        downgrade(Color::Xterm(202), ColorLevel::Ansi256),
        Color::Xterm(202)
    );
    assert_eq!(downgrade(Color::RED, ColorLevel::Ansi16), Color::RED);
}

#[test]
fn downgrade_steps_to_the_nearest_level() {
    let rgb = Color::Rgb(255, 0, 0);
    assert_eq!(downgrade(rgb, ColorLevel::Ansi256), Color::Xterm(196));
    assert_eq!(downgrade(rgb, ColorLevel::Ansi16), Color::RED);
    assert_eq!(
        downgrade(Color::Xterm(9), ColorLevel::Ansi16),
        Color::BRIGHT_RED
    );
    assert_eq!(
        downgrade(Color::Xterm(255), ColorLevel::Ansi16),
        Color::WHITE
    );
}

#[test]
fn gray_and_bright_rgb_reach_the_right_ansi_colour() {
    assert_eq!(rgb_to_ansi16(200, 200, 200), AnsiColor::White);
    assert_eq!(rgb_to_ansi16(60, 60, 60), AnsiColor::BrightBlack);
    assert_eq!(rgb_to_ansi16(255, 200, 0), AnsiColor::BrightYellow);
    assert_eq!(rgb_to_ansi16(0, 0, 120), AnsiColor::Blue);
}
