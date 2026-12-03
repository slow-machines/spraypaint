//! # spraypaint
//!
//! Terminal string styling for Rust.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! # #[cfg(feature = "macros")]
//! # {
//! use spraypaint::{paint, Colorize};
//!
//! // Primary API: paint! prints directly (like println!)
//! paint!("{red.bold Error:} something went wrong");
//! paint!("Hello {green.italic world}!");
//! paint!(inline, "{yellow Loading...}");   // no newline
//! paint!(stderr, "{red.bold FATAL:} disk full");
//! paint!(stderr, inline, "{yellow Retrying...}"); // flags combine, in any order
//!
//! // Nested spans merge their styles: the `!` is blue again
//! paint!("{blue Welcome to {bold.underline spraypaint}!}");
//!
//! // A group without space-separated content interpolates a value, even one
//! // named like a style token; `{{` and `}}` are literal braces
//! let red = 255_u8;
//! paint!("{{ red: {red} }}");
//!
//! // `{expr:spec}` formats a value with a standard format spec
//! let ratio = 0.4267_f64;
//! paint!("{red:>5} {green {ratio:.2}}");
//!
//! // Extension trait: chain styles, then call .paint()
//! "Warning".yellow().on_red().italic().paint();
//!
//! // Compose styled values for format strings / loggers
//! let msg = "critical".red().bold();
//! println!("status: {msg}");
//! # }
//! ```
//!
//! ## Cargo Features
//!
//! - `macros` (on by default): the `paint!` and `styled!` template macros.
//!   Turning it off removes both macros, and with them the proc-macro crate
//!   and its `syn` compile cost. The method API ([`Colorize`], [`Style`],
//!   [`Gradient`]) is unaffected:
//!
//!   ```toml
//!   spraypaint = { version = "0.3", default-features = false }
//!   ```
//!
//! The macros expand to `::spraypaint::…` paths, so they stop working if the
//! dependency is renamed in `Cargo.toml` (`package = "spraypaint"` under
//! another name).
//!
//! ## Colour Levels
//!
//! Each [`Stream`], stdout and stderr, has its own colour level, detected on
//! first use from the environment and from whether that stream is a
//! terminal. A program whose stdout is piped still gets colour on a terminal
//! stderr. [`color_level`] lists the precedence; in short:
//!
//! - `NO_COLOR` turns colour off.
//! - `FORCE_COLOR` (`0` to `3`) and `CLICOLOR_FORCE` decide the level even
//!   when the output is piped.
//! - Piped or redirected output otherwise has no escape sequences.
//! - `COLORTERM=truecolor` and a `TERM` containing `256color` set the depth.
//!
//! ### Overriding
//!
//! [`set_color_level`] overrides both streams for the whole process, and
//! `None` returns to detection. [`with_color_level`] overrides them on the
//! current thread for the duration of a closure, which is what a test wants.
//! The lookup order is scoped override, then process-wide override, then
//! detection.
//!
//! ```rust
//! use spraypaint::{set_color_level, with_color_level, ColorLevel, Colorize};
//!
//! // For the whole process, e.g. from a `--color=always` flag:
//! set_color_level(Some(ColorLevel::TrueColor));
//! set_color_level(None); // back to detection
//!
//! // For one closure on this thread:
//! let plain = with_color_level(ColorLevel::Off, || "x".red().to_string());
//! assert_eq!(plain, "x");
//! ```
//!
//! ### Which stream a render uses
//!
//! A `Display` impl cannot see where its output is going, so a styled value
//! formatted with `println!`, `format!` or `to_string` renders at
//! **stdout's** level. Three routes render at stderr's level:
//! `paint!(stderr, …)`, `styled!(stderr, …)` and `.paint_err()`.
//!
//! This is a known limitation: `eprintln!("{}", x.red())` uses stdout's
//! level, not stderr's. With stdout piped and stderr on a terminal it prints
//! plain text. Write `x.red().paint_err()` or `paint!(stderr, "{red {x}}")`
//! instead.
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
pub use spraypaint_macros::{paint, styled};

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
/// `paint!` and `styled!` are included when the `macros` feature is on.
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
