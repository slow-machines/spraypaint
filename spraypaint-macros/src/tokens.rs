//! Style tokens: the words a span may carry.

use proc_macro2::Span;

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

pub(crate) fn looks_like_style_spec(spec: &str) -> bool {
    spec.split('.').all(|t| {
        let t = t.trim();
        is_known_style(t) || t.starts_with("rgb(") || t.starts_with("hex(")
    })
}

fn is_known_style(token: &str) -> bool {
    STYLE_TOKENS.contains(&token)
}

pub(crate) fn parse_style_spec(spec: &str, span: Span) -> syn::Result<Vec<String>> {
    let mut result = Vec::new();
    for token in spec.split('.') {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        if is_known_style(token) || token.starts_with("rgb(") || token.starts_with("hex(") {
            result.push(token.to_string());
        } else {
            return Err(syn::Error::new(
                span,
                format!(
                    "unknown style `{token}` in paint! template\n\
                     hint: valid colors are red, green, blue, yellow, magenta, cyan, white, black\n\
                     hint: valid attributes are bold, dim, italic, underline, strikethrough, reverse"
                ),
            ));
        }
    }
    Ok(result)
}
