//! Unit tests for the gradient builders.

use super::*;
use crate::detect::fake_detection;
use crate::detect::stream::stderr_scope;

/// Generates the test that calls every background and attribute style
/// token on [`Gradient`].
macro_rules! parity_tests {
    (
        colors { $($fg:ident $bg:ident $color:ident $doc:literal;)* }
        attrs { $($attr:ident $flag:ident $attr_doc:literal;)* }
    ) => {
        #[test]
        fn every_background_and_attribute_token_is_a_method() {
            let plain = || Gradient::new("x", []);
            $(assert_eq!(plain().$bg().base_style, Style::new().$bg());)*
            $(assert_eq!(plain().$attr().base_style, Style::new().$attr());)*
        }
    };
}
style_table!(parity_tests);

#[test]
fn style_merges_onto_earlier_styles() {
    let gradient = Gradient::new("x", []).bold().style(Style::new().on_red());
    assert_eq!(gradient.base_style, Style::new().bold().on_red());
}

#[test]
fn a_gradient_renders_at_stdouts_level() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::TrueColor);
    let gradient = Gradient::new("ab", [Color::RED, Color::BLUE]).bold();
    assert_eq!(gradient.to_string(), "ab");
}

#[test]
fn a_gradient_in_a_stderr_scope_renders_at_stderrs_level() {
    let _fake = fake_detection(ColorLevel::Off, ColorLevel::TrueColor);
    let _scope = stderr_scope();
    let rendered = Gradient::new("ab", [Color::RED]).to_string();
    assert_eq!(rendered, "\x1b[31ma\x1b[0m\x1b[31mb\x1b[0m");
}
