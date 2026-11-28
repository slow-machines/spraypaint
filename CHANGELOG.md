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
- `repository` field in both crate manifests, so crates.io and docs.rs link back
  to the source.

### Changed

- **Breaking:** the minimum supported Rust version is now 1.85 (was 1.70). The
  declared 1.70 no longer built: `proc-macro2`, `quote` and `syn` require 1.71.
  1.85 is the version chosen in ADR 0010; the edition stays 2021 for now.
- CI: nightly test jobs no longer fail the workflow, so a nightly compiler
  regression cannot block `main`.

### Fixed

- Removed an empty `if` in the `paint!` argument parser that failed Clippy under
  `-D warnings`. No behaviour change.
- Tests that set the process-wide colour level now take a lock first. They ran
  in parallel and overwrote each other's level, so the integration suite failed
  intermittently (24 of 30 local runs).
