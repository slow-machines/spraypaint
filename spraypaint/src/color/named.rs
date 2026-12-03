//! The sixteen named [`Color`] constants, one per [`AnsiColor`].

use super::{AnsiColor, Color};

/// Defines one [`Color`] constant per row, each documented with an example
/// that also runs as a doc-test.
macro_rules! named_colors {
    ($($name:ident $variant:ident $doc:literal;)*) => {
        impl Color {
            $(
                #[doc = concat!(
                    $doc, ", one of the 16 ANSI colours.\n\n",
                    "```\n",
                    "use spraypaint::{AnsiColor, Color};\n\n",
                    "assert_eq!(Color::", stringify!($name),
                    ", Color::Ansi(AnsiColor::", stringify!($variant), "));\n",
                    "```",
                )]
                pub const $name: Color = Color::Ansi(AnsiColor::$variant);
            )*
        }
    };
}

named_colors! {
    BLACK Black "Black";
    RED Red "Red";
    GREEN Green "Green";
    YELLOW Yellow "Yellow";
    BLUE Blue "Blue";
    MAGENTA Magenta "Magenta";
    CYAN Cyan "Cyan";
    WHITE White "White";
    BRIGHT_BLACK BrightBlack "Bright black (dark gray)";
    BRIGHT_RED BrightRed "Bright red";
    BRIGHT_GREEN BrightGreen "Bright green";
    BRIGHT_YELLOW BrightYellow "Bright yellow";
    BRIGHT_BLUE BrightBlue "Bright blue";
    BRIGHT_MAGENTA BrightMagenta "Bright magenta";
    BRIGHT_CYAN BrightCyan "Bright cyan";
    BRIGHT_WHITE BrightWhite "Bright white";
}
