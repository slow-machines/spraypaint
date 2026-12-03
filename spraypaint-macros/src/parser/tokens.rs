//! The style token table: every named style token a span may carry.

/// Every style token a template accepts.
///
/// Must match the style token table in `spraypaint` (`src/table.rs`), where
/// each token is also a method on `Colorize`, `Styled` and `Style`. The
/// library's `tests/style_tokens.rs` fails when the two lists disagree.
pub(crate) const STYLE_TOKENS: [&str; 41] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "bright_black",
    "bright_red",
    "bright_green",
    "bright_yellow",
    "bright_blue",
    "bright_magenta",
    "bright_cyan",
    "bright_white",
    "on_black",
    "on_red",
    "on_green",
    "on_yellow",
    "on_blue",
    "on_magenta",
    "on_cyan",
    "on_white",
    "on_bright_black",
    "on_bright_red",
    "on_bright_green",
    "on_bright_yellow",
    "on_bright_blue",
    "on_bright_magenta",
    "on_bright_cyan",
    "on_bright_white",
    "bold",
    "dim",
    "italic",
    "underline",
    "blink",
    "blink_fast",
    "reverse",
    "hidden",
    "strikethrough",
];

/// The colours with no prefix: the tokens that have a `bright_` variant.
pub(super) fn base_colors() -> impl Iterator<Item = &'static str> {
    let has_bright = |name: &&str| named(&format!("bright_{name}")).is_some();
    STYLE_TOKENS.iter().copied().filter(has_bright)
}

/// The attributes: the tokens that are neither a colour nor a background.
pub(super) fn attributes() -> impl Iterator<Item = &'static str> {
    let has_background = |name: &str| named(&format!("on_{name}")).is_some();
    let is_attribute = move |name: &&str| !name.starts_with("on_") && !has_background(name);
    STYLE_TOKENS.iter().copied().filter(is_attribute)
}

/// The table's own copy of `word` when it is a named style token.
pub(super) fn named(word: &str) -> Option<&'static str> {
    STYLE_TOKENS.iter().copied().find(|name| *name == word)
}
