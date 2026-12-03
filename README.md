# spraypaint

<p align="center">
    <img width="250" height="250" alt="logo" src="https://i.postimg.cc/JhqpCWDh/logo.png" />
</p>

Terminal string styling for Rust.

```sh
cargo add spraypaint
```

### Cargo features

| Feature | Default | What it does |
|---|---|---|
| `macros` | on | The `paint!` and `styled!` template macros. |

If you only want the method API (`Colorize`, `Style`, gradients), turn the
feature off and skip compiling the proc-macro stack (`syn` and friends):

```sh
cargo add spraypaint --no-default-features
```

The macros expand to `::spraypaint::…` paths, so they do not work if you rename
the dependency in `Cargo.toml`.

## Quick Start

```rust
use spraypaint::{paint, Colorize};

fn main() {
    // paint! prints directly -- no println! wrapper needed
    paint!("{red.bold Error:} something went wrong");
    paint!("Hello {green.italic world}!");

    // Extension trait: chain styles then call .paint()
    "Warning".yellow().on_red().italic().paint();

    // Compose styled values for loggers / format strings
    let status = "OK".green().bold();
    println!("Status: {status}");
}
```

---

## The `paint!` Macro

`paint!` is the primary API. It prints to stdout with a newline, just like `println!`,
but with inline styled spans.

### Syntax

```rust
use spraypaint::{paint, styled};

// {style.style text content}
paint!("{red.bold Error:} something went wrong");

// Multiple styles with dots
paint!("{green.italic.underline Success:} done!");

// Nested spans
paint!("{blue Welcome to {bold.underline spraypaint}!}");

// Embed Rust expressions with {expr}
let name = "Ferris";
let count = 42_u32;
paint!("Hello {green.bold {name}}, you have {cyan {count}} messages.");

// Format a value with a standard format spec, {expr:spec}
let ratio = 0.4267_f64;
paint!("{count:>5} messages, {green {ratio:.2}} read");

// Literal braces are doubled, as in format!
paint!("{{ \"name\": \"{name}\" }}");

// A group with no space-separated content is always an interpolation,
// even when the variable is named like a style token
let red = 255_u8;
paint!("red channel: {red}");

// Parentheses force an interpolation where such a name is followed by a space
paint!("one less: {(red - 1)}");

// No newline (like print!)
paint!(inline, "{yellow Loading...}");

// To stderr, at stderr's colour level
paint!(stderr, "{red.bold FATAL:} unrecoverable error");

// Flags combine, in any order: stderr, no newline
paint!(stderr, inline, "{yellow Retrying...}");
paint!(inline, stderr, " {green done}");

// styled! returns a String instead of printing
let msg = styled!("{red.bold Error:} disk full");
println!("{msg}");

// styled!(stderr, ...) renders the String at stderr's colour level
let warning = styled!(stderr, "{yellow.bold Warning:} disk almost full");
eprintln!("{warning}");
```

### Destination flags

Flags come before the template and combine in any order.

| Call | Writes to | Ends with | Colour level |
|---|---|---|---|
| `paint!("…")` | stdout | newline | stdout's |
| `paint!(inline, "…")` | stdout | flush, no newline | stdout's |
| `paint!(stderr, "…")` | stderr | newline | stderr's |
| `paint!(stderr, inline, "…")` or `paint!(inline, stderr, "…")` | stderr | flush, no newline | stderr's |
| `styled!("…")` | the returned `String` | | stdout's |
| `styled!(stderr, "…")` | the returned `String` | | stderr's |

A flag the macro does not have (`styled!` takes only `stderr`), or one given
twice, is a compile error that names the flag. Write failures panic, as with
`println!`.

### Spans, interpolations and braces

- **Span or interpolation.** A brace group is a span only when it starts with
  a style spec (style tokens joined by `.`) followed by whitespace and
  content: `{red text}`. Every other group is an interpolation, so `{red}` is
  the variable `red` and `{name}` is the variable `name`.
