// The crate-root documentation is the guide in `docs/guide`, one file per
// part, in this order. Its code blocks run as doc-tests; the ones that use
// the macros are compiled out when the `macros` feature is off.
#![doc = include_str!("../docs/guide/01-overview.md")]
#![doc = include_str!("../docs/guide/02-templates.md")]
#![doc = include_str!("../docs/guide/03-colour-levels.md")]
#![doc = include_str!("../docs/guide/04-compatibility.md")]
#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![allow(clippy::module_name_repetitions)]

// The macros expand to `::spraypaint::…` paths; this lets the crate's own
// unit tests use them.
#[cfg(all(test, feature = "macros"))]
extern crate self as spraypaint;

pub(crate) mod ansi;
pub(crate) mod styled;
pub(crate) mod styled_chain;
pub(crate) mod table;

pub(crate) mod color;
pub(crate) mod detect;
pub(crate) mod ext;
pub(crate) mod gradient;
#[cfg(feature = "macros")]
pub(crate) mod run;
pub(crate) mod style;
pub(crate) mod utils;

pub use color::{AnsiColor, Color, ParseColorError};
pub use detect::{ColorLevel, Stream, color_level, set_color_level, with_color_level};
pub use ext::Colorize;
pub use gradient::Gradient;
pub use style::Style;
pub use styled::Styled;
pub use utils::strip_ansi;

#[cfg(feature = "macros")]
#[doc = include_str!("../docs/macros/paint.md")]
pub use spraypaint_macros::paint;
#[cfg(feature = "macros")]
#[doc = include_str!("../docs/macros/styled.md")]
pub use spraypaint_macros::styled;

/// Plumbing for the macro crate and the test suite. Not part of the public
/// API: it carries no semver promise.
///
/// `paint!` and `styled!` expand to paths under this module only, so the
/// public surface can change without breaking generated code (ADR 0008).
///
/// The crate's other modules are private. Each of these must fail to compile:
///
/// ```compile_fail,E0603
/// use spraypaint::color::Color;
/// ```
/// ```compile_fail,E0603
/// use spraypaint::detect::set_color_level;
/// ```
/// ```compile_fail,E0603
/// use spraypaint::ext::Colorize;
/// ```
/// ```compile_fail,E0603
/// use spraypaint::gradient::Gradient;
/// ```
/// ```compile_fail,E0603
/// use spraypaint::style::Style;
/// ```
/// ```compile_fail,E0603
/// use spraypaint::utils::strip_ansi;
/// ```
#[doc(hidden)]
pub mod __private {
    #[cfg(feature = "macros")]
    pub use crate::detect::stream::stderr_scope;
    #[cfg(feature = "macros")]
    pub use crate::run::{Close, Open};
    #[cfg(feature = "macros")]
    pub use crate::style::Style;
    pub use crate::table::STYLE_TOKENS;
}

/// Common imports: `use spraypaint::prelude::*`.
///
/// It brings in [`Color`], [`Colorize`] and [`Style`], and `paint!` and
/// `styled!` when the `macros` feature is on.
///
/// ```
/// use spraypaint::prelude::*;
///
/// const HEADING: Style = Style::new().fg(Color::CYAN).bold();
/// assert_eq!(HEADING.apply("Report"), "Report".cyan().bold());
///
/// # #[cfg(feature = "macros")]
/// paint!("{cyan.bold Report}");
/// ```
pub mod prelude {
    pub use crate::color::Color;
    pub use crate::ext::Colorize;
    pub use crate::style::Style;
    #[cfg(feature = "macros")]
    pub use crate::{paint, styled};
}

/// Compiles and runs every Rust example in the README as a doc-test, so the
/// README cannot drift from the grammar.
#[cfg(all(doctest, feature = "macros"))]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
