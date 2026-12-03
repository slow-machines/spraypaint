//! Colour literal tokens: `hex(#rrggbb)` and `rgb(r,g,b)`, checked and
//! decoded while the template is parsed.

use super::{StyleToken, TemplateError};

/// The token for `hex(...)` text: three or six hex digits, the `#` optional.
pub(super) fn hex_token(token: &str) -> Result<StyleToken, TemplateError> {
    let digits = token.strip_prefix("hex(").and_then(|t| t.strip_suffix(')'));
    let value = digits
        .and_then(hex_value)
        .ok_or_else(|| invalid_hex(token))?;
    Ok(StyleToken::Hex(value))
}

fn hex_value(text: &str) -> Option<u32> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    // `from_str_radix` alone would accept a leading `+`.
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok();
    match digits.len() {
        6 => value,
        3 => value.map(double_digits),
        _ => None,
    }
}

/// Widens `0xRGB` to `0xRRGGBB`.
fn double_digits(short: u32) -> u32 {
    let (r, g, b) = ((short >> 8) & 0xf, (short >> 4) & 0xf, short & 0xf);
    ((r << 16) | (g << 8) | b) * 0x11
}

fn invalid_hex(token: &str) -> TemplateError {
    TemplateError::new(format!(
        "invalid hex colour `{token}` in paint! template\n\
         hint: write three or six hex digits, as in `hex(#f80)` or `hex(#ff8800)`"
    ))
}

/// The token for `rgb(...)` text: three channels from 0 to 255.
pub(super) fn rgb_token(token: &str) -> Result<StyleToken, TemplateError> {
    let channels = token.strip_prefix("rgb(").and_then(|t| t.strip_suffix(')'));
    let channels = channels.and_then(rgb_channels);
    let [r, g, b] = channels.ok_or_else(|| invalid_rgb(token))?;
    Ok(StyleToken::Rgb(r, g, b))
}

fn rgb_channels(text: &str) -> Option<[u8; 3]> {
    let channels = text.split(',').map(|c| c.trim().parse::<u8>().ok());
    let channels: Vec<u8> = channels.collect::<Option<_>>()?;
    channels.try_into().ok()
}

fn invalid_rgb(token: &str) -> TemplateError {
    TemplateError::new(format!(
        "invalid rgb colour `{token}` in paint! template\n\
         hint: write three channels from 0 to 255, as in `rgb(255,136,0)`"
    ))
}
