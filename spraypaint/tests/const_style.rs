//! A `Style` can be a constant: every builder that does not parse text is a
//! `const fn` (ADR 0008).

use std::sync::{Mutex, MutexGuard};

use spraypaint::{Color, ColorLevel, Style, Styled, set_color_level};

const ERROR: Style = Style::new().red().bold();
const CUSTOM: Style = Style::new()
    .fg(Color::CYAN)
    .bg(Color::xterm(17))
    .rgb(255, 87, 51)
    .on_rgb(10, 20, 30);
const MERGED: Style = ERROR.merge(Style::new().on_blue().underline());
const LABEL: Styled<&str> = ERROR.apply("failed");

static LEVEL_LOCK: Mutex<()> = Mutex::new(());

/// Set the colour level and hold the lock until the returned guard drops.
fn truecolor() -> MutexGuard<'static, ()> {
    let guard = LEVEL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_color_level(ColorLevel::TrueColor);
    guard
}

#[test]
fn const_style_renders_like_the_runtime_chain() {
    let _guard = truecolor();
    let runtime = Style::new().red().bold();
    assert_eq!(ERROR, runtime);
    assert_eq!(ERROR.apply("x").to_string(), runtime.apply("x").to_string());
    assert_eq!(ERROR.apply("x").to_string(), "\x1b[1;31mx\x1b[0m");
}

#[test]
fn hand_written_builders_are_const() {
    let _guard = truecolor();
    let runtime = Style::new().rgb(255, 87, 51).on_rgb(10, 20, 30);
    assert_eq!(CUSTOM, runtime);
    assert_eq!(
        CUSTOM.apply("x").to_string(),
        "\x1b[38;2;255;87;51m\x1b[48;2;10;20;30mx\x1b[0m"
    );
}

#[test]
fn merge_and_apply_are_const() {
    let _guard = truecolor();
    assert_eq!(MERGED, Style::new().red().bold().on_blue().underline());
    assert_eq!(MERGED.apply("x").to_string(), "\x1b[1;4;31;44mx\x1b[0m");
    assert_eq!(LABEL.to_string(), "\x1b[1;31mfailed\x1b[0m");
}

/// Generates one constant per style token, so a builder that stops being
/// `const` fails to compile.
macro_rules! const_tokens {
    ($($token:ident)*) => {
        const TOKENS: &[Style] = &[$(Style::new().$token()),*];
    };
}
const_tokens! {
    black red green yellow blue magenta cyan white
    bright_black bright_red bright_green bright_yellow
    bright_blue bright_magenta bright_cyan bright_white
    on_black on_red on_green on_yellow on_blue on_magenta on_cyan on_white
    on_bright_black on_bright_red on_bright_green on_bright_yellow
    on_bright_blue on_bright_magenta on_bright_cyan on_bright_white
    bold dim italic underline blink blink_fast reverse hidden strikethrough
}

#[test]
fn every_style_token_builder_is_const() {
    assert_eq!(TOKENS.len(), spraypaint::__private::STYLE_TOKENS.len());
}
