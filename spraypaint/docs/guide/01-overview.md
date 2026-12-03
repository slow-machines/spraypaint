# spraypaint

Terminal string styling for Rust: text is marked up with styles and rendered
as escape sequences suited to the terminal it is written to.

There are two ways to style text, and they mix freely:

- **Templates.** [`paint!`] prints a template and [`styled!`] returns it as a
  `String`. A template marks up text with spans, as in
  `{red.bold Error:} disk full`.
- **Methods.** [`Colorize`] adds `.red()`, `.bold()` and the rest to every
  `Display` value. [`Style`] is a reusable bundle of them, and [`Gradient`]
  colours text one character at a time.

Either way the output suits where it goes. Each of stdout and stderr has a
[`ColorLevel`], detected from the environment; a colour the terminal cannot
show is downgraded to the nearest one it can, and a pipe gets plain text.

This page is the full guide:

- [Quick start](#quick-start)
- [Cargo features](#cargo-features)
- [Templates](#templates): the grammar of `paint!` and `styled!`
- [Colour levels](#colour-levels): detection, overrides and downgrading
- [Windows](#windows)
- [Compatibility policy](#compatibility-policy)
- [Known limitations](#known-limitations)

## Quick start

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{paint, styled, Colorize};

// paint! prints a template, as println! prints a format string.
paint!("{red.bold Error:} something went wrong");
paint!("Hello {green.italic world}!");

// Values are interpolated in place: there are no trailing arguments.
let name = "Ferris";
let count = 42_u32;
paint!("Hello {green.bold {name}}, you have {cyan {count:>3}} messages.");

// styled! returns the String instead of printing it.
let line = styled!("{yellow.bold Warning:} low disk space");
println!("{line}");

// The method API: chain styles on any Display value, then print it...
"Warning".yellow().on_red().italic().paint();

// ...or keep the styled value and format it later.
let status = "OK".green().bold();
println!("status: {status}");
# }
```

The same quick start without the macros:

```rust
use spraypaint::{Color, Colorize, Style};

"Error: something went wrong".red().bold().paint();
42_i32.cyan().paint_inline();
println!(" messages");

const HEADING: Style = Style::new().bold().underline();
HEADING.apply("Report").paint();

"spraypaint".gradient([Color::MAGENTA, Color::CYAN]).bold().paint();
```

What an example in this guide prints depends on the terminal it runs in. An
example that shows escape sequences pins the level with
[`with_color_level`], which is also how to test a program's own output:

```rust
use spraypaint::{with_color_level, ColorLevel, Colorize};

let rendered = with_color_level(ColorLevel::Ansi16, || "boom".red().to_string());
assert_eq!(rendered, "\x1b[31mboom\x1b[0m");

let plain = with_color_level(ColorLevel::Off, || "boom".red().to_string());
assert_eq!(plain, "boom");
```

## Cargo features

| Feature | Default | What it does |
|---|---|---|
| `macros` | on | The `paint!` and `styled!` template macros. |

Turning `macros` off removes both macros, and with them the proc-macro crate
and its `syn` compile cost. The method API ([`Colorize`], [`Style`],
[`Gradient`]) and colour detection are unaffected:

```sh
cargo add spraypaint --no-default-features
```

With the feature off the crate has no dependencies on any target but
Windows, where it has one (see [Windows](#windows)).
