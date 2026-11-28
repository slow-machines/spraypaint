//! # spraypaint
//!
//! Terminal string styling for Rust.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use spraypaint::{paint, Colorize};
//!
//! // Primary API: paint! prints directly (like println!)
//! paint!("{red.bold Error:} something went wrong");
//! paint!("Hello {green.italic world}!");
//! paint!(inline, "{yellow Loading...}");   // no newline
//! paint!(stderr, "{red.bold FATAL:} disk full");
//!
//! // Extension trait: chain styles, then call .paint()
//! "Warning".yellow().on_red().italic().paint();
//!
//! // Compose styled values for format strings / loggers
//! let msg = "critical".red().bold();
//! eprintln!("status: {msg}");
//! ```
//!
//! ## Color Levels
//!
//! spraypaint auto-detects terminal color support via environment variables:
//! - `NO_COLOR` → disable all color
//! - `FORCE_COLOR=3` → force truecolor
//! - `COLORTERM=truecolor` → enable RGB
//!
//! Override programmatically:
//! ```rust,no_run
//! use spraypaint::{set_color_level, ColorLevel};
//! set_color_level(ColorLevel::TrueColor);
//! ```
#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![allow(clippy::module_name_repetitions)]

pub(crate) mod ansi;
pub(crate) mod styled;
pub(crate) mod styled_chain;
pub(crate) mod table;

pub(crate) mod color;
pub(crate) mod detect;
pub(crate) mod ext;
pub(crate) mod gradient;
pub(crate) mod style;
pub(crate) mod utils;

pub use color::{AnsiColor, Color, ParseColorError};
pub use detect::{ColorLevel, color_level, set_color_level};
pub use ext::Colorize;
pub use gradient::Gradient;
pub use style::Style;
pub use styled::Styled;
pub use utils::strip_ansi;

pub use spraypaint_macros::paint;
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
    pub use crate::ext::Colorize;
    pub use crate::table::STYLE_TOKENS;
}

/// Common imports: `use spraypaint::prelude::*`.
pub mod prelude {
    pub use crate::color::Color;
    pub use crate::ext::Colorize;
    pub use crate::paint;
    pub use crate::style::Style;
    pub use crate::styled;
}
