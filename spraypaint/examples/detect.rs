//! cargo run --example detect
//!
//! Try: NO_COLOR=1, FORCE_COLOR=3, CLICOLOR_FORCE=1, COLORTERM=truecolor,
//! or pipe the output through `cat`.

use spraypaint::{ColorLevel, Colorize, color_level, set_color_level};

fn main() {
    let level = color_level();
    println!("Detected color level: {:?}", level);

    println!();
    println!("--- Rendering at detected level ---");
    render_samples();

    println!();
    println!("--- Forcing TrueColor ---");
    set_color_level(ColorLevel::TrueColor);
    render_samples();

    println!();
    println!("--- Forcing Ansi256 ---");
    set_color_level(ColorLevel::Ansi256);
    render_samples();

    println!();
    println!("--- Forcing Ansi16 ---");
    set_color_level(ColorLevel::Ansi16);
    render_samples();

    println!();
    println!("--- Forcing Off ---");
    set_color_level(ColorLevel::Off);
    render_samples();
}

fn render_samples() {
    "Truecolor RGB (255, 87, 51)".rgb(255, 87, 51).paint();
    "Hex color #6c5ce7".hex(0x6c5ce7).paint();
    "Basic red".red().bold().paint();
}
