# 0006 - Nested spans flatten at compile time

**Status:** accepted
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/6
**Deciders:** Repository owner, by delegating the decision to Claude's recommendation

## Context

Each span closed with a full reset, so text after an inner span lost the outer style; the README's own nested example rendered wrongly. Peer crates either leave this alone or rewrite escape sequences at runtime.

## Decision

The macro flattens the span tree into sibling runs, each carrying the merged style of its ancestors, and writes each run straight to the destination. After every interpolated value inside a styled run it re-emits the enclosing style. `Styled`'s `Display` impl is unchanged and does not scan its content.

## Consequences

- Nesting inside a template is correct with no runtime parsing and no per-span allocation.
- A few redundant bytes after interpolations.
- Nesting styled values outside a template remains a documented limitation.
- Exact output bytes change and are not part of the semver contract.

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| Runtime rewrite of inner resets | Works outside templates too | Allocates and scans on every render | Breaks 0002 for every user |
| Targeted close codes (`39`, `22`, …) | No allocation | Does not fix same-property nesting | Partial fix, more complexity |
| Leave it | No work | The headline feature renders wrongly | Not acceptable at 1.0 |

## Links

- Supersedes: N/A
- Related: 0002, 0005; research in `research/prior-art-detection-and-nesting`
