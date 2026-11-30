//! cargo run --example detect
//!
//! Try: NO_COLOR=1, FORCE_COLOR=3, CLICOLOR_FORCE=1, COLORTERM=truecolor,
//! or pipe the output through `cat`. The two streams are detected separately:
//! `cargo run --example detect | cat` leaves stderr coloured.

use spraypaint::{ColorLevel, Colorize, Stream, color_level, set_color_level, with_color_level};

const LEVELS: [ColorLevel; 4] = [
    ColorLevel::TrueColor,
    ColorLevel::Ansi256,
    ColorLevel::Ansi16,
    ColorLevel::Off,
];

fn main() {
    report_detected();

    // A scoped override lasts for one closure on this thread.
    for level in LEVELS {
        println!("\n--- with_color_level({level:?}, …) ---");
        with_color_level(level, render_samples);
    }

    // A process-wide override lasts until it is cleared.
    println!("\n--- set_color_level(Some(Off)) ---");
    set_color_level(Some(ColorLevel::Off));
    render_samples();

    println!("\n--- set_color_level(None): back to detection ---");
    set_color_level(None);
    render_samples();
}

/// Prints each stream's detected level and renders at it.
fn report_detected() {
    println!("stdout colour level: {:?}", color_level(Stream::Stdout));
    println!("stderr colour level: {:?}", color_level(Stream::Stderr));
    let on_stderr = "This line is on stderr, at stderr's level";
    on_stderr.green().paint_err();

    println!("\n--- Rendering at the detected level ---");
    render_samples();
}

fn render_samples() {
    "Truecolor RGB (255, 87, 51)".rgb(255, 87, 51).paint();
    "Hex color #6c5ce7".hex(0x6c5ce7).paint();
    "Basic red".red().bold().paint();
}
