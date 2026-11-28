# 0009 - Enable Windows escape processing through a dependency

**Status:** accepted
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/10
**Deciders:** Repository owner, by delegating the decision to Claude's recommendation

## Context

The classic Windows console shows raw escape text unless virtual-terminal processing is switched on. Doing that needs system calls, hence `unsafe` or a dependency. In 0.1 the crate reported 16 colours on any Windows terminal without checking.

## Decision

On first detection for a stream on Windows, spraypaint enables virtual-terminal processing through `anstyle-query`, a Windows-only target dependency. If enabling fails and nothing forces colour, that stream's level is off. A bare classic console is detected as 16 colours unless another signal says more.

## Consequences

- `paint!` works in a classic console without setup.
- The console mode is shared with the parent shell and is not restored at exit.
- Windows builds gain one dependency and `windows-sys`; other targets gain none.
- The crate's own code stays free of `unsafe`.
- Several Windows behaviours were unverifiable from documentation and must be tested by hand before 1.0.

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| In-crate FFI | No dependency | Needs `unsafe`; signatures become ours | Conflicts with 0010 |
| Caller's job | Nothing to build | Raw escapes in classic consoles | Headline API must work unconfigured |
| Depend on `anstream` | Full legacy fallback | It is a stream wrapper | Changes the crate's shape |

## Links

- Supersedes: N/A
- Related: 0007, 0010; research in `research/windows-console-escape-handling`
