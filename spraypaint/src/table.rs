//! The one table of style tokens.
//!
//! Every row names a style token: a word that is valid inside a template span
//! and is also a method of the same name on [`Colorize`](crate::Colorize),
//! [`Styled`](crate::Styled) and [`Style`](crate::Style). The three sets of
//! methods are generated from this table, so they cannot drift apart
//! (ADR 0008).
//!
//! To add a style token, add a row here and the same word to `STYLE_TOKENS`
//! in `spraypaint-macros`; `tests/style_tokens.rs` fails until both agree.

/// Calls `$callback!` with the whole table.
///
/// - `colors` rows: foreground token, background token, [`Color`](crate::Color)
///   constant, doc phrase (completed with " foreground." or " background.").
/// - `attrs` rows: token, attribute flag, doc phrase (completed with ".").
macro_rules! style_table {
    ($callback:ident) => {
        $callback! {
            colors {
                black on_black BLACK "Black";
                red on_red RED "Red";
                green on_green GREEN "Green";
                yellow on_yellow YELLOW "Yellow";
                blue on_blue BLUE "Blue";
                magenta on_magenta MAGENTA "Magenta";
                cyan on_cyan CYAN "Cyan";
                white on_white WHITE "White";
                bright_black on_bright_black BRIGHT_BLACK "Bright black (dark gray)";
                bright_red on_bright_red BRIGHT_RED "Bright red";
                bright_green on_bright_green BRIGHT_GREEN "Bright green";
                bright_yellow on_bright_yellow BRIGHT_YELLOW "Bright yellow";
                bright_blue on_bright_blue BRIGHT_BLUE "Bright blue";
                bright_magenta on_bright_magenta BRIGHT_MAGENTA "Bright magenta";
                bright_cyan on_bright_cyan BRIGHT_CYAN "Bright cyan";
                bright_white on_bright_white BRIGHT_WHITE "Bright white";
            }
            attrs {
                bold BOLD "Bold";
                dim DIM "Dim / faint";
                italic ITALIC "Italic";
                underline UNDERLINE "Underline";
                blink BLINK "Slow blink";
                blink_fast BLINK_FAST "Rapid blink";
                reverse REVERSE "Reverse video";
                hidden HIDDEN "Hidden / concealed";
                strikethrough STRIKETHROUGH "Strikethrough";
            }
        }
    };
}
pub(crate) use style_table;

/// Generates [`STYLE_TOKENS`] from the table.
macro_rules! token_names {
    (
        colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
        attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
    ) => {
        /// Every style token in the table, by name. Compared with the list in
        /// `spraypaint-macros` by `tests/style_tokens.rs`.
        pub const STYLE_TOKENS: &[&str] = &[
            $(stringify!($fg), stringify!($bg),)*
            $(stringify!($attr),)*
        ];
    };
}
style_table!(token_names);

#[cfg(test)]
mod tests {
    use crate::{Colorize, Style, Styled};

    /// Asserts that `Colorize` and `Styled` built the same style as `Style`.
    fn assert_parity(expected: Style, colorized: Styled<&str>, chained: Styled<&str>) {
        assert_eq!(colorized.style, expected, "Colorize disagrees with Style");
        assert_eq!(chained.style, expected, "Styled disagrees with Style");
    }

    /// Generates the tests that call every style token on all three types.
    macro_rules! parity_tests {
        (
            colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
            attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
        ) => {
            /// The style each token builds, in table order.
            fn styles() -> Vec<Style> {
                vec![
                    $(Style::new().$fg(), Style::new().$bg(),)*
                    $(Style::new().$attr(),)*
                ]
            }

            #[test]
            fn every_style_token_is_a_method_on_all_three_types() {
                let plain = || Style::new().apply("x");
                $(
                    assert_parity(Style::new().$fg(), "x".$fg(), plain().$fg());
                    assert_parity(Style::new().$bg(), "x".$bg(), plain().$bg());
                )*
                $(assert_parity(Style::new().$attr(), "x".$attr(), plain().$attr());)*
            }
        };
    }
    super::style_table!(parity_tests);

    #[test]
    fn table_has_forty_one_style_tokens() {
        assert_eq!(super::STYLE_TOKENS.len(), 41);
        assert_eq!(styles().len(), 41);
    }

    #[test]
    fn every_style_token_builds_a_distinct_style() {
        let styles = styles();
        for (i, style) in styles.iter().enumerate() {
            assert!(!styles[..i].contains(style), "row {i} repeats a style");
            assert_ne!(*style, Style::new(), "row {i} builds an empty style");
        }
    }
}