- **One separator.** Exactly one whitespace character separates the style
  spec from the content. Any further whitespace is content:
  `{on_blue  padded }` prints ` padded ` on blue.
- **No empty spans.** `{red }` is a compile error.
- **Parentheses force an interpolation.** `{red + 1}` is a span around the
  text `+ 1`; write `{(red + 1)}` for the expression.
- **Format specs.** `{expr:spec}` formats the value with a standard format
  spec, as in `{count:>5}`, `{ratio:.2}` and `{value:?}`. The spec starts at
  the first colon that is not part of `::` and is not inside parentheses,
  brackets, braces or a string or character literal, so `{u8::MAX:>5}` works
  as written. An expression with a colon of its own goes in parentheses:
  `{(|x: u8| x)(1):>3}`.
- **Literal braces.** `{{` prints `{` and `}}` prints `}`. A lone `}` outside
  every group, and a group that is never closed, are compile errors.
- **Inside a span, `}` closes the span.** That is what lets nested groups end
  in `}}`, as in `{green.bold {name}}`. `{{` still prints `{` there, but a
  literal `}` has to sit outside the span: `{red a}}}` prints a red `a` and
  then an unstyled `}`.

### Nested spans

A span inside a span adds to the style around it: an inner foreground or
background replaces the outer one, and attributes accumulate. When the inner
span ends, the outer style is still in effect:

```rust
use spraypaint::paint;

// "Welcome to " and "!" are blue; "spraypaint" is blue, bold and underlined
paint!("{blue Welcome to {bold.underline spraypaint}!}");

// "b" is blue on white, bold and italic; "a" and "c" are red on white and bold
paint!("{red.on_white.bold a{blue.italic b}c}");
```

The macro works this out at compile time. It flattens the spans into sibling
runs, each with the merged style of the spans around it, and writes each run
straight to the destination, with no intermediate `String` per span.

An interpolated value may be styled already, and a styled value ends with a
full reset. So after every interpolation inside a span the macro emits the
span's style again:

```rust
use spraypaint::{paint, Colorize};

let name = "Ferris";
// " has logged in" is still blue
paint!("{blue User {name.red()} has logged in}");
```

This holds inside a template only. Outside one,
`format!("{}", inner.red()).blue()` loses the blue after `inner`, because a
styled value does not scan what it wraps. Use `paint!` or `styled!` to nest
styles.

### Recognized style tokens

**Colors:** `black` `red` `green` `yellow` `blue` `magenta` `cyan` `white`
and their `bright_` variants.

**Backgrounds:** prefix any color with `on_` -- `on_red`, `on_bright_blue`, etc.

**Attributes:** `bold` `dim` `italic` `underline` `blink` `blink_fast` `reverse` `hidden` `strikethrough`

**Colour literals:** `#f80` or `#ff8800` (hex digits), `rgb(255,136,0)` and
`xterm(208)` (an index into the 256-colour palette). Prefix any of them with
`on_` for a background: `on_#ff8800`, `on_rgb(10,20,30)`, `on_xterm(17)`.
Spaces are allowed inside the parentheses.

```rust
use spraypaint::paint;

paint!("{#ff8800 orange} {on_#222.bold dark panel}");
paint!("{rgb(255, 136, 0).on_xterm(17) orange on navy}");
```

Every literal is checked at compile time. A bad hex digit, a component above
255 or the wrong number of components is a compile error naming the token:
```text
error: invalid rgb colour `rgb(256,0,0)` in paint! template at column 2
       hint: write three components from 0 to 255, as in `rgb(255,136,0)` or `on_rgb(255, 136, 0)`
```

### Diagnostics

A mistake in a template is a compile error that names the offending token
and its column in the template. An unknown style token comes with the
nearest valid one and the families of style token:

