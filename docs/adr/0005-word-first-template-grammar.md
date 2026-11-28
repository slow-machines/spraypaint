# 0005 - Word-first template grammar

**Status:** accepted
**Date:** 2026-11-28
**Spec:** https://github.com/slow-machines/spraypaint/issues/5
**Deciders:** Repository owner, by delegating the decision to Claude's recommendation

## Context

The 0.1 template grammar had no way to write a literal brace, treated `{red}` ambiguously, had no format specs, and did not validate colour literals. The grammar is frozen at 1.0, and `cargo-semver-checks` cannot see it.

## Decision

Keep the `{style.style text}` shape and tighten it:

- `{{` and `}}` are literal braces.
- A brace group is a span only when a style spec is followed by whitespace and content; otherwise it is an interpolation. `{red}` is the variable `red`.
- `{expr:spec}` passes a standard format spec through. Parentheses force interpolation.
- Hex colours are `#rrggbb` tokens; all colour literals are checked at compile time.
- No trailing arguments. Groups starting with `@` or `$` are reserved.
- Destination flags (`stderr`, `inline`) precede the template and combine.

The full rules are in the ticket.

## Consequences

- `{red}` changes meaning and `hex(...)` tokens go; both are breaking.
- A variable named like a style token needs parentheses when followed by a space.
- The grammar is part of the semver contract and is guarded by parser tests.

## Alternatives Considered

| Option | Pros | Cons | Why Not |
|--------|------|------|---------|
| Sigil on spans, `{.red text}` | No ambiguity | Noise on every span | Protects a rare case at constant cost |
| Tags, `<red>text</>` | Familiar | `<` needs escaping in CLI text; abandons the current look | The look is the headline |
| Identifiers only, as `format!` | Simple spec splitting | Removes inline expressions | Existing, useful behaviour |

## Links

- Supersedes: N/A
- Related: 0001, 0006
