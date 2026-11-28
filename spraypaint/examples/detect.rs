//! cargo run --example detect
//!
//! Try: NO_COLOR=1, FORCE_COLOR=3, CLICOLOR_FORCE=1, COLORTERM=truecolor,
//! or pipe the output through `cat`. The two streams are detected separately:
//! `cargo run --example detect | cat` leaves stderr coloured.

use spraypaint::{ColorLevel, Colorize, Stream, color_level, set_color_level};

fn main() {
    println!("stdout colour level: {:?}", color_level(Stream::Stdout));
    println!("stderr colour level: {:?}", color_level(Stream::Stderr));
    "This line is on stderr, at stderr's level"
        .green()
        .paint_err();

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
