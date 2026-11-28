# 0003 - One process-wide colour level

**Status:** superseded by 0007
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/12
**Deciders:** Reverse-engineered from the 0.1.2 code; awaiting the owner's confirmation

## Context

Rendering needs to know the terminal's colour level. The 0.1 code needed the cheapest thing that worked with a `Display` impl.

## Decision

A single `AtomicU8` holds the colour level for the whole process. It is detected on first use from environment variables and whether stdout is a terminal, and can be overwritten with `set_color_level`.

## Consequences

- One atomic load per format call.
- stderr uses stdout's answer.
- Tests that set the level interfere with each other when run in parallel.

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| Per-stream levels | Correct for stderr | More API | Adopted later in 0007 |

## Links

- Supersedes: N/A
- Related: superseded by 0007
