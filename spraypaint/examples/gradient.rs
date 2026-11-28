//! cargo run --example gradient

use spraypaint::{Color, Colorize, Style};

fn main() {
    two_stops();
    println!();
    many_stops();
    println!();
    styled();
    println!();
    short_text_and_few_stops();
}

fn two_stops() {
    "Red to Cyan".gradient([Color::RED, Color::CYAN]).paint();
    "Blue to Green"
        .gradient([Color::BLUE, Color::GREEN])
        .paint();
    "Magenta to Yellow"
        .gradient([Color::MAGENTA, Color::YELLOW])
        .paint();

    let hex_from = Color::from_hex("#6c5ce7").unwrap();
    let hex_to = Color::from_hex("#fd79a8").unwrap();
    "Purple to Pink gradient"
        .gradient([hex_from, hex_to])
        .paint();
}

fn many_stops() {
    let rainbow_stops = [
        Color::rgb(255, 0, 0),
        Color::rgb(255, 165, 0),
        Color::rgb(255, 255, 0),
        Color::rgb(0, 255, 0),
        Color::rgb(0, 0, 255),
        Color::rgb(75, 0, 130),
        Color::rgb(148, 0, 211),
    ];
    "The quick brown fox jumps over the lazy dog"
        .gradient(rainbow_stops)
        .paint();
}

fn styled() {
    "Bold gradient"
        .gradient([Color::CYAN, Color::MAGENTA])
        .bold()
        .paint();
    "Styled gradient"
        .gradient([Color::YELLOW, Color::RED])
        .style(Style::new().italic().underline())
        .paint();
}

fn short_text_and_few_stops() {
    "Hi".gradient([Color::RED, Color::BLUE]).paint();
    "X".gradient([Color::GREEN, Color::YELLOW]).paint();

    // Any number of stops works: one is a solid colour, none is plain text.
    "One stop".gradient([Color::GREEN]).paint();
    "No stops".gradient([]).paint();
}
