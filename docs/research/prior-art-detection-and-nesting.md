# Prior art: colour detection and nested styles in peer crates

Research for [issue #2](https://github.com/slow-machines/spraypaint/issues/2). Feeds the
"Colour detection model" and "Nested span rendering" decisions; it does not make them.

- Date of research: 2026-11-28.
- Method: read each crate's source at the default-branch commit listed below, plus its README,
  changelog and issue tracker. Every claim links to the file or issue it came from. Claims
  about runtime behaviour are derived from reading source unless marked **(observed)**;
  anything not checked is marked **unverified**.
- Not covered: Windows console handling (issue #3), `termcolor`, `nu-ansi-term`, `crossterm`.

| Crate | Version read | Commit |
|---|---|---|
| owo-colors | 4.4.1 | [`2deaa27`](https://github.com/owo-colors/owo-colors/tree/2deaa27c091c2bcbd9aedaf41e71a7e95fb57fe2) |
| supports-color | 3.0.2 | [`26ad8d2`](https://github.com/zkat/supports-color/tree/26ad8d206ad01ba7d6b4ad10d52f8f584aa68ec6) |
| colored | 3.1.1 | [`5204a26`](https://github.com/colored-rs/colored/tree/5204a26619e10fda0adc77f07588811d6102a40d) |
| yansi | 1.0.1 | [`3e35184`](https://github.com/SergioBenitez/yansi/tree/3e35184fc181fef63bc11dedb22413e821168255) |
| anstyle 1.0.14, anstream 1.0.0, anstyle-query 1.1.5, colorchoice 1.0.5 | | [`f9a1b49`](https://github.com/rust-cli/anstyle/tree/f9a1b491750dcd6d9b7746bca442ddf2c3b92aca) |

## Summary

| | State | Env vars read (highest precedence first) | Colour depth | Override | Outer style restored after inner? |
|---|---|---|---|---|---|
| owo-colors | None by default. Opt-in per call site via `if_supports_color(Stream, ..)`; result cached per stream | Delegated to supports-color: `FORCE_COLOR`, `CLICOLOR_FORCE`, `NO_COLOR`, `TERM`, `COLORTERM`, `TERM_PROGRAM`, `CLICOLOR`, CI | On/off only (`has_basic`); no downgrade | Global on/off atomic, plus scoped `with_override` | No. Colours close with `39`/`49`, effects and `Style` with `0` |
| colored | One process-global, computed once | `CLICOLOR_FORCE`, `NO_COLOR`, `CLICOLOR` + stdout TTY; `COLORTERM` only for truecolour | Truecolour falls back to nearest 16 unless `COLORTERM` says otherwise | Global on/off; `no-color` cargo feature | Yes, by rewriting inner `ESC[0m` at format time (allocates) |
| yansi | One global `Condition` (fn pointer), plus optional per-`Style` condition | None by default. Opt-in conditions read `CLICOLOR_FORCE`, `CLICOLOR`, `NO_COLOR` | No downgrade | `enable()`, `disable()`, `whenever(cond)`; per-style `.whenever()` | Only with opt-in `.wrap()` (allocates); default is no |
| anstyle + anstream | Per stream, decided when the `AutoStream` is built; one global `ColorChoice` override | `NO_COLOR`, `CLICOLOR_FORCE`, `CLICOLOR`, then TTY and (`TERM` or CI) | No downgrade in `anstream`; strip or pass through | `ColorChoice::write_global`, or construct `AutoStream::new(stream, choice)` | No concept of nesting; caller emits prefix and reset |

## owo-colors (detection via supports-color)

**Detection.** Plain `.red()` etc. never consult the environment; the display wrappers write
escapes unconditionally ([`colors.rs#L131-L148`][owo-colors-rs]). Detection is opt-in per
value through `if_supports_color(Stream, closure)`, behind the `supports-colors` cargo
feature ([README][owo-readme], [`supports_colors.rs#L53-L61`][owo-supports]). The maintainers
have stated the crate will not read the environment itself ([#95][owo-95]) and that it does
no checking unless `if_supports_color` is used ([#33][owo-33]).

`if_supports_color` calls `supports_color::on_cached(stream)` and uses only `has_basic`, so
the decision is on/off: a 256 or truecolour style is not downgraded
([`supports_colors.rs#L67-L75`][owo-supports]). The cache is one `OnceLock` per stream
(stdout, stderr), filled on first use ([supports-color `lib.rs#L178-L183`][sup-lib]).

supports-color's precedence ([`lib.rs#L36-L52`, `#L90-L117`][sup-lib]):

1. `FORCE_COLOR`: `""` or `"true"` gives level 1, a number is clamped to 0..=3, `"false"`
   gives 0. Any result above 0 wins outright, **ahead of `NO_COLOR`** and the TTY check.
2. `CLICOLOR_FORCE` (only if `FORCE_COLOR` is unset): anything but `"0"` forces level 1.
3. Colour off if `NO_COLOR` is set to anything except `"0"`, or `TERM=dumb`, or the stream is
   not a TTY (unless `IGNORE_IS_TERMINAL` is set).
4. Level 3 if `COLORTERM` is `truecolor`/`24bit`, or `TERM` ends in `direct`/`truecolor`, or
   `TERM_PROGRAM=iTerm.app`.
5. Level 2 if `TERM_PROGRAM=Apple_Terminal` or `TERM` ends in `256`/`256color`.
6. Level 1 if `COLORTERM` is set at all, `TERM` is set and not `dumb`, `CLICOLOR` is not
   `"0"`, or a CI environment is detected.

Note `FORCE_COLOR=0`/`false` does not force colour off; it falls through to step 3.
`NO_COLOR=""` counts as set here, and `NO_COLOR=0` as unset, which differs from
[no-color.org][no-color] ("present and not an empty string").

**Overrides.** `set_override(bool)`, `unset_override()` and `with_override(bool, closure)`
write one global atomic; the scoped form restores the previous value with a drop guard so a
panic does not leak it ([`overrides.rs#L27-L46`, `#L61-L76`][owo-overrides]). The override
only affects `if_supports_color` ([#95][owo-95]). There is no way to query the resolved state
([#87][owo-87], open) and no per-stream or thread-local override (requested in [#33][owo-33]).

**Nesting.** Not restored. Foreground wrappers close with `ESC[39m` and background with
`ESC[49m` ([`colors.rs#L131-L148`][owo-colors-rs]); effect wrappers, fg+bg combos and
`Style` close with `ESC[0m` ([`styles.rs#L8-L20`][owo-styles], [`combo.rs#L22-L32`][owo-combo],
[`dyn_styles.rs#L579-L585`][owo-dynstyles]). Consequence: a foreground nested inside a
*background* survives, but a foreground nested inside another foreground returns to the
terminal default, not the outer colour. This is [#45][owo-45], open since 2022. The
maintainer's analysis there lists the only routes he sees: parse ANSI out of the formatted
inner string (what colored does; rejected for allocation and robustness), compile-time
knowledge of the nesting, or a dedicated context-aware format macro where the template
itself carries open/close markers. A later maintainer comment adds a thread-local
"current style" as a possible std-only route, judged complex for the benefit.
`StyledList` exists to shorten escape output for adjacent items; it is flat, not nested
([`styled_list.rs`][owo-styledlist]).

**Recurring complaints.** Nested colours ([#45][owo-45]); wanting env-driven control without
touching every call site ([#95][owo-95]); no introspection ([#87][owo-87]); wanting to style
a whole writer region rather than one value ([#41][owo-41]).

## colored

**Detection.** One global `SHOULD_COLORIZE: LazyLock<ShouldColorize>`, built from the
environment on first use and never re-read ([`control.rs#L86`, `#L105-L115`][col-control]).
Every `ColoredString` consults it when formatted ([`lib.rs#L382-L385`][col-lib]).

Precedence ([`control.rs#L118-L128`, `#L148-L159`][col-control], [README][col-readme]):

1. Manual override (`control::set_override`).
2. `CLICOLOR_FORCE` set and not `"0"`: colour on. This **beats `NO_COLOR`**, which the README
   states explicitly.
3. `NO_COLOR` set to anything, including the empty string: colour off.
4. Otherwise `CLICOLOR` (default on, `"0"` is off) AND **stdout** is a terminal.

`TERM` is not read ([#108][col-108], open: `TERM=dumb` still gets colour). `FORCE_COLOR` is
not read ([#232][col-232], open). `COLORTERM` is read only to decide whether a truecolour
value is emitted as 24-bit or mapped to the nearest basic colour by Euclidean distance
([`color.rs#L31-L34`, `#L57-L59`][col-color]); there is no 256-colour tier.

**Overrides.** `set_override(bool)` / `unset_override()` on the global, and a `no-color`
cargo feature that compiles colour out ([`control.rs#L73-L83`][col-control],
[`lib.rs#L387-L390`][col-lib]). The override is stored as two separate atomics, reported as a
race in [#229][col-229] (open).

**Nesting.** Restored, with caveats. `ColoredString` owns a `String`; at format time it scans
that string for the literal `ESC[0m` and inserts the outer style's opening sequence after
each one ([`lib.rs#L426-L457`, `#L604-L617`][col-lib]). This was added for
[#11][col-11] / changelog "nested ColoredString" fixes ([CHANGELOG][col-changelog]). Costs
visible in the source: it allocates and copies when a reset is present, only recognises the
exact full-reset sequence, and only works when the inner value has already been rendered to
a string (for example via `format!`). The owo-colors maintainer cites these as the reasons
he would not copy the approach ([#45][owo-45]).

**Recurring complaints.** Stderr loses colour when only stdout is redirected, because the
single global checks stdout ([#125][col-125], open; maintainers discussed and leaned towards
keeping it); `TERM` ignored ([#108][col-108]); `FORCE_COLOR` missing ([#232][col-232]);
override race ([#229][col-229]).

## yansi

**Detection.** One global `Condition`, a `fn() -> bool` held in an atomic pointer and called
every time a `Painted` value is formatted ([`global.rs#L3`, `#L82-L84`][yan-global],
[`condition.rs#L5-L18`][yan-condition]). The default only checks OS support, so on
non-Windows styling is always on and **no environment variable or TTY is consulted**
([`condition.rs#L90-L95`][yan-condition], [crate docs][yan-lib]). The owner's stated position
is that yansi should not pick a convention for the user ([#20][yan-20], [#7][yan-7]).

Opt-in building blocks behind `detect-tty` / `detect-env` features
([`condition.rs#L319-L356`][yan-condition]):

- TTY checks for stdout, stderr, stdin, and "stdout and stderr both".
- `CLICOLOR`: true if `CLICOLOR_FORCE` is set and not `"0"`, or `CLICOLOR` is unset or not `"0"`.
- `YES_COLOR`: true unless `NO_COLOR` is set to something other than `"0"`.
- `TTY_AND_COLOR`: both streams are TTYs AND `CLICOLOR` AND `YES_COLOR`. Because it is a
  conjunction, `CLICOLOR_FORCE` cannot force colour onto a pipe through this condition.

Each has a cached and a `_LIVE` variant. `TERM`, `COLORTERM` and `FORCE_COLOR` are not read;
there is no colour-depth tier.

**Overrides.** `yansi::enable()`, `disable()`, `whenever(Condition)` globally
([`global.rs#L19-L84`][yan-global]); `Style::whenever(Condition)` per style, ANDed with the
global ([`condition.rs#L7-L12`][yan-condition]). The per-style condition is how stream
awareness is expressed, e.g. a static `WARNING` style conditioned on `STDERR_IS_TTY`.

**Nesting.** Three documented "quirks" ([crate docs, "Wrapping" and "Lingering"][yan-lib]):

- Default: prefix, value, `ESC[0m` ([`paint.rs#L169-L177`][yan-paint],
  [`style.rs#L252-L260`][yan-style]). An inner reset drops the outer style.
- `.wrap()`: formats the inner value to a string and replaces each `ESC[0m` with
  `ESC[0m` + outer prefix ([`paint.rs#L211-L233`][yan-paint]). Needs `alloc`/`std`; docs
  state the cost is one extra allocation and replacement, only when the inner text contains
  styling.
- `.linger()` / `.resetting()`: suppress or force the trailing reset so a style spans
  several values without nesting at all.

**Recurring complaints.** Global enable/disable is not stream-aware and so steers users to
the wrong result when stdout and stderr differ ([#17][yan-17], raised by the later
anstream author); `NO_COLOR` handling contradicts the spec on `""` and `"0"`
([#52][yan-52], open); `FORCE_COLOR` unsupported ([#49][yan-49], open PR).

## anstyle, anstream, anstyle-query, colorchoice

**Split of responsibilities.** `anstyle` is plain data types for styles, meant for public
APIs ([`anstyle/src/lib.rs`][ans-anstyle]). Styling code always writes escapes. `anstream`
wraps a stream and decides, per stream, whether to pass escapes through, strip them, or (on
Windows) translate them ([`auto.rs#L8-L29`][ans-auto]). Detection therefore happens at the
sink, not in the value being formatted.

**Detection.** `anstream::stdout()` / `stderr()` build a fresh `AutoStream` each call, which
resolves a choice for that specific stream ([`anstream/src/lib.rs#L70-L73`][ans-streamlib]).
Precedence ([`auto.rs#L198-L223`][ans-auto], env semantics in
[`anstyle-query/src/lib.rs`][ans-query]):

1. Global `ColorChoice` if not `Auto`.
2. `NO_COLOR` non-empty: never.
3. `CLICOLOR_FORCE` non-empty: always.
4. `CLICOLOR=0`: never.
5. Stream is a terminal AND (`TERM` is set and not `dumb`, or `CLICOLOR` is set, or `CI` is
   set): always. Otherwise never.

`NO_COLOR` was moved above `CLICOLOR_FORCE` after [#178][ans-178]. `FORCE_COLOR` is not read;
the maintainer's reason in [#192][ans-192] (open) is that the three env-var conventions
disagree with each other and he did not want to arbitrate. `anstyle-query::truecolor()`
reads `COLORTERM` but nothing in `anstream/src` calls it (checked by grep), so there is no
depth downgrade; `anstyle-lossy` offers colour conversion as a separate utility. Whether
`anstream::println!` caches the stream between calls is **unverified**.

**Overrides.** `ColorChoice::write_global` sets one process-wide atomic
([`colorchoice/src/lib.rs#L29-L41`][ans-colorchoice]); otherwise the caller constructs
`AutoStream::new(stream, choice)` or `always`/`never` directly ([`auto.rs#L62-L72`][ans-auto]).
Callers who want different env rules are pointed at `anstyle-query` to compose their own
([#163][ans-163]).

**Nesting.** None. A `Style` renders its prefix; `{:#}` or `render_reset()` renders
`ESC[0m` when the style is non-empty ([`style.rs#L153-L159`][ans-style],
[`reset.rs#L22`][ans-reset]). Restoring an outer style is the caller's job. A request for a
reset-as-`Style` was answered as out of scope for a crate whose purpose is describing styles
in APIs ([#365][ans-365]).

**Recurring complaints.** `NO_COLOR` strips bold/underline too, because "never" strips every
escape; the reporter cites the no-color.org FAQ, the maintainer leans towards not changing
it ([#337][ans-337], open). Getting a plain "is this stream coloured" answer is verbose
([#91][ans-91], open). Width/alignment format specs count escape bytes ([#167][ans-167]).

## What the env-var conventions themselves say

- [no-color.org][no-color]: `NO_COLOR` present and non-empty disables colour; user config
  and CLI flags should override it; its FAQ says it is not meant to disable bold, underline
  or italic.
- [force-color.org][force-color]: `FORCE_COLOR` present and non-empty forces colour; its
  sample code checks `NO_COLOR` first.
- [bixense.com/clicolors][clicolors]: now marks itself deprecated in favour of the two
  above; empty values count as unset; `NO_COLOR` beats `CLICOLOR_FORCE`; existing
  implementations should treat `FORCE_COLOR` as an alias of `CLICOLOR_FORCE`.
- Numeric `FORCE_COLOR` levels (0-3) come from the npm `supports-color` lineage that the
  Rust crate ports ([supports-color `lib.rs#L1-L5`, `#L36-L42`][sup-lib]); they are not part
  of force-color.org.

No two of the four crates agree on precedence: colored puts `CLICOLOR_FORCE` above
`NO_COLOR`, supports-color puts `FORCE_COLOR` above `NO_COLOR`, anstream puts `NO_COLOR`
first, yansi reads nothing by default.

## Where spraypaint 0.1.2 sits today

From `spraypaint/src/detect.rs`, `ansi.rs`, `styled.rs` and `spraypaint-macros/src/lib.rs`
in this checkout, with a scratch binary run under `env -i` and piped through `cat -v`:

- One global `AtomicU8` level, detected once on first use; `set_color_level` overrides it.
  This is the colored/yansi shape, with a four-step level instead of a bool.
- Order is `NO_COLOR` (any value, including empty), `FORCE_COLOR`, `COLORTERM`, `TERM`,
  Windows hints, `CI`, then stdout TTY. `CLICOLOR` and `CLICOLOR_FORCE` are not read.
- The TTY check is last and only reached when `TERM` is unset or unrecognised. **(observed)**
  With `TERM=xterm-256color` and stdout piped, escapes are still written.
- `FORCE_COLOR=0` enables 16-colour output **(observed)**; the fallback match arm treats
  every unrecognised value as level 1.
- `paint_err` writes to stderr using the level derived from stdout.
- Level `None` suppresses attributes as well as colour (the anstream behaviour).
- Every styled value closes with `ESC[0m`. `paint!` renders a nested span to a `String`
  first and wraps it, so `{blue Welcome to {bold.underline spraypaint}!}` emits
  `ESC[34mWelcome to ESC[1;4mspraypaint ESC[0m ! ESC[0m` (spaces added): the trailing `!`
  is unstyled. **(observed)** This is the same failure as owo-colors #45.

## Implications for spraypaint

These are options and their costs as the peers show them. No recommendation is made here.

**Detection: where the decision lives**

- *Keep one process-global level* (colored, yansi). Simplest, cheap per format, works with
  plain `Display`. Known cost: stdout and stderr cannot differ, the most repeated complaint
  against colored and yansi ([#125][col-125], [#17][yan-17]).
- *Per-stream cached level, chosen at the call site* (owo-colors + supports-color). Fixes
  stream mismatch; `paint!(stderr, ..)` already knows its stream, but a bare
  `"x".red().to_string()` does not, so the `Display` path needs a rule (assume stdout, or
  always emit).
- *Always emit, adapt at the sink* (anstream). Cleanest separation and handles Windows
  translation, but moves spraypaint's `ColorLevel` downgrade (truecolour to 256 to 16) to
  somewhere that has to rewrite escapes, which anstream itself does not do. Could also mean
  depending on, or documenting interop with, anstream rather than reimplementing it.
- *No detection by default, opt-in conditions* (yansi). Maximum control, but every user
  re-derives the conventions, and yansi's own built-ins drew a spec-compliance bug.

**Detection: env vars and precedence**

- Which of `NO_COLOR` / forcing variable wins is a real fork: anstream, force-color.org and
  the current clicolors text say `NO_COLOR`; supports-color and colored say the force
  variable. spraypaint currently sides with `NO_COLOR` first.
- Empty-string handling: the specs say empty equals unset. spraypaint, colored and
  supports-color currently treat `NO_COLOR=""` as set.
- `FORCE_COLOR` as bool (force-color.org) versus level 0-3 (supports-color). spraypaint
  documents levels 1-3 in its README; `0` and `false` are the edge cases to define.
- Whether to read `CLICOLOR` / `CLICOLOR_FORCE` at all, given the spec now calls itself
  deprecated but colored, yansi, anstream and supports-color all still honour them.
- Whether `NO_COLOR` should leave bold/underline intact (spec FAQ) or strip everything
  (anstream's stance, spraypaint's current behaviour). Live disagreement in [#337][ans-337].
- Whether a non-TTY stream should override `TERM`/`COLORTERM`. supports-color, colored and
  anstream all turn colour off for a non-TTY unless a force variable is set, whatever `TERM`
  says; spraypaint currently does not.
- Peers lack, and users ask for: a way to query the resolved decision ([#87][owo-87],
  [#91][ans-91]); a scoped override ([`with_override`][owo-overrides] is the one example);
  a way to opt out of force variables for machine-parsed output ([#163][ans-163]).

**Nesting**

- *Leave it* (owo-colors, anstyle, yansi default). Zero cost; the README's own nested
  example renders its tail unstyled.
- *Runtime rewrite of inner resets* (colored, yansi `.wrap()`). Works for arbitrary
  already-rendered strings including third-party output; allocates, and only catches the
  reset forms it looks for. `paint!` already allocates a `String` per styled span, so the
  marginal cost is the scan and replace.
- *Targeted close codes* (`39`/`49`/`22`/`24`..., owo-colors for colours). No allocation;
  fixes "attribute inside colour" and "fg inside bg", but not same-property nesting such as
  fg inside fg.
- *Compile-time knowledge in the template macro*. `paint!` parses the nesting tree at
  compile time, which is the "context-aware format macro" route the owo-colors maintainer
  describes in [#45][owo-45] as the one that avoids runtime parsing. It can re-emit the
  parent style after a child closes, or flatten the tree into sibling runs with merged
  styles. It covers template-literal nesting only: a pre-styled value interpolated as
  `{expr}` still carries its own `ESC[0m`, so that case needs one of the options above or a
  documented limitation.
- These combine: e.g. macro-level restore for template nesting plus an opt-in wrap for
  interpolated values. Whether method-chain nesting outside the macro
  (`format!("{}", inner.red()).blue()`) is in scope is a separate question the peers answer
  differently.

[no-color]: https://no-color.org/
[force-color]: https://force-color.org/
[clicolors]: https://bixense.com/clicolors/

[owo-readme]: https://github.com/owo-colors/owo-colors/blob/2deaa27c091c2bcbd9aedaf41e71a7e95fb57fe2/README.md
[owo-colors-rs]: https://github.com/owo-colors/owo-colors/blob/2deaa27c091c2bcbd9aedaf41e71a7e95fb57fe2/src/colors.rs#L131-L148
[owo-supports]: https://github.com/owo-colors/owo-colors/blob/2deaa27c091c2bcbd9aedaf41e71a7e95fb57fe2/src/supports_colors.rs#L53-L75
[owo-overrides]: https://github.com/owo-colors/owo-colors/blob/2deaa27c091c2bcbd9aedaf41e71a7e95fb57fe2/src/overrides.rs#L27-L76
[owo-styles]: https://github.com/owo-colors/owo-colors/blob/2deaa27c091c2bcbd9aedaf41e71a7e95fb57fe2/src/styles.rs#L8-L20
[owo-combo]: https://github.com/owo-colors/owo-colors/blob/2deaa27c091c2bcbd9aedaf41e71a7e95fb57fe2/src/combo.rs#L22-L32
[owo-dynstyles]: https://github.com/owo-colors/owo-colors/blob/2deaa27c091c2bcbd9aedaf41e71a7e95fb57fe2/src/dyn_styles.rs#L579-L585
[owo-styledlist]: https://github.com/owo-colors/owo-colors/blob/2deaa27c091c2bcbd9aedaf41e71a7e95fb57fe2/src/styled_list.rs
[owo-33]: https://github.com/owo-colors/owo-colors/issues/33
[owo-41]: https://github.com/owo-colors/owo-colors/issues/41
[owo-45]: https://github.com/owo-colors/owo-colors/issues/45
[owo-87]: https://github.com/owo-colors/owo-colors/issues/87
[owo-95]: https://github.com/owo-colors/owo-colors/issues/95

[sup-lib]: https://github.com/zkat/supports-color/blob/26ad8d206ad01ba7d6b4ad10d52f8f584aa68ec6/src/lib.rs

[col-readme]: https://github.com/colored-rs/colored/blob/5204a26619e10fda0adc77f07588811d6102a40d/README.md
[col-changelog]: https://github.com/colored-rs/colored/blob/5204a26619e10fda0adc77f07588811d6102a40d/CHANGELOG.md
[col-control]: https://github.com/colored-rs/colored/blob/5204a26619e10fda0adc77f07588811d6102a40d/src/control.rs#L64-L160
[col-lib]: https://github.com/colored-rs/colored/blob/5204a26619e10fda0adc77f07588811d6102a40d/src/lib.rs#L382-L457
[col-color]: https://github.com/colored-rs/colored/blob/5204a26619e10fda0adc77f07588811d6102a40d/src/color.rs#L31-L62
[col-11]: https://github.com/colored-rs/colored/issues/11
[col-108]: https://github.com/colored-rs/colored/issues/108
[col-125]: https://github.com/colored-rs/colored/issues/125
[col-229]: https://github.com/colored-rs/colored/issues/229
[col-232]: https://github.com/colored-rs/colored/issues/232

[yan-lib]: https://github.com/SergioBenitez/yansi/blob/3e35184fc181fef63bc11dedb22413e821168255/src/lib.rs#L101-L253
[yan-global]: https://github.com/SergioBenitez/yansi/blob/3e35184fc181fef63bc11dedb22413e821168255/src/global.rs
[yan-condition]: https://github.com/SergioBenitez/yansi/blob/3e35184fc181fef63bc11dedb22413e821168255/src/condition.rs
[yan-paint]: https://github.com/SergioBenitez/yansi/blob/3e35184fc181fef63bc11dedb22413e821168255/src/paint.rs#L169-L262
[yan-style]: https://github.com/SergioBenitez/yansi/blob/3e35184fc181fef63bc11dedb22413e821168255/src/style.rs#L252-L260
[yan-7]: https://github.com/SergioBenitez/yansi/issues/7
[yan-17]: https://github.com/SergioBenitez/yansi/issues/17
[yan-20]: https://github.com/SergioBenitez/yansi/issues/20
[yan-49]: https://github.com/SergioBenitez/yansi/pull/49
[yan-52]: https://github.com/SergioBenitez/yansi/issues/52

[ans-anstyle]: https://github.com/rust-cli/anstyle/blob/f9a1b491750dcd6d9b7746bca442ddf2c3b92aca/crates/anstyle/src/lib.rs
[ans-style]: https://github.com/rust-cli/anstyle/blob/f9a1b491750dcd6d9b7746bca442ddf2c3b92aca/crates/anstyle/src/style.rs#L153-L159
[ans-reset]: https://github.com/rust-cli/anstyle/blob/f9a1b491750dcd6d9b7746bca442ddf2c3b92aca/crates/anstyle/src/reset.rs#L22
[ans-auto]: https://github.com/rust-cli/anstyle/blob/f9a1b491750dcd6d9b7746bca442ddf2c3b92aca/crates/anstream/src/auto.rs
[ans-streamlib]: https://github.com/rust-cli/anstyle/blob/f9a1b491750dcd6d9b7746bca442ddf2c3b92aca/crates/anstream/src/lib.rs#L70-L73
[ans-query]: https://github.com/rust-cli/anstyle/blob/f9a1b491750dcd6d9b7746bca442ddf2c3b92aca/crates/anstyle-query/src/lib.rs
[ans-colorchoice]: https://github.com/rust-cli/anstyle/blob/f9a1b491750dcd6d9b7746bca442ddf2c3b92aca/crates/colorchoice/src/lib.rs#L29-L41
[ans-91]: https://github.com/rust-cli/anstyle/issues/91
[ans-163]: https://github.com/rust-cli/anstyle/issues/163
[ans-167]: https://github.com/rust-cli/anstyle/issues/167
[ans-178]: https://github.com/rust-cli/anstyle/issues/178
[ans-192]: https://github.com/rust-cli/anstyle/issues/192
[ans-337]: https://github.com/rust-cli/anstyle/issues/337
[ans-365]: https://github.com/rust-cli/anstyle/issues/365
