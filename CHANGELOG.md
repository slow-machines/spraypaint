# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Migrating from 0.1

| 0.1 | 0.2 |
|---|---|
| `strip_ansi(s)` returns `String` | Returns `Cow<'_, str>`. Call `.into_owned()` where a `String` is needed. |
| `spraypaint::color::Color` | `spraypaint::Color` |
| `spraypaint::color::AnsiColor` | `spraypaint::AnsiColor` |
| `spraypaint::detect::ColorLevel` | `spraypaint::ColorLevel` |
| `spraypaint::detect::color_level` | `spraypaint::color_level` |
| `spraypaint::detect::set_color_level` | `spraypaint::set_color_level` |
| `spraypaint::ext::Colorize` | `spraypaint::Colorize` |
| `spraypaint::gradient::Gradient` | `spraypaint::Gradient` |
| `spraypaint::style::Style` | `spraypaint::Style` |
| `spraypaint::style::Attrs` | `spraypaint::Attrs` |
| `spraypaint::utils::strip_ansi` | `spraypaint::strip_ansi` |

### Added

- `GLOSSARY.md` defining the project's vocabulary (template, span, interpolation,
  run, stream, style token, colour level, downgrade), so the 1.0 work uses one
  set of terms.
- `docs/adr/` with ten architecture decision records: four describing the 0.1
  design and six recording the decisions of the
  [1.0 roadmap](https://github.com/slow-machines/spraypaint/issues/1).
- This changelog.
- `repository` field in both crate manifests, so crates.io and docs.rs link back
  to the source.

### Changed

- The named colour, `bright_` colour, `on_` background and attribute methods on
  `Colorize`, `Styled` and `Style` are generated from one internal table of
  style tokens instead of being written by hand three times, so the three types
  cannot drift apart (ADR 0008). No public API change. A new test fails when the
  style tokens a template accepts and the table disagree; the macro crate keeps
  its tokens in one list and exposes it to that test through a hidden macro.
- `spraypaint-macros` is split into `template`, `tokens` and `codegen` modules,
  and the `Styled` chaining methods move to their own module, to keep source
  files within 200 lines. Code moved unchanged; no behaviour change.
- **Breaking:** the minimum supported Rust version is now 1.85 (was 1.70). The
  declared 1.70 no longer built: `proc-macro2`, `quote` and `syn` require 1.71.
  1.85 is the version chosen in ADR 0010.
- **Breaking:** `strip_ansi` returns `Cow<'_, str>` instead of `String`, so text
  without escape sequences is borrowed rather than copied. It now also strips
  OSC sequences (`ESC ]` terminated by BEL or by `ESC \`) as well as CSI, so a
  later hyperlink feature does not change its contract. An unterminated CSI or
  OSC sequence is stripped to the end of the input.
- **Breaking:** the modules `color`, `detect`, `ext`, `gradient`, `style` and
  `utils` are private. Every public item is imported from the crate root (or
  `prelude`), so the crate's internal layout can change after 1.0 without
  breaking callers (ADR 0008). `AnsiColor`, which was only reachable as
  `spraypaint::color::AnsiColor`, is now re-exported from the root. The
  migration table lists every path that stops working.
- `paint!` and `styled!` expand only to paths under the hidden
  `spraypaint::__private` module, which carries no semver promise, instead of
  to `spraypaint::Colorize`. A unit test in `spraypaint-macros` fails if an
  expansion names any other `spraypaint` path. To make expansions testable the
  macro crate gains `expand` and `input` modules; no behaviour change.
- Both crates use edition 2024 and the workspace uses `resolver = "3"`, so
  dependency resolution respects the declared MSRV. No public API change.
- CI: a dedicated job checks the library targets on Rust 1.85 on every push,
  replacing the 1.85 entries in the test matrix. A dependency release or a new
  language feature can no longer break the MSRV unnoticed.
- CI: nightly test jobs no longer fail the workflow, so a nightly compiler
  regression cannot block `main`.

### Fixed

- Removed an empty `if` in the `paint!` argument parser that failed Clippy under
  `-D warnings`. No behaviour change.
- Tests that set the process-wide colour level now take a lock first. They ran
  in parallel and overwrote each other's level, so the integration suite failed
  intermittently (24 of 30 local runs).
