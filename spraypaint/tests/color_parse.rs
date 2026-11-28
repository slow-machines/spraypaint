//! Hex strings parse into a [`Color`] or return a [`ParseColorError`]; no
//! input panics.

use std::error::Error;

use spraypaint::{Color, ParseColorError};

fn parse(text: &str) -> Result<Color, ParseColorError> {
    text.parse()
}

#[test]
fn six_digits_parse_with_or_without_the_hash() {
    assert_eq!(parse("#6c5ce7"), Ok(Color::Rgb(0x6c, 0x5c, 0xe7)));
    assert_eq!(parse("6c5ce7"), Ok(Color::Rgb(0x6c, 0x5c, 0xe7)));
    assert_eq!(parse("#FF5733"), Ok(Color::Rgb(255, 87, 51)));
}

#[test]
fn three_digits_double_each_digit() {
    assert_eq!(parse("#f00"), Ok(Color::Rgb(255, 0, 0)));
    assert_eq!(parse("fff"), Ok(Color::Rgb(255, 255, 255)));
    assert_eq!(parse("#1a9"), Ok(Color::Rgb(0x11, 0xaa, 0x99)));
}

#[test]
fn non_hex_digits_are_an_error() {
    assert!(parse("zzzzzz").is_err());
    assert!(parse("#xyz").is_err());
    assert!(parse("#12345g").is_err());
}

#[test]
fn wrong_lengths_are_an_error() {
    for text in ["#1", "#12", "#1234", "#12345", "#1234567", "12345678"] {
        assert!(parse(text).is_err(), "{text:?} parsed");
    }
}

#[test]
fn empty_input_is_an_error() {
    assert!(parse("").is_err());
    assert!(parse("#").is_err());
}

/// 0.1 sliced the input by byte index, which panics inside a multi-byte
/// character. `"é1"` and `"aé"` are three bytes; `"ééé"` and `"日本"` are six.
#[test]
fn non_ascii_input_is_an_error_not_a_panic() {
    for text in ["é1", "aé", "#é1", "ééé", "日本", "#日本", "ａｂｃ", "🎨🎨"] {
        assert!(parse(text).is_err(), "{text:?} parsed");
    }
}

#[test]
fn signs_whitespace_and_extra_hashes_are_an_error() {
    for text in ["+ff", "+12345", "-12345", " fff", "fff ", "##fff", "#+ff"] {
        assert!(parse(text).is_err(), "{text:?} parsed");
    }
}

#[test]
fn the_error_is_a_std_error_with_a_message() {
    let error = parse("nope").unwrap_err();
    let boxed: Box<dyn Error + Send + Sync> = Box::new(error.clone());
    assert_eq!(boxed.to_string(), error.to_string());
    assert!(error.to_string().contains("hex"), "{error}");
    assert!(!format!("{error:?}").is_empty());
    assert_eq!(error, parse("").unwrap_err());
}

#[test]
fn the_question_mark_operator_carries_the_error() {
    let load = |text: &str| -> Result<Color, Box<dyn Error>> { Ok(text.parse::<Color>()?) };
    assert!(load("#6c5ce7").is_ok());
    assert!(load("#6c5ce").is_err());
}
