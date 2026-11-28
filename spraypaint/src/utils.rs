//! ANSI utility helpers.

use std::borrow::Cow;

const ESC: u8 = 0x1b;
const ESC_CHAR: char = ESC as char;
const BEL: u8 = 0x07;

/// Strip ANSI escape sequences, returning plain text.
///
/// Two kinds of sequence are removed:
///
/// - CSI: `ESC [` up to and including its final byte (`0x40..=0x7E`). These
///   carry colours and attributes.
/// - OSC: `ESC ]` up to and including its terminator, which is either BEL
///   (`0x07`) or ST (`ESC \`). These carry window titles and hyperlinks.
///
/// Text that contains no `ESC` byte is returned as [`Cow::Borrowed`] without
/// copying. Call [`Cow::into_owned`] where a `String` is needed.
///
/// A sequence that is never terminated is stripped to the end of the input:
/// everything after an unterminated `ESC [` or `ESC ]` is treated as part of
/// that sequence. Any other `ESC` loses only the `ESC` byte itself.
/// `strip_ansi` never panics.
///
/// ```
/// use spraypaint::{Colorize, strip_ansi};
/// let styled = "hello".red().bold().to_string();
/// assert_eq!(strip_ansi(&styled), "hello");
///
/// let link = "\x1b]8;;https://example.com\x07docs\x1b]8;;\x07";
/// assert_eq!(strip_ansi(link), "docs");
///
/// assert_eq!(strip_ansi("cut \x1b[38;5"), "cut ");
/// ```
#[must_use]
pub fn strip_ansi(s: &str) -> Cow<'_, str> {
    if !s.contains(ESC_CHAR) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find(ESC_CHAR) {
        out.push_str(&rest[..start]);
        let sequence = &rest[start..];
        rest = &sequence[sequence_len(sequence.as_bytes())..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// Length in bytes of the escape sequence at the start of `seq`, which begins
/// with `ESC`. The result always lands on a character boundary, because every
/// byte that ends a sequence is ASCII.
fn sequence_len(seq: &[u8]) -> usize {
    match seq.get(1) {
        Some(b'[') => csi_len(seq),
        Some(b']') => osc_len(seq),
        _ => 1,
    }
}

/// Length of a CSI sequence: through its final byte, or all of `seq` if the
/// final byte is missing.
fn csi_len(seq: &[u8]) -> usize {
    let end = seq[2..].iter().position(|b| (0x40..=0x7e).contains(b));
    end.map_or(seq.len(), |at| at + 3)
}

/// Length of an OSC sequence: through BEL or ST, or all of `seq` if neither
/// terminator is present.
fn osc_len(seq: &[u8]) -> usize {
    let end = (2..seq.len()).find_map(|at| match seq[at] {
        BEL => Some(at + 1),
        ESC if seq.get(at + 1) == Some(&b'\\') => Some(at + 2),
        _ => None,
    });
    end.unwrap_or(seq.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_borrowed() {
        for plain in ["", "no escapes here", "日本語 ✓"] {
            assert!(matches!(strip_ansi(plain), Cow::Borrowed(s) if s == plain));
        }
    }

    #[test]
    fn text_with_escapes_is_owned() {
        assert!(matches!(strip_ansi("\x1b[1mx"), Cow::Owned(s) if s == "x"));
    }

    #[test]
    fn strips_csi() {
        assert_eq!(strip_ansi("\x1b[31mhello\x1b[0m"), "hello");
        assert_eq!(strip_ansi("\x1b[38;2;255;87;51mtest\x1b[0m"), "test");
        assert_eq!(strip_ansi("\x1b[1m\x1b[4mboth\x1b[0m"), "both");
    }

    #[test]
    fn strips_osc_terminated_by_bel() {
        assert_eq!(strip_ansi("a\x1b]0;window title\x07b"), "ab");
    }

    #[test]
    fn strips_osc_terminated_by_st() {
        let link = "\x1b]8;;https://example.com\x1b\\link\x1b]8;;\x1b\\";
        assert_eq!(strip_ansi(link), "link");
    }

    #[test]
    fn unterminated_sequence_strips_to_end() {
        assert_eq!(strip_ansi("keep\x1b[38;2;1"), "keep");
        assert_eq!(strip_ansi("keep\x1b]0;title"), "keep");
        assert_eq!(strip_ansi("keep\x1b]0;title\x1b"), "keep");
        assert_eq!(strip_ansi("keep\x1b"), "keep");
    }

    #[test]
    fn other_escapes_lose_only_the_esc_byte() {
        assert_eq!(strip_ansi("a\x1bcb"), "acb");
    }

    #[test]
    fn non_ascii_text_survives() {
        assert_eq!(strip_ansi("é\x1b[32m日本語\x1b[0mü"), "é日本語ü");
        let osc = "é\x1b]0;タイトル\x07日本\x1b]8;;ü\x1b\\語";
        assert_eq!(strip_ansi(osc), "é日本語");
    }
}
