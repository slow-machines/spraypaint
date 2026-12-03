# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.0] - 2026-12-04

The public API is the same as 0.4.0, so there is nothing to migrate. This
release puts the 1.0 quality bar in place: coverage, compile-fail and semver
gates in CI, release tooling, and the full guide on docs.rs.

### Added

- CI measures line coverage of both crates, the proc-macro code included,
  with `cargo-llvm-cov`, and fails below 80%. Coverage was 97.23% of lines
  when the gate was added, so no tests were needed to reach it (#40).
- A compile-fail suite (`spraypaint/tests/ui/`, run by `trybuild`) guards
  every diagnostic of `paint!` and `styled!`: one case and its expected
  compiler output for each. It is opt-in, because the output depends on the
  compiler version: `cargo test -p spraypaint --test ui -- --ignored` (#41).
- CI runs `cargo-semver-checks` on every pull request. It compares the public
  items of `spraypaint` and `spraypaint-macros` with the last version of each
  on crates.io and fails when a change needs a larger version bump than the
  manifests declare, so an accidental breaking change is caught before it is
  merged ([#42](https://github.com/slow-machines/spraypaint/issues/42),
  ADR 0010).
- Release tooling: `cargo-release` is configured in `release.toml` so that one
  command, run by the owner, bumps both crates to the same version, updates
  the exact `spraypaint-macros` requirement, dates the `[Unreleased]` section
  of this file, publishes `spraypaint-macros` before `spraypaint` and creates
  one `vX.Y.Z` tag. `RELEASING.md` has the steps, including the
  release-candidate flow for 1.0.0
  ([#45](https://github.com/slow-machines/spraypaint/issues/45), ADR 0001,
  ADR 0010).

### Changed

- Clippy and the compile-fail suite run in CI on one pinned stable toolchain
  (1.99.1, set once in `ci.yml`), so a new Rust release cannot turn `main`
  red through a new lint or a reworded message; raising the pin is a
  deliberate commit. Clippy now checks every target of the workspace
  (`--workspace --all-targets`). The test matrix and the MSRV job are
  unchanged and do not run the suite (#41).
- Documentation pass
  ([#43](https://github.com/slow-machines/spraypaint/issues/43)). No public
  item changes.
  - The crate-root documentation is now the full guide: quick start, the
    template grammar reference, the six-step detection precedence table,
    overrides, downgrading, Windows behaviour, the compatibility policy
    (with what `cargo-semver-checks` does and does not cover) and the known
    limitations. It lives in `spraypaint/docs/guide/*.md`, which ship in the
    packaged crate, and every code block in it runs as a doc-test.
  - Every public item has a runnable example: each `Color` constant, every
    style token method on `Colorize`, `Styled`, `Style` and `Gradient`, the
    `rgb`, `hex` and `xterm` builders, the `From` conversions, `ColorLevel`,
    `Stream`, the `prelude`, and `paint!` and `styled!` as re-exported by
    `spraypaint`. The examples that assert escape sequences pin the level
    with `with_color_level`.
  - The README is trimmed to the pitch, the quick start, a one-screen
    grammar summary and links to the guide on docs.rs. It is still compiled
    as a doc-test.
  - `examples/paint_macro.rs` is split into one small function per part of
    the grammar and now covers colour literals, format specs, literal
    braces and combined flags.
  - CI builds everything under `examples/` in the test job.

## [0.4.0] - 2026-12-03

### Migrating from 0.3

| 0.3 | 0.4 |
|---|---|
| `{red}` and `{red.bold}` are empty spans that print nothing | A style spec with no content is an interpolation: `{red}` prints the variable `red`. Delete a group that was meant to print nothing. |
| `{red }` is an empty span that prints nothing | A compile error. Delete the group. |
| `{red{name}}`: a span needs no whitespace before a nested group | `{red {name}}`. Without whitespace after the style spec the group is an interpolation. |
| `{red<TAB>x}` and a line break straight after the spec keep the tab or line break as content; only a space is the separator | Any one whitespace character is the separator. To keep a tab or line break as content, put a space before it. |
| A `}` outside every group prints `}` | `}}` prints `}`. A lone `}` is a compile error. |
| No way to print a literal `{` | `{{` prints `{`. |
| `{{x}}` interpolates the block expression `{x}` | `{{x}}` prints the text `{x}`. Write `{x}`, or `{ {x} }` for the block. |
| A span left open, as in `"{red text"`, is closed by the end of the template | A compile error. Close the span with `}`. |
| `{hex(#ff8800) text}` and `{hex(ff8800) text}` | `{#ff8800 text}`. The `#` is required. The old spelling is a compile error that says so. |
| `{hex(#f80) text}` | `{#f80 text}` |
| `"x".red().xterm(208)` is a `Styled<Styled<&str>>` that renders red | It is a `Styled<&str>` that renders in the xterm colour, as `.rgb(…)` and `.hex(…)` already behave on a styled value. |

### Added

- Destination flags combine in any order: `paint!(stderr, inline, …)` and
  `paint!(inline, stderr, …)` both write to stderr at stderr's colour level,
  end with no newline and flush. `styled!` takes `stderr` as before
  ([#37](https://github.com/slow-machines/spraypaint/issues/37), ADR 0005,
  ADR 0007).
- `{{` and `}}` in a template are literal braces, as in `format!`. Inside a
  span a `}` always closes the span, so nested groups still end in `}}`, as
  in `{green.bold {name}}`; a literal `}` is written outside the span
  ([#33](https://github.com/slow-machines/spraypaint/issues/33), ADR 0005).
- Format specs in interpolations: `{expr:spec}` formats the value with a
  standard format spec, as in `{count:>5}`, `{ratio:.2}` and `{value:?}`,
  inside a span as well as outside one. The spec starts at the first colon
  that is not part of `::` and is not inside parentheses, brackets, braces
  or a string or character literal, so `{u8::MAX:>5}` works as written. An
  expression with a colon of its own goes in parentheses:
  `{(|x: u8| x)(1):>3}`
  ([#34](https://github.com/slow-machines/spraypaint/issues/34), ADR 0005).
- Colour literal style tokens. `#rgb` and `#rrggbb` set the foreground from
  hex digits, `rgb(r,g,b)` from three components and `xterm(n)` from the
  256-colour palette; each after `on_` sets the background, as in
  `{bold.#ff8800.on_xterm(17) text}`. Spaces are allowed inside the
  parentheses: `{rgb(255, 136, 0) text}`. Every literal is checked when the
  template is compiled: a bad hex digit, a component above 255 or the wrong
  number of components is a compile error that names the token
  ([#35](https://github.com/slow-machines/spraypaint/issues/35), ADR 0005).
- `Style::xterm`, `Style::on_xterm` (both `const`), `Styled::xterm`,
  `Styled::on_xterm` and `Colorize::on_xterm`, beside the `rgb` and `hex`
  builders. The `xterm(n)` and `on_xterm(n)` style tokens expand to them.
- Template diagnostics. Every error in a template names the offending token
  and its column in the template, as in ``unknown style token `blod` in
  paint! template at column 2``; a template of several lines gets the line
  as well. An unknown style token comes with the nearest valid one
  (``did you mean `bold`?``) and the families of style token, which are read
  from the style token table and so cannot fall behind it; the old hint
  left out several attributes. The compiler still underlines the whole
  template, because `proc_macro::Literal::subspan` is not stable
  ([#38](https://github.com/slow-machines/spraypaint/issues/38)).
- `{}`, arguments after the template and a group starting with `@` or `$`
  each have an error of their own. `{}` and trailing arguments say to write
  the expression inside the braces; `@` and `$` are reserved for later
  versions ([#38](https://github.com/slow-machines/spraypaint/issues/38)).

### Changed

- Nested spans flatten at compile time. `paint!` and `styled!` turn a
  template into sibling runs, each with the merged style of the spans around
  it: an inner foreground or background overrides the outer one and
  attributes accumulate. Each run is written straight to the destination, so
  no `String` is built per span, and the bytes a nested template renders to
  change: more, shorter runs
  ([#36](https://github.com/slow-machines/spraypaint/issues/36), ADR 0006).
- After an interpolation inside a span the span's style is emitted again, so
  a value that is styled itself, as in `{blue User {name.red()} logged in}`,
  no longer ends the style of the text after it. Nothing is emitted for it
  when the colour level is off or the interpolation is outside every span.
- A flag a macro does not have, or one given twice, is a compile error that
  names the flag, as in ``unknown paint! flag `stdout`; expected `inline` or
  `stderr` `` and ``repeated paint! flag `inline`; a flag is given once``.
  The error for an unknown flag used to say `mode` for `paint!` and `stream`
  for `styled!`; a repeated flag used to be reported as a missing template
  ([#37](https://github.com/slow-machines/spraypaint/issues/37)).
- One rule decides whether a brace group is a span or an interpolation: a
  group is a span only when a style spec is followed by whitespace and
  content. `{red text}` is a span; `{red}` interpolates the variable `red`.
  Parentheses force an interpolation where a variable named like a style
  token is followed by a space: `{(red + 1)}`
  ([#33](https://github.com/slow-machines/spraypaint/issues/33)).
- Exactly one whitespace character after the style spec is the separator,
  and it may be any whitespace character; further whitespace is content.
- An empty span such as `{red }`, a `}` that closes nothing and a group that
  is never closed are compile errors. The errors for braces say how to write
  a literal one.
- The macro crate is split into a template parser and a code generator. The
  parser turns a template into a tree of text, spans and interpolations with
  no macro expansion involved, and unit tests on that tree pin the grammar as
  it stood in 0.3, so each grammar change of 0.4 lands against a tested
  baseline. What `paint!` and `styled!` accept and generate is unchanged
  ([#32](https://github.com/slow-machines/spraypaint/issues/32)).
- `.xterm(n)` on a value that is already styled updates its style in place
  and returns the same `Styled<T>`. It used to wrap the value a second time,
  and the inner colour won
  ([#35](https://github.com/slow-machines/spraypaint/issues/35)).

- Every Rust example in the README is compiled and run as a doc-test, so
  the README cannot drift from the template grammar
  ([#39](https://github.com/slow-machines/spraypaint/issues/39)).

### Removed

- The `hex(…)` style token. Write `#ff8800` in its place; a template that
  still uses `hex(…)` is a compile error that says what to write
  ([#35](https://github.com/slow-machines/spraypaint/issues/35)).

### Fixed

- A `}` inside a string or character literal of an interpolated expression
  no longer closes the group: `{"}".len()}` is one interpolation
  ([#34](https://github.com/slow-machines/spraypaint/issues/34)).
- Text after a nested span keeps the outer style. In
  `{blue Welcome to {bold.underline spraypaint}!}` the trailing `!` was
  unstyled, because the inner span's reset ended the outer style too
  ([#36](https://github.com/slow-machines/spraypaint/issues/36)).
- A group written as a span with a mistyped style token, such as
  `{blod text}` or `{red.itallic text}`, is reported as an unknown style
  token. It used to be taken for an interpolation and fail with a Rust parse
  error about code the macro had generated
  ([#38](https://github.com/slow-machines/spraypaint/issues/38)).
- A malformed `rgb(...)` style token, such as `{rgb(1,2) text}` or a channel
  above 255, is reported as `invalid rgb colour` on the template. The macro
  used to panic instead, with a message about an invalid identifier.

## [0.3.0] - 2026-11-29

### Migrating from 0.2

| 0.2 | 0.3 |
|---|---|
| `ColorLevel::None` | `ColorLevel::Off` |
| `ColorLevel::Basic16` | `ColorLevel::Ansi16` |
| `ColorLevel::Xterm256` | `ColorLevel::Ansi256` |
| `color_level()` | `color_level(Stream::Stdout)`, or `color_level(Stream::Stderr)` for stderr's level. |
| `set_color_level(level)` | `set_color_level(Some(level))`. `set_color_level(None)` returns to detection. |
| A test that calls `set_color_level` and guards it with a mutex | `with_color_level(level, \|\| …)`: scoped to the test's thread, so no lock is needed. |
| `paint!(stderr, …)` and `.paint_err()` render at stdout's colour level | They render at stderr's. Code that relied on stdout's level for stderr text formats it with `styled!` and writes it with `eprintln!`. |
| `CI` set gives 16 colours, even when the output is piped | `CI` is not a signal. A CI job that wants colour sets `FORCE_COLOR=1` (or `2`, `3`) or `CLICOLOR_FORCE=1`. |
| Piped or redirected output gets escapes whenever `TERM` or `COLORTERM` is recognised | Output that is not a terminal is `Off`. Set `FORCE_COLOR` or `CLICOLOR_FORCE` to colour it. |
| `FORCE_COLOR=0` and `FORCE_COLOR=false` give 16 colours | Both give `Off`. |
| `NO_COLOR=""` (set but empty) turns colour off | An empty variable counts as unset, for every variable detection reads. |
| A `TERM` of `xterm…`, `screen…`, `tmux…`, `vte…`, `linux` or `rxvt` gives 16 colours without a terminal check | Any terminal gives at least 16 colours unless `TERM=dumb` or `CLICOLOR=0`; `TERM` only raises the depth, when it contains `256color`. |
| `COLORTERM` and `TERM` are matched ignoring ASCII case; `FORCE_COLOR` is trimmed | Values are matched exactly as written: `truecolor`, `24bit`, `256color`, `dumb`. |

### Added

- Detection reads `CLICOLOR_FORCE` and `CLICOLOR`. `CLICOLOR_FORCE` set to
  anything but `0` turns colour on even when the output is piped, at the
  depth `COLORTERM` and `TERM` report; `CLICOLOR=0` turns colour off on a
  terminal ([#27](https://github.com/slow-machines/spraypaint/issues/27)).
- `FORCE_COLOR` accepts `true` (16 colours) and `false` (off).
- `Stream`, an enum of `Stdout` and `Stderr`, at the crate root. stdout and
  stderr each have their own colour level, detected once on first use and
  cached, so a program whose stdout is piped still gets colour on a terminal
  stderr, and the reverse
  ([#28](https://github.com/slow-machines/spraypaint/issues/28), ADR 0007).
- `with_color_level(level, || …)` overrides the colour level of both streams
  on the current thread for the duration of the closure and returns the
  closure's value. The previous state is restored afterwards, including when
  the closure panics; nested calls restore the outer level
  ([#29](https://github.com/slow-machines/spraypaint/issues/29)).
- `set_color_level(None)` removes the process-wide override and returns to
  the detected levels.
- `styled!(stderr, …)` returns a `String` rendered at stderr's colour level,
  for text that will be written to stderr by other means.

- On Windows, escape processing is switched on the first time a stream that
  is a terminal is detected, so styled output renders in the classic console
  without setup. A console that refuses gets plain text, never raw escape
  codes, unless a variable forces colour
  ([#30](https://github.com/slow-machines/spraypaint/issues/30), ADR 0009).
- Windows builds depend on `enable-ansi-support`. ADR 0009 named
  `anstyle-query`, but its call gives up when stdout is redirected, which
  would take colour away from a console stderr; `enable-ansi-support`
  switches the mode on the console itself. Other targets still have no
  dependencies.

### Changed

- **Breaking:** the `ColorLevel` variants are `Off`, `Ansi16`, `Ansi256` and
  `TrueColor` (were `None`, `Basic16`, `Xterm256`, `TrueColor`), as decided in
  [issue #9](https://github.com/slow-machines/spraypaint/issues/9).
- **Breaking:** the colour level is detected by a fixed six-step precedence
  (ADR 0007): `NO_COLOR`; `FORCE_COLOR`; `CLICOLOR_FORCE`; not a terminal;
  `TERM=dumb` or `CLICOLOR=0`; then depth from `COLORTERM` and `TERM`. Empty
  variables count as unset. The README's detection table lists every row, and
  the table is part of the semver contract from here on.
- **Breaking:** `color_level` takes the `Stream` to answer for:
  `color_level(Stream::Stdout)`.
- **Breaking:** `set_color_level` takes `Option<ColorLevel>`. `Some(level)`
  overrides both streams for the whole process; `None` returns to detection.
- The colour level is looked up in a fixed order: the scoped override of
  `with_color_level`, then the process-wide override of `set_color_level`,
  then detection.
- The crate's own tests pin the level with `with_color_level`. The mutex each
  test file used to serialise `set_color_level` calls is gone, and the suite
  runs fully in parallel.
- Bare `Display` (`println!`, `format!`, `.to_string()`) renders at stdout's
  colour level. `eprintln!("{}", x.red())` therefore uses stdout's level, not
  stderr's; this limitation is documented in the README and the crate docs.
- Detection is a pure function of an environment lookup and a terminal flag,
  with one unit test per precedence row and edge case.

### Removed

- **Breaking:** `CI` is no longer a detection signal. It used to force 16
  colours even into a pipe.

### Fixed

- Piped or redirected output no longer receives escape sequences just because
  `TERM` or `COLORTERM` is recognised: the terminal check now comes before
  the depth signals
  ([#27](https://github.com/slow-machines/spraypaint/issues/27)).
- `paint!(stderr, …)` and `.paint_err()` (on `Styled` and `Gradient`) render
  at stderr's colour level. They used stdout's, so they sent escapes into a
  redirected stderr, or plain text to a terminal stderr when stdout was piped
  ([#28](https://github.com/slow-machines/spraypaint/issues/28)).
- `FORCE_COLOR=0` turns colour off instead of on.
- `NO_COLOR=""` no longer counts as set.

## [0.2.0] - 2026-11-28

### Migrating from 0.1

| 0.1 | 0.2 |
|---|---|
| `strip_ansi(s)` returns `String` | Returns `Cow<'_, str>`. Call `.into_owned()` where a `String` is needed. |
| `spraypaint::color::Color` | `spraypaint::Color` |
| `spraypaint::color::AnsiColor` | `spraypaint::AnsiColor` |
| `spraypaint::detect::ColorLevel` | `spraypaint::ColorLevel` |
| `spraypaint::detect::color_level` | `spraypaint::color_level` |
| `spraypaint::detect::set_color_level` | `spraypaint::set_color_level` |
| `spraypaint::ext::Colorize` | `spraypaint::Colorize` |
| `spraypaint::gradient::Gradient` | `spraypaint::Gradient` |
| `spraypaint::style::Style` | `spraypaint::Style` |
| `spraypaint::utils::strip_ansi` | `spraypaint::strip_ansi` |
| `"text".gradient(a, b)` | `"text".gradient([a, b])` |
| `"text".gradient_multi(vec![a, b, c])`, `gradient_multi(stops.to_vec())` | `"text".gradient([a, b, c])`, `"text".gradient(stops)`. Any `IntoIterator<Item = Color>` works, and fewer than two stops no longer panics. |
| `Gradient::new(text, a, b)` | `Gradient::new(text, [a, b])` |
| `Gradient::multi_stop(text, stops)` | `Gradient::new(text, stops)` |
| `gradient.with_style(style)` | `gradient.style(style)` |
| `Color::from_hex("#6c5ce7")` returns `Option<Color>` | `"#6c5ce7".parse::<Color>()` for text, which returns `Result<Color, ParseColorError>`, or `Color::hex(0x6c5ce7)` for a literal, which cannot fail. |
| `.hex("#6c5ce7")`, `.on_hex("#6c5ce7")` on `Colorize`, `Styled` and `Style` | `.hex(0x6c5ce7)`, `.on_hex(0x6c5ce7)`. For a colour held as text, parse it first: `.style(Style::new().fg(text.parse()?))`. |
| `Attrs` (`spraypaint::Attrs`, `spraypaint::style::Attrs`) | Removed with no replacement type. Set attributes with the `Style` builders (`Style::new().bold().underline()`), combine styles with `Style::merge`, and compare whole styles with `==`. |
| `styled.and(style)` | `styled.style(style)` |
| Exhaustive `match` on `Color` (`Ansi`, `Xterm`, `Rgb` and no other arm) | Add a wildcard arm (`_ => …`). `Color` is `#[non_exhaustive]`. |

### Added

- A `macros` Cargo feature, on by default, that gates the `paint!` and
  `styled!` re-exports and makes the `spraypaint-macros` dependency optional.
  A caller who only wants the method API can set `default-features = false`
  and skip compiling `syn`, `quote` and `proc-macro2`. CI tests and lints that
  configuration. Nothing changes for callers on default features.
- `GLOSSARY.md` defining the project's vocabulary (template, span, interpolation,
  run, stream, style token, colour level, downgrade), so the 1.0 work uses one
  set of terms.
- `docs/adr/` with ten architecture decision records: four describing the 0.1
  design and six recording the decisions of the
  [1.0 roadmap](https://github.com/slow-machines/spraypaint/issues/1).
- This changelog.
- `repository` field in both crate manifests, so crates.io and docs.rs link back
  to the source.
- `Style` values can be constants: `const ERROR: Style = Style::new().red().bold();`.
  `Style::fg`, `bg`, `rgb`, `on_rgb`, `hex`, `on_hex`, `merge`, `apply` and
  all 41 named colour, background and attribute builders are now `const fn`
  (ADR 0008).
- `impl FromStr for Color`: `"#6c5ce7".parse::<Color>()` reads a hex colour
  from text. It accepts `#rgb` and `#rrggbb`, with or without the `#`, and
  never panics. 0.1's `Color::from_hex` sliced by byte index and panicked on
  some non-ASCII input
  ([#22](https://github.com/slow-machines/spraypaint/issues/22)).
- `ParseColorError`, the error that parse returns: an opaque type implementing
  `Display` and `std::error::Error`. It is the crate's only error type.
- `Color::hex(u32)`, a `const fn` that builds a colour from a `0xRRGGBB`
  value. Only the low 24 bits are used.
- Standard traits on the public types, as decided in
  [issue #7](https://github.com/slow-machines/spraypaint/issues/7): `Style`
  derives `Hash` (joining `Debug, Clone, Copy, PartialEq, Eq, Default`), so a
  style can be a map key; `Styled<T>` implements `PartialEq` and `Eq` where
  `T` does; `Color` and `AnsiColor` implement `Hash`.
- `Color` converts from `AnsiColor` and from an `(r, g, b)` tuple:
  `Color::from(AnsiColor::Red)`, `Color::from((255, 87, 51))`.

### Changed

- The crates are licensed `MIT OR Apache-2.0` (was MIT only), the convention in
  the Rust ecosystem; the Apache licence adds an explicit patent grant. `LICENSE`
  is renamed `LICENSE-MIT` and `LICENSE-APACHE` is added. Existing users lose
  nothing: MIT remains an option.

- **Breaking:** `Styled::and(Style)` is renamed `Styled::style(Style)`,
  matching `Colorize::style` and `Gradient::style`. Calling `.style(..)` on a
  `Styled` now layers the style onto the same value; in 0.1 that call resolved
  to `Colorize::style` and wrapped it in a second `Styled`. See the migration
  table.
- **Breaking:** `Color` is `#[non_exhaustive]`, so a colour kind can be added
  after 1.0 without a major release (ADR 0008). A `match` on `Color` outside
  this crate needs a wildcard arm. `AnsiColor` is not: the sixteen are fixed.
- `Styled` and `Gradient` are `#[must_use]`, as `Style` already was, so a
  styled value that is built and then dropped without being displayed or
  painted is a compiler warning. The type-level attribute covers every method
  that returns one of them, including all of `Colorize`.
- **Breaking:** `.hex()` and `.on_hex()` on `Colorize`, `Styled` and `Style`
  take a `u32` (`.hex(0x6c5ce7)`) instead of a string, so they cannot fail. A
  string that was not a hex colour used to be ignored in release builds and
  to panic in debug builds. See the migration table.
- `hex(...)` tokens in `paint!` and `styled!` templates are checked at compile
  time: `{hex(#zzz) text}` is now a compile error instead of unstyled text.
  Valid templates render as before.
- **Breaking:** `Attrs` is no longer public. It was a `bitflags` type, so a
  major release of `bitflags` would have been a breaking change here; no
  dependency's types appear in the public API now (ADR 0008). No public
  function took or returned it. See the migration table.
- `#![deny(unsafe_code)]` is now `#![forbid(unsafe_code)]`, so no module can
  opt back in to `unsafe` (ADR 0010).
- The `Debug` output of `Style` shows its attributes as a number instead of
  flag names, a consequence of dropping `bitflags`.
- The escape-sequence writer is split into a writer and a `downgrade` module
  to keep source files within 200 lines. Rendered output is byte-for-byte
  unchanged; new tests pin the bytes at every colour level.
- `spraypaint` depends on `spraypaint-macros` with an exact version requirement
  (`=0.2.0` in this release), so the two crates can never be mixed at different versions.
  `spraypaint-macros` is now documented as an implementation detail with no
  semver promise for direct use, along with the known limitation that the
  macros expand to `::spraypaint::…` paths and break if the dependency is
  renamed (ADR 0010).
- The named colour, `bright_` colour, `on_` background and attribute methods on
  `Colorize`, `Styled` and `Style` are generated from one internal table of
  style tokens instead of being written by hand three times, so the three types
  cannot drift apart (ADR 0008). No public API change. A new test fails when the
  style tokens a template accepts and the table disagree; the macro crate keeps
  its tokens in one list and exposes it to that test through a hidden macro.
- `spraypaint-macros` is split into `template`, `tokens` and `codegen` modules,
  and the `Styled` chaining methods move to their own module, to keep source
  files within 200 lines. Code moved unchanged; no behaviour change.
- **Breaking:** the minimum supported Rust version is now 1.85 (was 1.70). The
  declared 1.70 no longer built: `proc-macro2`, `quote` and `syn` require 1.71.
  1.85 is the version chosen in ADR 0010.
- **Breaking:** `strip_ansi` returns `Cow<'_, str>` instead of `String`, so text
  without escape sequences is borrowed rather than copied. It now also strips
  OSC sequences (`ESC ]` terminated by BEL or by `ESC \`) as well as CSI, so a
  later hyperlink feature does not change its contract. An unterminated CSI or
  OSC sequence is stripped to the end of the input.
- **Breaking:** the modules `color`, `detect`, `ext`, `gradient`, `style` and
  `utils` are private. Every public item is imported from the crate root (or
  `prelude`), so the crate's internal layout can change after 1.0 without
  breaking callers (ADR 0008). `AnsiColor`, which was only reachable as
  `spraypaint::color::AnsiColor`, is now re-exported from the root. The
  migration table lists every path that stops working.
- `paint!` and `styled!` expand only to paths under the hidden
  `spraypaint::__private` module, which carries no semver promise, instead of
  to `spraypaint::Colorize`. A unit test in `spraypaint-macros` fails if an
  expansion names any other `spraypaint` path. To make expansions testable the
  macro crate gains `expand` and `input` modules; no behaviour change.
- **Breaking:** a gradient is created one way. `Colorize::gradient` and
  `Gradient::new` take the stops as any `IntoIterator<Item = Color>`, so
  `"text".gradient([Color::RED, Color::CYAN])` replaces `gradient(from, to)`.
  `Colorize::gradient_multi` and `Gradient::multi_stop` are removed, and
  `Gradient::style` replaces `Gradient::with_style`, matching `Styled` and
  `Colorize`. A gradient no longer panics: no stops render plain text and one
  stop renders a solid colour. Output for two or more stops is unchanged.
- `Gradient` takes its attribute and background methods from the shared table
  of style tokens, which adds `hidden` and the `on_` backgrounds (`on_blue`,
  `on_bright_red`, …). It has no foreground methods, since the gradient is the
  foreground. `Gradient` now derives `Debug`, `Clone` and `PartialEq`, and
  `Gradient::paint_inline` flushes stdout, as `Styled::paint_inline` does.
- Both crates use edition 2024 and the workspace uses `resolver = "3"`, so
  dependency resolution respects the declared MSRV. No public API change.
- CI: a dedicated job checks the library targets on Rust 1.85 on every push,
  replacing the 1.85 entries in the test matrix. A dependency release or a new
  language feature can no longer break the MSRV unnoticed.
- CI: nightly test jobs no longer fail the workflow, so a nightly compiler
  regression cannot block `main`.

### Removed

- **Breaking:** `Color::from_hex`. Parse text with `"#6c5ce7".parse::<Color>()`
  or write a literal with `Color::hex(0x6c5ce7)`. See the migration table.
- The `bitflags` and `arrayvec` dependencies. `spraypaint` now depends only on
  `spraypaint-macros` (ADR 0010); each had backed a few lines.

### Fixed

- Removed an empty `if` in the `paint!` argument parser that failed Clippy under
  `-D warnings`. No behaviour change.
- Tests that set the process-wide colour level now take a lock first. They ran
  in parallel and overwrote each other's level, so the integration suite failed
  intermittently (24 of 30 local runs).
