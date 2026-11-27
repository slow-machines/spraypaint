# Release tooling for 1.0: semver checks, macro tests, coverage

Research for issue #4. Sources were read on 2026-11-27/28; tool versions quoted
are the ones current on that date. Every claim carries the URL of the primary
source it came from. Statements marked **Unverified** could not be confirmed
against a primary source; statements marked **Inference** are reasoning from
cited facts, not something a source states outright.

This document lays out options. It does not pick the release checklist.

## Starting point (this repo, at 0.1.2)

- Workspace of two crates, `spraypaint` and `spraypaint-macros`, both `0.1.2`,
  both `rust-version = "1.70"`, `resolver = "2"`, no `Cargo.lock` committed
  (`Cargo.lock` is in `.gitignore`).
  Source: `Cargo.toml`, `spraypaint/Cargo.toml`, `spraypaint-macros/Cargo.toml`, `.gitignore`.
- `spraypaint-macros` exports two function-like proc macros, `paint!` and
  `styled!`, re-exported from `spraypaint`. It has no tests. Its doc examples
  are fenced as `text` and `rust,ignore`, so they are not compiled as doctests.
  Source: `spraypaint-macros/src/lib.rs`, `spraypaint/src/lib.rs` lines 58-59.
- CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`,
  `cargo clippy --all -- -D warnings`, `cargo test --all` on
  {ubuntu, macos, windows} x {stable, nightly, 1.70}, and nightly `cargo doc`.
  There is no semver check, coverage job, changelog, or release workflow.
- The most recent CI run on `main` (2026-04-09, run 24165319240) concluded
  `failure`: Clippy failed, all three `Rust 1.70` test jobs failed, and
  `macos-latest / nightly` failed. The logs were no longer retrievable, so the
  causes are **Unverified**.
  Source: `gh run view 24165319240 --repo slow-machines/spraypaint`
  (https://github.com/slow-machines/spraypaint/actions/runs/24165319240).
- Neither manifest sets `repository`.

## 1. cargo-semver-checks

Version at time of reading: 0.51.0, released 2026-10-03
(https://github.com/obi1kenobi/cargo-semver-checks/releases/latest).

### How it works

- It analyses the crate's API through rustdoc: lints are queries over rustdoc's
  JSON output. By default the baseline is the previous version on crates.io;
  `--baseline-version`, `--baseline-rev`, `--baseline-root` and
  `--baseline-rustdoc` select a different baseline.
  https://github.com/obi1kenobi/cargo-semver-checks/blob/main/README.md
- Each lint has a required bump of `major` or `minor`. The README's examples
  for a major bump are `1.2.3 -> 2.0.0` and `0.5.2 -> 0.6.0`; for minor,
  `1.2.3 -> 1.3.0` and `0.5.2 -> 0.5.3`.
  https://github.com/obi1kenobi/cargo-semver-checks/blob/main/README.md
- Rustdoc JSON is unstable and its format changes between Rust versions. Each
  release supports at least the then-current stable and beta; nightly is best
  effort. The tool's own compile MSRV is in its `Cargo.toml` (`rust-version =
  "1.93"` at 0.51.0).
  https://github.com/obi1kenobi/cargo-semver-checks/blob/main/README.md ,
  https://github.com/obi1kenobi/cargo-semver-checks/blob/main/Cargo.toml
- By default it checks all features except ones named `unstable`, `nightly`,
  `bench`, `no_std`, or prefixed `_`, `unstable-`, `unstable_`.
  https://github.com/obi1kenobi/cargo-semver-checks/blob/main/README.md

### What it catches

- The lint set is the `src/lints/*.ron` directory: 275 lint files at the time
  of reading. They cover removed/renamed items, struct/enum/union shape
  changes, `#[non_exhaustive]` and `repr` changes, trait method and sealing
  changes, function signature arity/ABI/`unsafe`/`const` changes, added
  `#[must_use]`/deprecations, and Cargo feature removals.
  https://github.com/obi1kenobi/cargo-semver-checks/tree/main/src/lints
- Design goal: no false positives; a reported false positive is treated as a bug.
  https://github.com/obi1kenobi/cargo-semver-checks/blob/main/README.md

### What it misses

- The README answers "will it catch every semver violation" with "No, it will
  not — not yet!". Named gaps: breaking type changes (a field's or parameter's
  type), breaking changes in generics or lifetimes, and breaking changes that
  only exist under a subset of features.
  https://github.com/obi1kenobi/cargo-semver-checks/blob/main/README.md
- It does not treat an MSRV bump as a major change ("MSRV bumps are _not_
  considered major changes").
  https://github.com/obi1kenobi/cargo-semver-checks/blob/main/README.md
  Cargo's own guidance agrees: raising the required Rust version is "generally
  recommended to treat ... as a minor change".
  https://doc.rust-lang.org/cargo/reference/semver.html#env-new-rust
- The Cargo SemVer reference has no guidance on macros at all (neither
  `macro_rules!` nor proc macros).
  https://doc.rust-lang.org/cargo/reference/semver.html

### Proc-macro crates

- Proc-macro lints exist. The tracking issue "New lints: Breaking changes in
  macros" (closed 2024-12-16) lists what was added: removal of a declarative
  macro, of a function-like proc macro, of an attribute proc macro, of a derive
  proc macro, removal of a derive helper attribute, and macros becoming
  `#[doc(hidden)]`.
  https://github.com/obi1kenobi/cargo-semver-checks/issues/946
- The current lint directory contains `function_like_proc_macro_missing`,
  `attribute_proc_macro_missing`, `derive_proc_macro_missing`,
  `derive_helper_attr_removed`, `proc_macro_now_doc_hidden`,
  `proc_macro_marked_deprecated`, plus `declarative_macro_missing`,
  `macro_no_longer_exported`, `macro_now_doc_hidden`, `macro_marked_deprecated`.
  https://github.com/obi1kenobi/cargo-semver-checks/tree/main/src/lints
- `function_like_proc_macro_missing` is `required_update: Major`; its query
  matches a public `FunctionLikeProcMacro` in the baseline that has no
  counterpart at the same importable path in the current crate.
  https://github.com/obi1kenobi/cargo-semver-checks/blob/main/src/lints/function_like_proc_macro_missing.ron
- **Inference:** every proc-macro lint above is about a macro's *existence,
  visibility or deprecation*. None inspects what input a macro accepts or what
  it expands to. For `paint!`/`styled!` that means the template grammar
  (accepted style names, the `inline`/`stderr` mode idents, `{expr}`
  interpolation) and the generated code (which hard-codes `::spraypaint::Colorize`
  and method names such as `.rgb()`/`.hex()`) are outside what the tool can
  see. Basis: the lint list above; no source states this limitation in so many
  words, so treat it as **Unverified** beyond that list.
- **Unverified:** whether running the tool against the `spraypaint-macros`
  package of *this* workspace produces any operational problem. I did not run it.

### The 0.1.2 -> 1.0.0 release itself

- **Inference:** `0.1.2 -> 1.0.0` is a major bump, and a major bump satisfies
  every lint, so the check cannot fail on the 1.0.0 release. Its value starts
  with 1.0.1/1.1.0. Before then it can still be used as a report: comparing
  current `main` against 0.1.2 lists the breaking changes that 1.0 will ship.
  Basis: lint `required_update` levels are only `major`/`minor`
  (https://github.com/obi1kenobi/cargo-semver-checks/blob/main/README.md) and
  Cargo's rule that for `0.y.z` a change in `y` is the major one
  (https://doc.rust-lang.org/cargo/reference/semver.html).
- The GitHub Action has a `release-type` input (`major`, `minor`, `patch`)
  that overrides the bump otherwise derived from the `Cargo.toml` version.
  https://github.com/obi1kenobi/cargo-semver-checks-action/blob/main/README.md

### GitHub Action

- `uses: obi1kenobi/cargo-semver-checks-action@v2`; the README places it right
  before `cargo publish`.
  https://github.com/obi1kenobi/cargo-semver-checks-action/blob/main/README.md
- With no `package` input, "all packages defined in the Cargo.toml file are
  processed"; `package`/`exclude` narrow that.
- The baseline is "the latest normal (not pre-release or yanked) version
  published on crates.io". It does not compare against a PR's target branch by
  default; `baseline-version`, `baseline-rev`, `baseline-root` override.
- It installs the latest stable Rust and ignores `rust-toolchain.toml` unless
  `rust-toolchain` is set (`manual` uses the preinstalled toolchain).
- It caches rustdoc output keyed on OS, rustc version, tool version and a hash
  of all `Cargo.lock` files.
  All from: https://github.com/obi1kenobi/cargo-semver-checks-action/blob/main/README.md
- Consequence for a PR gate: because the baseline is the last crates.io
  release and the required bump is derived from the manifest version, a PR
  that makes a breaking change fails until the version in `Cargo.toml` is
  bumped accordingly. (**Inference** from the two bullet points above.)

## 2. Compile-fail tests for the macros

### trybuild

Version at time of reading: 1.0.125, `rust-version = "1.88"`, edition 2024.
https://github.com/dtolnay/trybuild/blob/master/Cargo.toml

- Tests are declared from a normal `#[test]`:
  `trybuild::TestCases::new().compile_fail("tests/ui/*.rs")`. Each file is
  compiled on its own and must fail; the compiler output must match an
  adjacent `*.stderr` file. A `compile_fail` case that compiles is a failure.
  `t.pass(...)` cases must compile and run a non-panicking `main`.
  https://github.com/dtolnay/trybuild/blob/master/README.md
- Workflow: a missing `.stderr` is written to a `wip/` directory to be moved
  into place; `TRYBUILD=overwrite cargo test` writes them in place. The README
  says to review with `git diff` and that hand-writing them is not recommended.
  https://github.com/dtolnay/trybuild/blob/master/README.md
- Scope advice from the README ("What to test"): write tests for anything
  where you want to find out when the user-facing compiler output changes; do
  not test things like calling an API with a wrongly-typed argument.
  https://docs.rs/trybuild/latest/trybuild/

### How stable the `.stderr` files are

- trybuild compares the whole (normalized) diagnostic text. Its normalizer
  rewrites paths, strips "could not compile"/"for more information" trailers,
  unindents, etc., and keeps a list of older normalization variants so that
  snapshots saved with an older trybuild keep passing. That handles
  *environment* differences, not changes in rustc's wording.
  https://github.com/dtolnay/trybuild/blob/master/src/normalize.rs
- The README's only stated environment caveat: rustc's diagnostics "can vary
  as a function of whether the `rust-src` Rustup component is installed", with
  a suggested `rust-toolchain.toml` listing `rust-src`.
  https://github.com/dtolnay/trybuild/blob/master/README.md
- The crate docs frame expected output changing "as a consequence of changes
  in the Rust compiler" as a normal event that the tests exist to surface.
  https://docs.rs/trybuild/latest/trybuild/
- Requests for looser matching were closed without adding it: "Alternative to
  full-string matching" (#320) and "Feature request: More flexible .stderr
  comparison" (#317) are closed; "Allow enabling `-Zui-testing=yes`" (#315) is
  open; "output is sensitive to terminal width" (#324) is closed.
  https://github.com/dtolnay/trybuild/issues/320 ,
  https://github.com/dtolnay/trybuild/issues/317 ,
  https://github.com/dtolnay/trybuild/issues/315 ,
  https://github.com/dtolnay/trybuild/issues/324
  **Unverified:** the resolution of each (I read titles and states, not the threads).
- **Unverified:** I found no first-party statement quantifying how often
  stable-to-stable rustc releases change diagnostics for `compile_error!`-style
  macro errors. For this crate the errors are produced by `syn::Error` with the
  macro's own message text (`spraypaint-macros/src/lib.rs`), so the
  rustc-controlled parts are the surrounding frame (labels, spans, notes).

### How projects pin them

Two patterns observed in first-party test harnesses:

- Run the UI tests on exactly one toolchain channel and skip elsewhere.
  `thiserror` gates on nightly:
  `#[rustversion::attr(not(nightly), ignore = "requires nightly")]` on the
  trybuild test.
  https://github.com/dtolnay/thiserror/blob/master/tests/compiletest.rs
  (`rustversion` 1.0.23 declares `rust-version = "1.31"`:
  https://github.com/dtolnay/rustversion/blob/master/Cargo.toml)
- Run them wherever `cargo test` runs, with no version gate. `tokio`'s
  `tests-build` harness only gates on `miri` and on Cargo features.
  https://github.com/tokio-rs/tokio/blob/master/tests-build/tests/macros.rs
- A third lever, from trybuild's README: commit a `rust-toolchain.toml` so
  local and CI environments match.
  https://github.com/dtolnay/trybuild/blob/master/README.md
  Note the semver-checks action ignores `rust-toolchain.toml` by default (see
  section 1), and such a file would also change what toolchain contributors
  build with locally.

### The MSRV interaction (matters for this repo)

- trybuild 1.0.125 requires Rust 1.88; the newest trybuild that declares a
  `rust-version` of 1.70 or lower is 1.0.111.
  https://index.crates.io/tr/yb/trybuild
- Cargo's `rust-version` enforcement "affects all Cargo targets in the
  package, including binaries, examples, test suites, benchmarks", and building
  on an older toolchain is an error.
  https://doc.rust-lang.org/cargo/reference/rust-version.html
- **Inference:** adding current trybuild as a dev-dependency makes
  `cargo test` on the 1.70 matrix leg fail, independent of whether the test
  itself is `#[ignore]`d, because dev-dependencies are built for test targets.
  See section 4 for the general pitfall and the ways around it.

### Alternatives

- **`ui_test`**: "A test runner that builds tests with rustc or cargo" and
  compares output with files checked into git. Tests carry inline `//~ ERROR`
  style annotations (matching by level and message text, or by diagnostic
  code), and `//@normalize-stderr-test` regex replacements are supported. It
  requires `harness = false` for the test target and "only supports `ui`
  tests". It detects proc-macro aux builds automatically.
  https://github.com/oli-obk/ui_test/blob/main/README.md
  **Unverified:** its MSRV and its stability guarantees (the README states neither).
- **`compile_fail` doctests**: rustdoc's built-in attribute; the test passes
  if the block fails to compile. It asserts only *that* compilation fails, not
  the message, and the rustdoc book warns that "code failing with the current
  Rust release may work in a future release".
  https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html
  No extra dependency, so no MSRV effect.
- **Unit-testing the parser directly**: `proc_macro` types cannot be used in a
  unit test ("nothing that uses `proc_macro` can be executed from a unit
  test"), but `proc_macro2` types "may exist anywhere including non-macro
  code".
  https://github.com/dtolnay/proc-macro2/blob/master/README.md
  In this crate `parse_template`, `parse_style_spec`, `looks_like_style_spec`
  and `build_method_chain` already take and return `proc_macro2`/`syn` types
  only (`spraypaint-macros/src/lib.rs`), so `#[cfg(test)]` unit tests could
  assert on `syn::Error` messages without a UI-test harness. This tests the
  error *text and conditions*, not the rendered diagnostic or its span.
  (**Inference** from the README statement plus the code; not run.)

## 3. Coverage

### cargo-llvm-cov

- A wrapper around rustc's `-C instrument-coverage`. Reports line, region and
  (nightly-only, unstable) branch coverage.
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md
- Proc macros: the README lists "Support for proc-macro, including coverage of
  UI tests" and names trybuild and ui_test. With `--no-rustc-wrapper` together
  with `--target`, "coverage for proc-macro and build script will not be
  displayed".
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md ,
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/docs/cargo-llvm-cov.txt
- Thresholds: `--fail-under-lines MIN`, `--fail-under-regions MIN`,
  `--fail-under-functions MIN` ("Exit with a status of 1 if the total ...
  coverage is less than MIN percent"), plus `--fail-under-file-lines` and
  `--fail-uncovered-{lines,regions,functions} MAX`.
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/docs/cargo-llvm-cov.txt
- Doctests are off by default "because nightly-only features are required"
  (`--doctests`, unstable, "has known issues").
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md
- Exclusions: `#[coverage(off)]` via
  `#[cfg_attr(coverage_nightly, coverage(off))]`; `cfg(coverage)` is always
  set under the tool. Files under `tests/` and `*_tests.rs` are excluded from
  the report by default.
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md
- Workspace flags: `--workspace`, `-p`, `--exclude`, `--exclude-from-test`,
  `--exclude-from-report`. Outputs: text, `--html`, `--json`, `--lcov`,
  `--codecov`, `--cobertura`.
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md
- Requirements: rustc 1.87+ to install from source, Cargo 1.60+ to run.
  Windows MSVC x86_64/i686 are confirmed to work.
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md
- CI: the README's example installs with
  `taiki-e/install-action@cargo-llvm-cov` and runs
  `cargo llvm-cov --all-features --workspace --lcov --output-path lcov.info`,
  then uploads with `codecov/codecov-action@v5`.
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md
  A threshold gate needs no external service: add `--fail-under-lines 80` to
  the command (flag semantics as cited above).

### cargo-tarpaulin

- On Linux the default backend is ptrace and "will only work on x86_64
  processors"; `--engine llvm` switches to LLVM instrumentation.
  https://github.com/xd009642/tarpaulin/blob/develop/README.md
- Line coverage only; the help text reads "Branch coverage: NOT IMPLEMENTED".
  https://github.com/xd009642/tarpaulin/blob/develop/README.md
- Proc macros: "Normally, Tarpaulin can't report on code coverage within the
  code for a procedural macro." The documented workaround is a test that
  expands the macro at run time using the `runtime-macros` crate.
  https://github.com/xd009642/tarpaulin/blob/develop/README.md
- Threshold: `--fail-under` ("percentage threshold for failure ranging from
  0-100"). Config can live in `tarpaulin.toml`/`.tarpaulin.toml`.
  https://github.com/xd009642/tarpaulin/blob/develop/README.md
- Caveats it documents: results "may still contain minor inaccuracies";
  ptrace mode may not work with tests that use unix signals; under the LLVM
  engine a test with a non-zero exit code returns no coverage data.
  https://github.com/xd009642/tarpaulin/blob/develop/README.md
- CI example uses the `xd009642/tarpaulin` container with
  `--security-opt seccomp=unconfined`.
  https://github.com/xd009642/tarpaulin/blob/develop/README.md

### What "80%" would be measuring here

- Under cargo-llvm-cov, proc-macro code executed while compiling test targets
  is included, and so is code executed by trybuild cases. Under tarpaulin's
  documented default it is not. So the same test suite yields different
  workspace percentages on the two tools, and under tarpaulin the macro crate's
  parser would count as uncovered unless tested through `runtime-macros` or
  unit tests. (**Inference** from the two tools' proc-macro statements above.)
- **Unverified:** the current coverage percentage of either crate. I did not
  run a coverage tool.
- The quality bar says "80% test coverage" without naming the metric.
  cargo-llvm-cov can gate lines, regions and functions separately; tarpaulin
  gates lines only (sources above).

## 4. MSRV verification

### What `rust-version` promises

- Cargo errors when the package is compiled on an older toolchain; this
  "affects all Cargo targets in the package". Support expectations listed by
  the Cargo book include "Complete" (all functionality available on the
  supported versions under every feature) and "Verified" (functionality is
  verified on supported versions, "including automated testing").
  https://doc.rust-lang.org/cargo/reference/rust-version.html
- The same page says dependencies are expected to have *at least one*
  compatible version matching the requirement, but the requirement is "**not**
  expected" to exclude incompatible versions.
  https://doc.rust-lang.org/cargo/reference/rust-version.html

### Dependency resolution and MSRV

- MSRV-aware resolution is controlled by `resolver.incompatible-rust-versions`
  (`allow` or `fallback`; env `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS`).
  `fallback` "is respected as of 1.84".
  https://doc.rust-lang.org/cargo/reference/config.html#resolverincompatible-rust-versions
- `resolver = "3"` (the edition 2024 default, requires Rust 1.84+) changes the
  default from `allow` to `fallback`. This workspace uses `resolver = "2"`.
  https://doc.rust-lang.org/cargo/reference/resolver.html#resolver-versions
- State of this crate's direct dependencies on the read date
  (crates.io sparse index, `rust_version` field):
  - `proc-macro2` latest 1.0.107 requires 1.71; newest <= 1.70 is 1.0.106.
    https://index.crates.io/pr/oc/proc-macro2
  - `quote` latest 1.0.47 requires 1.71.
    https://index.crates.io/qu/ot/quote
  - `syn` latest 2.x is 2.0.119 and requires 1.71; newest 2.x <= 1.70 is 2.0.114.
    https://index.crates.io/3/s/syn
  - `bitflags` 2.13.2 declares 1.56.
    https://github.com/bitflags/bitflags/blob/main/Cargo.toml
- **Inference:** with no committed lockfile, `resolver = "2"` (`allow`), and a
  1.70 toolchain (which predates `fallback` support), a fresh resolve selects
  the newest `proc-macro2`/`quote`/`syn 2.x`, which declare 1.71. That is
  consistent with the failing `Rust 1.70` jobs in the last CI run, but the
  logs were not available, so the actual cause of those failures is
  **Unverified**. Either way, the declared MSRV of 1.70 is not currently
  demonstrated by CI.

### Tools

- **cargo-msrv**: "find, set, show or verify the MSRV". `cargo msrv verify`
  reads `package.rust-version` (or `package.metadata.msrv`) and exits non-zero
  if the check fails. The check command defaults to `cargo check`; `find`
  bisects by default. A custom check command can follow `--`, but "cargo-msrv
  isn't workspace aware when custom check commands are used". Package
  selection mirrors Cargo (`--workspace`, `--package`, `--exclude`).
  https://gribnau.dev/cargo-msrv/ ,
  https://gribnau.dev/cargo-msrv/commands/verify.html ,
  https://gribnau.dev/cargo-msrv/commands/find.html ,
  https://gribnau.dev/cargo-msrv/getting-started/cargo-workspace.html
- **cargo-hack**: `--rust-version` performs the command "on the Rust version
  of `package.rust-version` field in `Cargo.toml`"; `--version-range` covers
  an inclusive range. `--no-dev-deps` performs the command "without
  dev-dependencies" by temporarily editing the real `Cargo.toml` and restoring
  it. `--workspace` runs members one at a time rather than unified. Install in
  CI with `taiki-e/install-action@cargo-hack`.
  https://github.com/taiki-e/cargo-hack/blob/main/README.md
- The Cargo book itself points to both: cargo-msrv "to find the minimum
  `rust-version` compatible with your project as-is", and cargo-hack because
  "verifying specific packages under specific Rust versions can get
  complicated".
  https://doc.rust-lang.org/cargo/reference/rust-version.html

### The dev-dependency pitfall

- Dev-dependencies are built for test/example/bench targets, so
  `cargo test` on the MSRV toolchain compiles them and is subject to their
  `rust-version`. cargo-hack's `--no-dev-deps` exists as a workaround for
  dev-dependencies leaking into normal builds (it cites rust-lang/cargo#4866).
  https://github.com/taiki-e/cargo-hack/blob/main/README.md ,
  https://doc.rust-lang.org/cargo/reference/resolver.html (dev-dependency
  feature unification happens when "built as a test or example")
- Concrete case for this repo: trybuild 1.0.125 needs 1.88 (section 2), so the
  existing `cargo test --all` leg on 1.70 would stop working once it is a
  dev-dependency.
- Ways projects separate "library builds on MSRV" from "tests run on MSRV"
  (each is a combination of facts cited above; the combinations are
  **Inference**):
  1. MSRV leg runs `cargo check` only (what `cargo msrv verify` does by
     default), tests run on stable. Weaker than Cargo's "Verified"
     expectation, which names automated testing.
  2. MSRV leg runs `cargo hack check --rust-version --no-dev-deps`.
  3. Pin dev-dependencies to versions whose `rust-version` fits (for trybuild,
     `=1.0.111` or lower), accepting an old harness.
  4. Put UI tests in a separate, unpublished workspace member so the published
     crates have no dev-dependency on the harness. (tokio's `tests-build`
     directory is an instance of a separate test crate:
     https://github.com/tokio-rs/tokio/tree/master/tests-build)
  5. Commit a `Cargo.lock` (or a CI-only MSRV lockfile) so the MSRV leg
     resolves known-compatible versions. **Unverified:** I did not find Cargo
     documentation recommending a specific lockfile practice for libraries in
     the pages read.
  6. Raise the MSRV. Cargo treats this as a minor incompatibility
     (https://doc.rust-lang.org/cargo/reference/semver.html#env-new-rust); at
     1.84+ `resolver = "3"` makes resolution MSRV-aware by default.

## 5. Changelog and release automation

`CHANGELOG.md` does not exist yet. Three tools, which overlap:

### release-plz

- Opens a release PR from CI on every commit to the default branch; updates
  versions from Conventional Commits; updates the changelog "with git-cliff,
  using the keep a changelog format by default"; runs cargo-semver-checks;
  publishes after the PR merges; creates a tag per released package and
  GitHub releases. Supports Cargo workspaces.
  https://release-plz.dev/docs
- Version derivation: `fix:` -> patch, `feat:` -> minor, `!`/`BREAKING
  CHANGE:` -> major; "Commits that don't follow the Conventional Commit format
  result in a SemVer patch bump" and are listed under `### Other`.
  https://release-plz.dev/docs/changelog/format ,
  https://release-plz.dev/docs/faq
- The release PR can be edited like any PR, and the version can be set
  manually or with `release-plz set-version`.
  https://release-plz.dev/docs/faq
- Semver check integration: runs cargo-semver-checks for packages with a
  library target (`lib`, `rlib` or `dylib` crate type) and annotates the PR
  with "API compatible changes" or "API breaking changes" plus the report. It
  is skipped when there is no such library target. The docs repeat that not
  all violations are caught.
  https://release-plz.dev/docs/semver-check
  **Inference:** `spraypaint-macros` is `proc-macro = true`, which is not one
  of the listed crate types, so by that wording release-plz would skip the
  semver check for it. **Unverified** by running it.
- Versioning two crates together: `version_group` — "If two or more packages
  share the same `version_group` then release-plz will assign the same version
  to them (the highest among the next versions of the packages)".
  A single shared changelog: `changelog_path` can point several packages at one
  file; `changelog_include` pulls another package's commits into a package's
  changelog. Default tag name is `{{ package }}-v{{ version }}` when the
  workspace has more than one public package.
  https://release-plz.dev/docs/config
- GitHub Actions: two jobs on push to `main` using `release-plz/action` with
  `command: release` and `command: release-pr`, `fetch-depth: 0`, and the
  repository setting that allows Actions to create pull requests. Publishing
  uses either a `CARGO_REGISTRY_TOKEN` secret or crates.io trusted publishing
  (`id-token: write`, no token secret); trusted publishing must be configured
  per crate and cannot be used for a crate's first publish.
  https://release-plz.dev/docs/github/quickstart
  **Unverified:** the current version tag of `release-plz/action` (the page
  rendering obscured it).

### cargo-release

- A local CLI that runs discrete steps: `version`, `replace`, `hook`,
  `commit`, `publish`, `tag`, `push` (and `changes`, `owner`). Dry-run is the
  default; `-x/--execute` performs the release.
  https://github.com/crate-ci/cargo-release/blob/master/docs/reference.md
- Workspace: `shared-version` (default `false`) — "Ensure all crates with
  `shared-version` are the same version"; `consolidate-commits` (default
  `true`) uses one commit for the bump; `dependent-version` (default
  `"upgrade"`) handles path dependencies between members; default `tag-prefix`
  is `""` at the repo root and `"{{crate_name}}-"` otherwise. Config lives in
  `release.toml`, `[workspace.metadata.release]` or `[package.metadata.release]`.
  https://github.com/crate-ci/cargo-release/blob/master/docs/reference.md
- Changelog: "At the moment, `cargo release` is unopinionated in its support
  for CHANGELOGs". Two documented routes: git-cliff as a `pre-release-hook`,
  or `pre-release-replacements` that rewrite an `Unreleased` heading in a
  hand-written Keep a Changelog file. For once-per-release tasks in a
  workspace it advises putting them on one "representative" package.
  https://github.com/crate-ci/cargo-release/blob/master/docs/faq.md
- It has no built-in semver check (none is listed among its steps or config
  fields in the reference above); one could be run as a `pre-release-hook`.
  (**Inference**.)

### git-cliff

- Generates a changelog from git history "by utilizing conventional commits as
  well as regex-powered custom parsers"; configured in `cliff.toml`
  (`git-cliff --init`).
  https://git-cliff.org/docs/
- Relevant flags: `--unreleased`, `--latest`, `--prepend <file>`, `--tag`,
  `--bump` ("Bumps the version for unreleased changes"), `--bumped-version`,
  `--include-path`/`--exclude-path` for per-directory changelogs.
  https://git-cliff.org/docs/usage/args
- It only writes the changelog. It is the engine release-plz embeds ("by using
  git-cliff as a library", https://release-plz.dev/docs/changelog) and the
  hook cargo-release suggests.

### Common dependency: commit style

- release-plz and git-cliff both derive content from commit messages
  (sources above). This repo's recent history is not in Conventional Commit
  form (`git log`: "cleanup", "Update version numbers for ...", "Remove logo
  image file"). Under release-plz's documented rules those commits all become
  patch bumps under `### Other`.
- A hand-maintained Keep a Changelog file (the cargo-release
  `pre-release-replacements` route) does not depend on commit style.

## 6. docs.rs and crates.io metadata

- `[package.metadata.docs.rs]` keys: `features` (default `[]`),
  `all-features` (`false`), `no-default-features` (`false`), `default-target`
  (`x86_64-unknown-linux-gnu`), `targets` (default: five tier-one targets;
  `[]` builds only the default target), `additional-targets`, `rustc-args`,
  `rustdoc-args`, `cargo-args`.
  https://docs.rs/about/metadata
- docs.rs builds with nightly in a sandbox with no network access; the
  `docsrs` cfg is set for the final rustdoc invocation (usable as
  `#[cfg(docsrs)]`, not applied to dependencies); limits are 6.4 GB RAM and
  15 minutes of rustdoc time. `cargo docs-rs` is suggested for catching build
  problems in CI.
  https://docs.rs/about/builds
- Neither crate has Cargo features, so `all-features`/`features` change
  nothing today (manifests). `targets = ["x86_64-unknown-linux-gnu"]` is what
  trybuild itself sets, alongside `rustdoc-args` such as
  `--generate-link-to-definition`.
  https://github.com/dtolnay/trybuild/blob/master/Cargo.toml
  **Unverified:** whether spraypaint's docs differ per target (it has
  terminal-detection code in `spraypaint/src/detect.rs`; I did not check for
  `cfg(target_os)`-gated public items).
- `repository`: "should be a URL to the source repository for your package".
  It is missing from both manifests. cargo-release exposes it as the
  `{{repository}}` template variable for changelog compare links.
  https://doc.rust-lang.org/cargo/reference/manifest.html#the-repository-field ,
  https://github.com/crate-ci/cargo-release/blob/master/docs/faq.md
- `documentation`: if omitted, "crates.io will automatically link your crate
  to the corresponding docs.rs page". Both manifests set it explicitly to the
  docs.rs URL, which is redundant but harmless.
  https://doc.rust-lang.org/cargo/reference/manifest.html#the-documentation-field
- `homepage` should only be set for a dedicated site distinct from the
  repository and docs.
  https://doc.rust-lang.org/cargo/reference/manifest.html#the-homepage-field
- `keywords` and `categories`: crates.io allows at most 5 each; categories
  must match a slug exactly. `spraypaint` and `spraypaint-macros` each already
  use 5 keywords and 1 category.
  https://doc.rust-lang.org/cargo/reference/manifest.html#the-keywords-field
- `readme = "../README.md"` points outside the package directory in both
  manifests. The manifest reference describes `readme` as "the path to a file
  in the package root". Versions 0.1.0-0.1.2 are published with this setting
  (https://index.crates.io/sp/ra/spraypaint), so it works in practice;
  **Unverified** how Cargo packages an out-of-root readme (not covered on the
  page read).
  https://doc.rust-lang.org/cargo/reference/manifest.html#the-readme-field
- `include`/`exclude` control what is packaged; default is everything in the
  package root.
  https://doc.rust-lang.org/cargo/reference/manifest.html#the-exclude-and-include-fields
- `[lints]` in `Cargo.toml` sets lint levels for the package and is respected
  as of Rust 1.74, i.e. above the current 1.70 MSRV.
  https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section

## 7. Clippy (part of the quality bar)

- The Clippy book's CI example is `cargo clippy --all-targets --all-features`
  with `RUSTFLAGS: "-Dwarnings"`; `--all-targets` extends linting to tests,
  examples and benches.
  https://doc.rust-lang.org/clippy/continuous_integration/github_actions.html
- This repo runs `cargo clippy --all -- -D warnings`, without
  `--all-targets`, so test and example code is not linted. `--all` is a
  deprecated alias of `--workspace` in cargo-llvm-cov's help; **Unverified**
  for `cargo clippy` itself from the pages read.
  https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md
- Clippy has an `incompatible_msrv` lint that uses `rust-version`.
  https://doc.rust-lang.org/cargo/reference/rust-version.html
- CI uses `dtolnay/rust-toolchain@stable` for Clippy, so new lints in each
  stable release can turn the job red without a code change. (**Inference**;
  Cargo's SemVer page lists "new lints" under tooling compatibility:
  https://doc.rust-lang.org/cargo/reference/semver.html)

## Implications for spraypaint

Options and trade-offs per area. No decision is made here.

**Semver check**

- *Option A: `cargo-semver-checks-action@v2` as a PR job.* Cheap to add,
  checks both crates against crates.io 0.1.2. Trade-off: until 1.0.0 is
  published it reports every intended 1.0 break unless the manifest version is
  already bumped; it cannot fail the 0.1.2 -> 1.0.0 release; and for the macro
  crate it only sees whether `paint!`/`styled!` still exist.
- *Option B: run it only in the release workflow (directly, or via
  release-plz).* No PR noise; breaks are found late.
- *Either way:* the macro template grammar and generated code are an API
  surface the tool does not model. Whatever guards those has to come from
  tests (section 2), so "automated semver check in CI" and "compile-fail tests
  for the macros" are not independent items for this crate.

**Compile-fail tests**

- *trybuild:* de facto standard, exact-diagnostic snapshots, coverage counted
  by cargo-llvm-cov. Trade-offs: current trybuild needs Rust 1.88 against an
  MSRV of 1.70; snapshots need a pinning policy (one channel via `rustversion`,
  or a `rust-toolchain.toml`, or accept re-blessing when stable changes).
- *ui_test:* annotation-based matching and regex normalization reduce snapshot
  churn; needs `harness = false`; MSRV and stability unverified.
- *`compile_fail` doctests:* zero dependencies, no MSRV impact; assert failure
  only, not the message, so they would not catch a regression in the hint
  text the macros emit.
- *Unit tests on the parser functions:* no harness, run on every toolchain
  including 1.70, pin the error message text; do not exercise the real
  expansion path or spans. Can be combined with a small trybuild/ui suite.
- Where the tests live (in `spraypaint-macros`, in `spraypaint`, or in a third
  unpublished member) determines which published crate, if any, gains the
  dev-dependency and therefore which one's MSRV leg is affected.

**Coverage**

- *cargo-llvm-cov with `--fail-under-lines 80`:* measures proc-macro code and
  trybuild runs, works on all three CI OSes, gate needs no external service.
  Needs a decision on which metric "80%" means (lines / regions / functions)
  and whether the gate is workspace-wide or per crate.
- *cargo-tarpaulin with `--fail-under 80`:* lines only; by its own docs does
  not normally measure proc-macro code, so the macro crate would need
  `runtime-macros`-style tests or unit tests to count. Default engine is
  Linux x86_64 ptrace.
- Current coverage is unknown; the gap to 80% determines how much work this
  item is.

**MSRV**

- The declared 1.70 is not currently verified: the last CI run's 1.70 legs
  failed, and the newest `proc-macro2`, `quote` and `syn 2.x` now declare 1.71.
- Options: (1) keep 1.70 and make it true — needs a lockfile or pinned
  maximums for the MSRV leg, and a check-only or `--no-dev-deps` MSRV job if a
  modern test harness is added; (2) raise the MSRV before 1.0 (to >= 1.71 for
  the current proc-macro stack, >= 1.84 for `resolver = "3"`, >= 1.88 for
  current trybuild in the test leg) — simplest CI, narrows the supported
  audience, and is cheapest to do before 1.0 since an MSRV policy becomes a
  promise afterward; (3) declare a policy (e.g. N-k) instead of a fixed
  number. `cargo msrv verify` and `cargo hack --rust-version` are
  interchangeable for the basic check; cargo-hack adds `--no-dev-deps`.

**Changelog and release automation**

- *release-plz:* one tool for version bump, changelog, semver report, tags,
  publish; `version_group` plus a shared `changelog_path` matches "two crates
  version together". Trade-offs: depends on Conventional Commits for useful
  output (current history is not), needs repo setting changes and a crates.io
  token or trusted publishing, and appears to skip the semver check for the
  proc-macro crate.
- *cargo-release (+ optional git-cliff):* run locally by a maintainer, dry-run
  by default, `shared-version = true` for lockstep versions, works with a
  hand-written Keep a Changelog file. Trade-offs: manual trigger, no built-in
  semver check, changelog discipline is on the author.
- *Hand-written `CHANGELOG.md` and manual `cargo publish`:* nothing to
  configure; relies on the checklist being followed. Publish order matters
  either way: `spraypaint` depends on `spraypaint-macros` at the same version.

**Metadata**

- Adding `repository` to both manifests is uncontroversial and is also an
  input to changelog links. `[package.metadata.docs.rs]` is optional for a
  feature-less crate; the open question is only whether to restrict `targets`.
  `readme = "../README.md"` and the redundant `documentation` key are worth a
  conscious keep/drop.

**Clippy**

- "Clean clippy" currently means library targets only. Adding `--all-targets`
  widens the bar to tests and examples; pinning or not pinning the Clippy
  toolchain decides whether new stable lints can break `main`. The last CI
  run's Clippy job was red (cause unverified).

**Open questions the checklist decision needs answered**

1. Is 1.70 a hard requirement, or can the MSRV move before 1.0?
2. Does "80% coverage" include `spraypaint-macros`, and on which metric?
3. Is the macro template grammar part of the 1.0 stability promise? If yes,
   which test style is the contract for it?
4. Will the project adopt Conventional Commits (prerequisite for getting
   value from release-plz/git-cliff)?
5. Why are Clippy and the 1.70 legs red on `main` today? Any gate added on top
   of a red baseline is not yet a gate.
