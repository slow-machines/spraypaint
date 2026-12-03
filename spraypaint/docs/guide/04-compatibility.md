## Compatibility policy

- **Rust version.** The minimum supported Rust version is 1.85 (edition
  2024). It may rise in a minor release, never in a patch release, and only
  to a Rust version that is at least twelve months old.
- **Features.** There is one, `macros`, on by default.
- **Dependencies.** None on targets other than Windows, beyond the optional
  macro crate; one on Windows. The crate is `#![forbid(unsafe_code)]`.
- **Two crates, one version.** `spraypaint` and `spraypaint-macros` are
  released together, and `spraypaint` requires its macro crate at exactly
  its own version. Depend on `spraypaint` only: `spraypaint-macros` makes no
  semver promise to anything else.
- **Before 1.0** a 0.x release may break; each one that does has a migration
  table in the changelog.

Semantic versioning covers:

- every item reachable from the crate root, including [`prelude`];
- the template grammar: what a template means, and which templates compile;
- the detection precedence: the table of six steps above.

It does not cover:

- the `__private` module, which exists for the macros' expansions;
- the wording of compile errors;
- the exact escape bytes a style renders as;
- which substitute a downgraded colour gets, and the colours a gradient
  shows between its stops;
- which level a given terminal is detected at, which may improve.

CI runs `cargo-semver-checks` on pull requests against the last published
version, which covers public items but not the template grammar or the
detection precedence: those are guarded by tests.

## Known limitations

**`eprintln!` renders at stdout's level.** A `Display` impl cannot see where
its output is going, so `eprintln!("{}", x.red())` uses stdout's level, not
stderr's. With stdout piped and stderr on a terminal it prints plain text.
Write `x.red().paint_err()` or `paint!(stderr, "{red {x}}")` instead.

**A styled value does not nest outside a template.** It ends with a full
reset and does not scan what it wraps, so the outer style stops after an
inner styled value. Inside a template, nested spans are merged at compile
time.

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel, Colorize};

with_color_level(ColorLevel::Ansi16, || {
    // "b" has lost the blue: the reset after "i" ended it.
    let lost = format!("a{}b", "i".red()).blue().to_string();
    assert_eq!(lost, "\x1b[34ma\x1b[31mi\x1b[0mb\x1b[0m");

    let kept = styled!("{blue a{red i}b}");
    assert_eq!(kept, "\x1b[34ma\x1b[0m\x1b[31mi\x1b[0m\x1b[34mb\x1b[0m");
});
# }
```

**Inside a span, `}}` is not a literal brace.** The first `}` closes the
span. Put a literal `}` after the span, or interpolate it:

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel};

with_color_level(ColorLevel::Ansi16, || {
    assert_eq!(styled!("{red a}}}"), "\x1b[31ma\x1b[0m}");
    assert_eq!(styled!("{red a{'}'}}"), "\x1b[31ma}\x1b[31m\x1b[0m");
});
# }
```

**A format spec cannot use `:` as its fill character.** In `{x::>5}` the
`::` reads as a path separator, so the group is the expression `x::>5`, and
parentheses do not help. Use another fill character, or format the value in
the expression:

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel};

with_color_level(ColorLevel::Off, || {
    let x = 7;
    assert_eq!(styled!("{x:*>5}"), "****7");
    assert_eq!(styled!(r#"{format!("{x::>5}")}"#), "::::7");
});
# }
```

```rust,compile_fail
let x = 7;
let padded = spraypaint::styled!("{x::>5}");
```

**Nothing may follow the template, not even a comma.** `format!("x",)`
compiles; `paint!("x",)` does not.

```rust,compile_fail
spraypaint::paint!("x",);
```

**The template is a string literal.** A `const`, `concat!(…)` or any other
expression in its place is a compile error, because the macro reads the
template when it expands.

```rust,compile_fail
const TEMPLATE: &str = "{red text}";
spraypaint::paint!(TEMPLATE);
```

**Errors underline the whole template.** A macro on stable Rust cannot point
inside a string literal, so the message gives the column instead.

**Every interpolation allocates.** Each `{expr}` is formatted into a
temporary `String` before it is written, on every call. Text and spans are
written straight to the destination.

**The macros need the crate under its own name.** They expand to
`::spraypaint::…` paths, so they stop working if the dependency is renamed
in `Cargo.toml` (`paint = { package = "spraypaint", … }`).

**Detection happens once.** A stream's level is cached the first time it is
needed. Changing `NO_COLOR` or redirecting a stream afterwards does not
change it; use [`set_color_level`].

**A scoped override stays on its thread.** A thread spawned inside a
[`with_color_level`] closure renders at the process-wide or detected level.

**A gradient advances per `char`.** A character made of several code
points, such as a letter with a combining accent, is coloured in parts.

**[`strip_ansi`] removes CSI and OSC sequences only.** Of any other escape
sequence it removes the `ESC` byte alone.

**On Windows the console mode is not restored** when the program exits; see
[Windows](#windows).
