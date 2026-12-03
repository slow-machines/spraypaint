## Colour levels

A [`ColorLevel`] is the tier of colour a terminal has: `Off`, `Ansi16`,
`Ansi256` or `TrueColor`. Each [`Stream`], stdout and stderr, has its own
level, so a program whose stdout is piped still gets colour on a terminal
stderr, and the reverse.

[`color_level`] answers for a stream. It looks in three places, in order:

1. the level of a [`with_color_level`] closure running on this thread;
2. the level set for the process with [`set_color_level`];
3. the detected level.

```rust
use spraypaint::{color_level, ColorLevel, Stream};

if color_level(Stream::Stderr) == ColorLevel::Off {
    // stderr is piped, or the user asked for no colour
}
```

### Detection precedence

A stream's level is detected the first time it is needed and then cached:
the environment and the stream are read once, and a variable changed later
has no effect. For each stream the first step that applies decides. A
variable that is set but empty counts as unset, at every step.

| Step | Signal | Colour level |
|---|---|---|
| 1 | `NO_COLOR` set | Off |
| 2 | `FORCE_COLOR=0` or `false` | Off |
| 2 | `FORCE_COLOR=1` or `true` | 16 colours |
| 2 | `FORCE_COLOR=2` | 256 colours |
| 2 | `FORCE_COLOR=3` | Truecolour |
| 2 | `FORCE_COLOR` set to anything else | 16 colours |
| 3 | `CLICOLOR_FORCE` set and not `0` | On, at the depth from step 6 |
| 4 | The stream is not a terminal (piped or redirected) | Off |
| 5 | `TERM=dumb` or `CLICOLOR=0` | Off |
| 6 | `COLORTERM=truecolor` or `24bit` | Truecolour |
| 6 | `TERM` contains `256color` | 256 colours |
| 6 | Windows only: `WT_SESSION` set, or `TERM_PROGRAM=vscode` | Truecolour |
| 6 | Anything else | 16 colours |

What follows from the table:

- `NO_COLOR` beats everything, the force variables included. Its value does
  not matter: `NO_COLOR=0` is Off as well.
- `FORCE_COLOR` names the level itself and ignores what the terminal
  reports. `FORCE_COLOR=1` on a truecolour terminal is 16 colours, and
  `FORCE_COLOR=0` beats `CLICOLOR_FORCE`.
- `CLICOLOR_FORCE` only turns colour on; the depth still comes from
  `COLORTERM` and `TERM`. It beats `TERM=dumb` and `CLICOLOR=0`.
- Piped or redirected output has no escape sequences unless `FORCE_COLOR`
  or `CLICOLOR_FORCE` asks for them. Off means none at all, bold and
  underline included.
- `CI` is not a signal. A CI job that wants colour in its logs sets
  `FORCE_COLOR=1` (or `2`, `3`) or `CLICOLOR_FORCE=1`.
- At step 6 the highest level any signal gives is used.

The table is part of the [compatibility policy](#compatibility-policy). The
level a particular terminal is detected at may improve between releases.

### Overriding

[`set_color_level`] overrides both streams for the whole process, which is
what a `--color` flag wants. `None` returns to detection:

```rust
use spraypaint::{set_color_level, ColorLevel};

set_color_level(Some(ColorLevel::TrueColor)); // --color=always
set_color_level(Some(ColorLevel::Off));       // --color=never
set_color_level(None);                        // --color=auto
```

[`with_color_level`] overrides both streams on the current thread for the
duration of a closure. Whatever was in force before is back when the closure
returns, and when it panics. Use it in tests, which run in parallel:

```rust
use spraypaint::{with_color_level, ColorLevel, Colorize};

let rendered = with_color_level(ColorLevel::Ansi16, || "boom".red().to_string());
assert_eq!(rendered, "\x1b[31mboom\x1b[0m");

// Scopes nest, and the inner one wins.
let inner = with_color_level(ColorLevel::TrueColor, || {
    with_color_level(ColorLevel::Off, || "boom".red().to_string())
});
assert_eq!(inner, "boom");
```

An override sets both streams to the same level. Other threads, including
threads the closure spawns, do not see a scoped override.

### Which stream a render uses

A `Display` impl cannot see where its output is going, so a styled value
formatted with `println!`, `format!` or `.to_string()` renders at
**stdout's** level. These render at stderr's level:

- `paint!(stderr, …)`, with or without `inline`;
- `styled!(stderr, …)`;
- `.paint_err()` on a [`Styled`] value or a [`Gradient`].

```rust
use spraypaint::Colorize;

let problem = "disk full";
problem.red().bold().paint_err();        // stderr's level
eprintln!("{}", problem.red().bold());   // stdout's level: see Known limitations
```

### Downgrading

A colour the level cannot show is downgraded to its nearest equivalent at
render time: a truecolour value to the 256-colour palette, and either to the
16 ANSI colours. At `Off` nothing is emitted. So a program writes one colour
and gets a sensible result everywhere:

```rust
use spraypaint::{with_color_level, ColorLevel, Colorize};

let orange = || "x".rgb(255, 87, 51).to_string();
assert_eq!(with_color_level(ColorLevel::TrueColor, orange), "\x1b[38;2;255;87;51mx\x1b[0m");
assert_eq!(with_color_level(ColorLevel::Ansi256, orange), "\x1b[38;5;209mx\x1b[0m");
assert_eq!(with_color_level(ColorLevel::Ansi16, orange), "\x1b[91mx\x1b[0m");
assert_eq!(with_color_level(ColorLevel::Off, orange), "x");
```

The mapping is a nearest-colour heuristic. Which substitute a colour gets is
not guaranteed between releases.

## Windows

The classic Windows console shows escape sequences as text until escape
processing (virtual-terminal processing) is switched on. spraypaint switches
it on the first time it detects a stream that is a terminal, so `paint!`
works in `cmd.exe` and PowerShell without setup.

- **The mode belongs to the console**, not to stdout or stderr. spraypaint
  opens the console itself to switch it on, so a console stderr gets colour
  when stdout is redirected, and the reverse.
- **The mode is left on** when the program exits. The console is shared with
  the parent shell, which keeps the mode.
- **If the console refuses**, the stream counts as not a terminal (step 4 of
  the precedence): it gets plain text unless `FORCE_COLOR` or
  `CLICOLOR_FORCE` is set.
- **A terminal that sets `TERM`**, such as mintty or Git Bash, interprets
  escapes itself and has no console to switch on, so it is not asked.
- **Depth.** A classic console with no other signal is detected as 16
  colours. Windows Terminal (`WT_SESSION`) and the VS Code terminal
  (`TERM_PROGRAM=vscode`) are detected as truecolour.

The switch is made through the `enable-ansi-support` crate, a dependency on
Windows only. spraypaint itself has no `unsafe` code on any platform.