```text
error: unknown style token `blod` in paint! template at column 2
       hint: did you mean `bold`?
       hint: colours are black, red, green, yellow, blue, magenta, cyan, white, and each after `bright_`
       hint: backgrounds are `on_` then a colour, as in `on_black`
       hint: attributes are bold, dim, italic, underline, blink, blink_fast, reverse, hidden, strikethrough
       hint: colour literals are `#rgb`, `#rrggbb`, `rgb(r,g,b)` and `xterm(n)`, and each after `on_`
       hint: a group that is not a span must be a valid Rust expression
 --> src/main.rs:4:12
  |
4 |     paint!("{blod Error:} disk full");
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^
```

The compiler underlines the whole template, because a macro on stable Rust
cannot point inside a string literal; the column in the message says where
to look. It counts characters of the template's text from 1, and a template
of several lines gets `at line 2, column 4`.

These are errors too, each with its own message:

- `{}`: there are no arguments after the template. Write the expression
  inside the braces, as in `{name}`, or `{{}}` for literal braces.
- Anything after the template: `paint!("{} {}", a, b)` is not supported.
- A group starting with `@` or `$`: both are reserved for later versions.

---

## Extension Trait

Import `Colorize` to style any `Display` value:

```rust
use spraypaint::Colorize;

// Colors
"red text".red().paint();
"blue text".blue().paint();
"custom".rgb(255, 87, 51).paint();
"hex".hex(0x6c5ce7).paint();
"xterm index".xterm(202).paint();

// Backgrounds
"warning".black().on_yellow().paint();
"danger".white().on_red().paint();
"panel".on_rgb(10, 20, 30).paint();
"panel".on_hex(0x0a141e).paint();
"panel".on_xterm(17).paint();

// Attributes
"bold".bold().paint();
"italic".italic().paint();
"underline".underline().paint();
"dim".dim().paint();
"strikethrough".strikethrough().paint();

// Chaining (flat -- no nesting penalty)
"error".red().bold().underline().paint();

// Without newline
"loading".yellow().paint_inline();

// To stderr, at stderr's colour level
"fatal".red().bold().paint_err();
```

Works on any `Display` type:

```rust
use spraypaint::Colorize;

42_i32.green().bold().paint();
3.14_f64.cyan().paint();
true.yellow().paint();
```

---

## Reusable Styles

```rust
use spraypaint::Style;

let error = Style::new().red().bold().underline();
let warn   = Style::new().yellow().bold();
let info   = Style::new().cyan();

error.apply("CRITICAL").paint();
warn.apply("WARNING").paint();
info.apply("INFO").paint();

// Merge styles
let loud_error = error.merge(Style::new().blink());
loud_error.apply("LOUD ERROR").paint();
```

---

## Gradients

```rust
use spraypaint::{Color, Colorize};

// Two stops
"Red to Cyan".gradient([Color::RED, Color::CYAN]).paint();

// Any number of stops (full rainbow)
let stops = [
    Color::rgb(255, 0, 0),
    Color::rgb(255, 165, 0),
    Color::rgb(255, 255, 0),
    Color::rgb(0, 255, 0),
    Color::rgb(0, 0, 255),
];
"The quick brown fox".gradient(stops).paint();

// Hex stops
"Purple to Pink".gradient([Color::hex(0x6c5ce7), Color::hex(0xfd79a8)]).paint();

