# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `GLOSSARY.md` defining the project's vocabulary (template, span, interpolation,
  run, stream, style token, colour level, downgrade), so the 1.0 work uses one
  set of terms.
- `docs/adr/` with ten architecture decision records: four describing the 0.1
  design and six recording the decisions of the
  [1.0 roadmap](https://github.com/slow-machines/spraypaint/issues/1).
- This changelog.

### Fixed

- Removed an empty `if` in the `paint!` argument parser that failed Clippy under
  `-D warnings`. No behaviour change.
