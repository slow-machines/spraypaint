# 0009 - Enable Windows escape processing through a dependency

**Status:** accepted
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/10
**Deciders:** Repository owner, by delegating the decision to Claude's recommendation

## Context

The classic Windows console shows raw escape text unless virtual-terminal processing is switched on. Doing that needs system calls, hence `unsafe` or a dependency. In 0.1 the crate reported 16 colours on any Windows terminal without checking.

## Decision

On first detection for a stream on Windows, spraypaint enables virtual-terminal processing through `enable-ansi-support`, a Windows-only target dependency. If enabling fails and nothing forces colour, that stream's level is off. A bare classic console is detected as 16 colours unless another signal says more.

### Amendment, 2026-11-29: `enable-ansi-support` instead of `anstyle-query`

The decision first named `anstyle-query`, subject to confirming its API. The check found that its call enables the mode on the stdout handle first and stops if that fails, so with stdout redirected a console stderr is never enabled and would be detected as off. That contradicts per-stream detection (0007). `enable-ansi-support` (MSRV 1.71) opens the console itself (`CONOUT$`), which works whatever is redirected, and is equally small. This is the fallback the decision allowed: another small crate, no in-crate `unsafe`.

A terminal that sets `TERM` (mintty, Git Bash) has no console to switch on and interprets escapes itself, so it is not asked.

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