// Attributes and backgrounds chain as on any styled value
"Bold on black".gradient([Color::CYAN, Color::MAGENTA]).bold().on_black().paint();
```

`gradient` takes any iterator of `Color`. It never panics: with no stops the
text is plain, and with one stop it is a solid colour. The colour advances per
`char`, and each one is downgraded to the terminal's colour level.

---

## Color Detection

stdout and stderr each have their own colour level, detected on first use and
cached. A program whose stdout is piped still gets colour on a terminal
stderr, and the reverse. For each stream, the first row that applies decides;
an empty variable counts as unset.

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

Two consequences worth knowing:

- Piped or redirected output has no escape sequences unless `FORCE_COLOR` or
  `CLICOLOR_FORCE` is set. Off means none at all, bold and underline included.
- `CI` is not a signal. A CI job that wants colour in its logs sets
  `FORCE_COLOR=1` (or `2`, `3`) or `CLICOLOR_FORCE=1`.

### Windows

On Windows the classic console shows escape sequences as text until escape
processing is switched on. spraypaint switches it on the first time it detects
a stream that is a terminal, so `paint!` works in `cmd.exe` and PowerShell
without setup. The mode belongs to the console, so it is switched on even when
one of stdout and stderr is redirected, and it is left on when the program
exits.

If the console refuses, the stream counts as not a terminal (step 4): it gets
plain text unless `FORCE_COLOR` or `CLICOLOR_FORCE` is set. A terminal that
sets `TERM`, such as mintty or Git Bash, interprets escapes itself and is not
asked. A classic console with no other signal is detected as 16 colours.

Ask which level a stream resolved to with `color_level`:

```rust
use spraypaint::{color_level, ColorLevel, Stream};

if color_level(Stream::Stderr) == ColorLevel::Off {
    // stderr is piped, or the user asked for no colour
}
```

### Which stream a render uses

A `Display` impl cannot see where its output is going, so a styled value
formatted with `println!`, `format!` or `.to_string()` renders at **stdout's**
level. Three routes render at stderr's level: `paint!(stderr, …)` (with or
without `inline`), `styled!(stderr, …)` and `.paint_err()`.

Known limitation: `eprintln!("{}", x.red())` uses stdout's level, not
stderr's. With stdout piped and stderr on a terminal it prints plain text.
Write `x.red().paint_err()` or `paint!(stderr, "{red {x}}")` instead.

### Overriding

`set_color_level` overrides both streams for the whole process; `None` returns
to detection:

```rust
use spraypaint::{set_color_level, ColorLevel};

set_color_level(Some(ColorLevel::TrueColor)); // e.g. --color=always
set_color_level(Some(ColorLevel::Off));       // no escape sequences at all
set_color_level(None);                        // back to detection
```

`with_color_level` overrides both streams on the current thread for the
duration of a closure. The previous state is restored when the closure
returns, and when it panics. Use it in tests, which run in parallel:

```rust
use spraypaint::{with_color_level, ColorLevel, Colorize};

#[test]
fn errors_are_red() {
    let rendered = with_color_level(ColorLevel::Ansi16, || "boom".red().to_string());
    assert_eq!(rendered, "\x1b[31mboom\x1b[0m");
}
```

The lookup order is: scoped override (`with_color_level`), then process-wide
override (`set_color_level`), then detection.

A colour the level cannot show is downgraded to its nearest equivalent:
`TrueColor` → `Ansi256` → `Ansi16`. At `Off` nothing is emitted.

---

## Color Reference

```rust
use spraypaint::Color;

let named = Color::RED;            // named constant (ANSI)
let rgb = Color::rgb(255, 87, 51); // 24-bit truecolour
let indexed = Color::xterm(202);   // xterm 256-colour index
const BRAND: Color = Color::hex(0xff5733); // hex literal, usable in a `const`
```

A hex colour that arrives as text, from a config file say, is parsed. Parsing
accepts `#rgb` and `#rrggbb`, with or without the `#`, and returns a
`ParseColorError` for anything else:

```rust
use spraypaint::{Color, ParseColorError};

fn main() -> Result<(), ParseColorError> {
    let brand: Color = "#ff5733".parse()?;
    let short: Color = "f00".parse()?; // 3-digit shorthand
    let bad: Result<Color, ParseColorError> = "#xyz".parse();
    assert!(bad.is_err());
    Ok(())
}
```

No colour input panics, and none is silently ignored. `Color::hex`, `.hex()`
and `.on_hex()` take a `u32` and use its low 24 bits, so they cannot fail.

---

## Examples

```sh
cargo run --example basic        # colors and attributes
cargo run --example paint_macro  # paint! macro features
cargo run --example gradient     # gradient text
cargo run --example detect       # color level detection
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
