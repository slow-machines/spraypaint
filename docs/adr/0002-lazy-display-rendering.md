# 0002 - Styled values render lazily through Display

**Status:** proposed
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/12
**Deciders:** Reverse-engineered from the 0.1.2 code; awaiting the owner's confirmation

## Context

A styled value has to become escape sequences at some point. Doing it eagerly means allocating a `String` per call; doing it in `Display` means nothing is allocated until the value is formatted.

## Decision

`Styled<T>` holds the value and a `Style` and emits escapes only inside its `fmt::Display` impl. Chained calls such as `.red().bold()` mutate the one `Style` and never nest wrappers.

## Consequences

- No allocation for `println!("{}", x.red())`.
- The colour level is consulted at format time, so the same value can render differently on different calls.
- A `Display` impl cannot know which stream it is being written to (see 0007).
- Content is not scanned, so a styled value nested inside another loses the outer style after the inner reset (see 0006).

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| Eager `String` (as `colored` does) | Can rewrite inner resets | Allocates on every call | Cost paid by every user for a case the template handles |
| Type-level styles (as `owo-colors` does) | Zero-size wrappers | One wrapper type per chained call; long types | Flat chaining was preferred |

## Links

- Supersedes: N/A
- Related: 0006, 0007
