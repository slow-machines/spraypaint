//! Style tokens become method calls.

use super::text_of;
use crate::codegen::style::method_chain;
use crate::parser::StyleToken;

#[test]
fn no_tokens_make_no_calls() {
    assert_eq!(text_of(&method_chain(&[])), "");
}

#[test]
fn a_named_token_calls_the_method_of_the_same_name() {
    let chain = method_chain(&[StyleToken::Named("on_bright_blue")]);
    assert_eq!(text_of(&chain), ". on_bright_blue ()");
}

#[test]
fn tokens_are_called_in_the_order_written() {
    let tokens = [StyleToken::Named("red"), StyleToken::Named("bold")];
    assert_eq!(text_of(&method_chain(&tokens)), ". red () . bold ()");
}

#[test]
fn an_rgb_token_passes_its_channels() {
    let chain = method_chain(&[StyleToken::Rgb(1, 2, 3)]);
    assert_eq!(text_of(&chain), ". rgb (1u8 , 2u8 , 3u8)");
}

#[test]
fn a_hex_token_passes_its_value_as_a_u32() {
    let chain = method_chain(&[StyleToken::Hex(0xff_8800)]);
    assert_eq!(text_of(&chain), ". hex (16746496u32)");
}

#[test]
fn background_literals_call_the_on_methods() {
    let rgb = method_chain(&[StyleToken::OnRgb(1, 2, 3)]);
    assert_eq!(text_of(&rgb), ". on_rgb (1u8 , 2u8 , 3u8)");
    let hex = method_chain(&[StyleToken::OnHex(0xff_8800)]);
    assert_eq!(text_of(&hex), ". on_hex (16746496u32)");
}

#[test]
fn xterm_tokens_pass_their_palette_index() {
    let tokens = [StyleToken::Xterm(208), StyleToken::OnXterm(17)];
    let chain = method_chain(&tokens);
    assert_eq!(text_of(&chain), ". xterm (208u8) . on_xterm (17u8)");
}
