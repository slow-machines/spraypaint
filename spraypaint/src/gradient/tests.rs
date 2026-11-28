//! Unit tests for the gradient builders.

use super::*;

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
