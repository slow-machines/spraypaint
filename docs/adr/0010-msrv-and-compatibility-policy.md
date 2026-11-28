# 0010 - MSRV 1.85 and the compatibility policy

**Status:** accepted
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/11
**Deciders:** Repository owner, by delegating the decision to Claude's recommendation

## Context

The declared MSRV of 1.70 was not true: CI's 1.70 jobs were failing and the proc-macro dependencies had moved past it. After 1.0 the MSRV, features and dependency rules are promises.

## Decision

- MSRV 1.85, edition 2024, `resolver = "3"`.
- The MSRV may rise in a minor release, never a patch, and only to a Rust version at least twelve months old.
- One feature, `macros`, on by default, makes the macro crate optional.
- No dependencies on non-Windows targets beyond the optional macro crate; `#![forbid(unsafe_code)]`.
- The two crates share a version; `spraypaint` pins `spraypaint-macros` exactly.
- Semver covers root items, the template grammar and the detection precedence. It does not cover `__private`, compile-error wording, exact escape bytes, or which level a given terminal is detected at.

## Consequences

- Users on Rust older than 1.85 stay on 0.1.
- The MSRV-aware resolver stops dependency releases breaking the MSRV silently.
- `bitflags` and `arrayvec` are removed.

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| Keep 1.70 | Widest audience | Needs pinned maximums on `syn` and friends, forever | Fragile; already broken |
| 1.71, the minimum that builds | Smallest rise | No edition 2024, no MSRV-aware resolver | Would be raised again soon |
| Rolling "latest stable minus N" only | No fixed number | Harder for users to reason about | A number plus a rule is clearer |

## Links

- Supersedes: N/A
- Related: 0001, 0008, 0009; research in `research/release-tooling`
