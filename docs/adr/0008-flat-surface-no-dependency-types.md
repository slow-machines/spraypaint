# 0008 - Flat public surface with no dependency types

**Status:** accepted
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/7
**Deciders:** Repository owner, by delegating the decision to Claude's recommendation

## Context

At 1.0 every public path and type is frozen. In 0.1, six modules were public, `Attrs` exposed `bitflags` in the API, and about 150 methods were written by hand three times.

## Decision

- All modules are private; the API is re-exported from the crate root and `prelude`.
- No dependency's types appear in the public API; `Attrs` becomes private.
- Colour and attribute methods on `Colorize`, `Styled` and `Style` are generated from one table, which also defines the template's style tokens.
- Macro expansions call a hidden `__private` module with no semver promise.
- `Style` builders are `const fn`. `Color` is `#[non_exhaustive]`.

## Consequences

- Module paths and `Attrs` are breaking removals.
- Internals can be reorganised, and dependencies replaced, without a major release.
- Style tokens and methods cannot drift apart.

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| Keep public modules | No break | Freezes internal layout | Costly for no user benefit |
| Keep `bitflags` public | Flag inspection for free | A `bitflags` major bump becomes ours | Query API can be added later |
| Restrict `Colorize` to string types | Less method-name pollution | Loses `42.green()` | Documented behaviour users rely on |

## Links

- Supersedes: N/A
- Related: 0005, 0010
