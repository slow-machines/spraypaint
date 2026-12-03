//! Colour literal tokens: `#rgb`, `#rrggbb`, `rgb(r,g,b)` and `xterm(n)`
//! for the foreground, and each after `on_` for the background. Every
//! literal is checked and decoded while the template is parsed.

use super::{StyleToken, TemplateError};

/// How each form of literal starts, what an invalid one is called, and how
/// to write a valid one. `hex(` is the spelling of earlier versions: it is
/// recognised only so that it can be reported.
const FORMS: [(&str, &str, &str); 4] = [
    (
        "#",
        "invalid hex colour",
        "write three or six hex digits, as in `#f80` or `on_#ff8800`",
    ),
    (
        "rgb(",
        "invalid rgb colour",
        "write three components from 0 to 255, as in `rgb(255,136,0)` or `on_rgb(255, 136, 0)`",
    ),
    (
        "xterm(",
        "invalid xterm colour",
        "write one palette index from 0 to 255, as in `xterm(208)` or `on_xterm(208)`",
    ),
    (
        "hex(",
        "removed style token",
        "write the colour as `#ff8800`, or as `on_#ff8800` for a background",
    ),
];

/// `word` without the `on_` that makes a literal a background.
fn foreground_part(word: &str) -> &str {
    word.strip_prefix("on_").unwrap_or(word)
}

/// The form `word` starts like, when it starts like a colour literal.
fn form(word: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    let word = foreground_part(word);
    FORMS.iter().find(|(start, ..)| word.starts_with(start))
}

/// Whether `word` starts like a colour literal. [`literal`] checks the rest.
pub(super) fn is_literal_shaped(word: &str) -> bool {
    form(word).is_some()
}

/// The token for the colour literal `word`, or an error that names it.
pub(super) fn literal(word: &str) -> Result<StyleToken, TemplateError> {
    let token = foreground(foreground_part(word)).ok_or_else(|| invalid(word))?;
    let background = word.starts_with("on_");
    Ok(if background { on(token) } else { token })
}

/// The foreground token `word` spells.
fn foreground(word: &str) -> Option<StyleToken> {
    if let Some(digits) = word.strip_prefix('#') {
        return hex_value(digits).map(StyleToken::Hex);
    }
    if let Some(list) = arguments(word, "rgb(") {
        let [r, g, b] = components(list)?;
        return Some(StyleToken::Rgb(r, g, b));
    }
    let [index] = components(arguments(word, "xterm(")?)?;
    Some(StyleToken::Xterm(index))
}

/// The background token for the same colour as the foreground `token`.
fn on(token: StyleToken) -> StyleToken {
    match token {
        StyleToken::Rgb(r, g, b) => StyleToken::OnRgb(r, g, b),
        StyleToken::Hex(value) => StyleToken::OnHex(value),
        StyleToken::Xterm(index) => StyleToken::OnXterm(index),
        other => other,
    }
}

/// Three or six hex digits as `0xRRGGBB`.
fn hex_value(digits: &str) -> Option<u32> {
    // `from_str_radix` alone would accept a leading `+`.
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok();
    match digits.len() {
        6 => value,
        // Widens `0xRGB` to `0xRRGGBB`.
        3 => value.map(|v| (((v & 0xf00) << 8) | ((v & 0xf0) << 4) | (v & 0xf)) * 0x11),
        _ => None,
    }
}

/// The text between `start`, which ends in `(`, and the closing `)`.
fn arguments<'a>(word: &'a str, start: &str) -> Option<&'a str> {
    word.strip_prefix(start)?.strip_suffix(')')
}

/// Exactly `N` comma-separated numbers from 0 to 255, spaces allowed around
/// each.
fn components<const N: usize>(list: &str) -> Option<[u8; N]> {
    let component = |text: &str| {
        let digits = text.trim();
        // `parse` alone would accept a leading `+`.
        let plain = digits.bytes().all(|b| b.is_ascii_digit());
        plain.then(|| digits.parse::<u8>().ok()).flatten()
    };
    let numbers: Vec<u8> = list.split(',').map(component).collect::<Option<_>>()?;
    numbers.try_into().ok()
}

fn invalid(word: &str) -> TemplateError {
    let (_, problem, hint) = form(word).unwrap_or(&FORMS[0]);
    TemplateError::new(format!(
        "{problem} `{word}` in paint! template\nhint: {hint}"
    ))
}
