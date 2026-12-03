//! Compile-fail suite: one case in `tests/ui/` for each diagnostic of
//! `paint!` and `styled!`, with the compiler's output beside it in a
//! `.stderr` file.
//!
//! The expected output includes rustc's own rendering, which changes between
//! compiler versions, so the suite is opt-in: the test is `#[ignore]`d, and
//! only CI's pinned-toolchain job runs it, with
//!
//! ```text
//! cargo test -p spraypaint --test ui -- --ignored
//! ```
//!
//! Run that on the toolchain pinned in `.github/workflows/ci.yml`, with
//! `TRYBUILD=overwrite` to regenerate the `.stderr` files after changing a
//! message or raising the pin. A plain `cargo test` on any toolchain skips
//! the suite.

#[test]
#[ignore = "compiler-version dependent; run with `-- --ignored` on the pinned toolchain"]
fn diagnostics() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
