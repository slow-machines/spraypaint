# 0004 - Colours downgrade automatically to the terminal's level

**Status:** proposed
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/12
**Deciders:** Reverse-engineered from the 0.1.2 code; awaiting the owner's confirmation

## Context

A caller may ask for a 24-bit colour on a terminal that supports 256 or 16. The crate can emit it regardless, drop it, or substitute the nearest colour the terminal has.

## Decision

At render time each colour is mapped to the nearest colour available at the active colour level: truecolour to the 256-colour palette, and either to the 16 ANSI colours. At level off, no escapes are emitted.

## Consequences

- Callers write one colour and get a sensible result everywhere.
- The mapping is a heuristic; the exact substitute colour is not guaranteed between releases.
- This requires knowing the colour depth, not just on/off, which shapes detection (0007).
- None of the peer crates surveyed does this, so it is a differentiator worth keeping.

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| Emit as asked | Trivial | Wrong or garbled colours on limited terminals | Pushes the problem to every caller |
| Drop unsupported colours | Safe | Styled text silently becomes plain | Worse result than a near match |

## Links

- Supersedes: N/A
- Related: 0007; research in `research/prior-art-detection-and-nesting`
