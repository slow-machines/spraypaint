//! Hex colour tokens: `hex(#rrggbb)` in a template, checked at compile time.

/// The colour a `hex(...)` style token names, as `0xRRGGBB`.
///
/// `None` when `token` is not a hex token at all, and `Some(None)` when it is
/// one whose digits are not `rgb` or `rrggbb` (the `#` is optional).
pub(crate) fn hex_token_value(token: &str) -> Option<Option<u32>> {
    let rest = token.strip_prefix("hex(")?;
    Some(rest.strip_suffix(')').and_then(hex_value))
}

/// The error for a hex token that [`hex_token_value`] has no value for.
pub(crate) fn invalid_hex_message(token: &str) -> String {
    format!(
        "invalid hex colour `{token}` in paint! template\n\
         hint: write three or six hex digits, as in `hex(#f80)` or `hex(#ff8800)`"
    )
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

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::hex_token_value;
    use crate::expand;

    fn expansion(template: &str) -> String {
        expand::styled(quote! { #template }).to_string()
    }

    #[test]
    fn valid_tokens_have_a_value() {
        assert_eq!(hex_token_value("hex(#ff8800)"), Some(Some(0xff_8800)));
        assert_eq!(hex_token_value("hex(FF8800)"), Some(Some(0xff_8800)));
        assert_eq!(hex_token_value("hex(#f80)"), Some(Some(0xff_8800)));
        assert_eq!(hex_token_value("hex(000)"), Some(Some(0)));
    }

    #[test]
    fn other_tokens_are_not_hex_tokens() {
        assert_eq!(hex_token_value("red"), None);
        assert_eq!(hex_token_value("rgb(1,2,3)"), None);
    }

    #[test]
    fn invalid_tokens_have_no_value() {
        let bad = [
            "hex()",
            "hex(#)",
            "hex(#ff880)",
            "hex(#ff88001)",
            "hex(#zzzzzz)",
            "hex(+ff)",
            "hex(#ééé)",
            "hex(日本)",
            "hex(#ff8800",
            "hex(#fff)x",
        ];
        for token in bad {
            assert_eq!(hex_token_value(token), Some(None), "{token}");
        }
    }

    #[test]
    fn valid_hex_expands_to_the_u32_form() {
        let text = expansion("{hex(#ff8800) a}");
        assert!(!text.contains("compile_error"), "{text}");
        assert!(text.contains(". hex (16746496u32)"), "{text}");
        assert!(!text.contains("ff8800"), "{text}");
    }

    #[test]
    fn invalid_hex_is_a_compile_error() {
        let bad = [
            "{hex(#zzz) a}",
            "{hex(#12345) a}",
            "{red.hex(#ééé) a}",
            "{hex(#fff a}",
            "{hex() a}",
        ];
        for template in bad {
            let text = expansion(template);
            assert!(text.contains("compile_error"), "{template}: {text}");
            assert!(text.contains("invalid hex colour"), "{template}: {text}");
        }
    }
}
