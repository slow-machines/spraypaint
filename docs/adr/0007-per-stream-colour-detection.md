# 0007 - Per-stream colour detection with a fixed precedence

**Status:** accepted
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/9
**Deciders:** Repository owner, by delegating the decision to Claude's recommendation

## Context

One process-wide level derived from stdout (0003) gave stderr the wrong answer, sent escapes into pipes whenever `TERM` was recognised, and mishandled `FORCE_COLOR=0` and an empty `NO_COLOR`. Peer crates disagree on precedence, so there is no convention to inherit.

## Decision

- stdout and stderr each have a cached colour level.
- Bare `Display` uses stdout's level; `paint!(stderr, …)`, `styled!(stderr, …)` and `.paint_err()` use stderr's.
- Overrides: a thread-scoped `with_color_level`, then a process-wide `set_color_level`, then detection.
- Precedence: `NO_COLOR`, `FORCE_COLOR`, `CLICOLOR_FORCE`, not-a-terminal, `TERM=dumb` / `CLICOLOR=0`, then depth from `COLORTERM` and `TERM`. Empty variables are unset. `CI` is not a signal.

## Consequences

- `eprintln!("{}", x.red())` uses stdout's level; documented.
- Some CI logs lose colour until the job sets a force variable.
- The precedence table is part of the semver contract; the level detected for a given terminal may improve.

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| Keep one global | Simplest | The most repeated complaint against peers | Wrong for stderr |
| Always emit, adapt at the sink | Clean separation | Moves downgrading (0004) into a stream wrapper | Changes what the crate is |
| No detection by default | Full control | Every user re-derives the conventions | Headline API must work unconfigured |
| Force variables beat `NO_COLOR` | Matches `supports-color` | Contradicts force-color.org and `anstream` | `NO_COLOR` is the user's stronger statement |

## Links

- Supersedes: 0003
- Related: 0002, 0004, 0009
