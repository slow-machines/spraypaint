# 0001 - Two-crate split for the template macros

**Status:** proposed
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/12
**Deciders:** Reverse-engineered from the 0.1.2 code; awaiting the owner's confirmation

## Context

`paint!` and `styled!` parse a template at compile time, which needs a procedural macro. Rust requires procedural macros to live in a crate of their own.

## Decision

The workspace has two crates: `spraypaint` (the library users depend on) and `spraypaint-macros` (the proc macros). `spraypaint` re-exports the macros; users never name the macro crate.

## Consequences

- Two crates to version and publish, in order.
- The macros expand to `::spraypaint::…` paths, so renaming the dependency breaks them.
- Users who only want the method API still compile `syn` unless the macro crate is made optional (see 0010).

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| `macro_rules!` in the main crate | One crate, no `syn` | Cannot parse inside a string literal | The template is a string |
| No macro, methods only | Simplest | Loses the crate's distinguishing feature | The template is the headline |

## Links

- Supersedes: N/A
- Related: 0005, 0010
