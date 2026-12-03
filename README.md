# spraypaint

<p align="center">
    <img width="250" height="250" alt="logo" src="https://i.postimg.cc/JhqpCWDh/logo.png" />
</p>

Terminal string styling for Rust. Mark text up in a template, or chain
methods on any value; spraypaint renders escape sequences suited to the
terminal the text is written to, and plain text into a pipe.

```sh
cargo add spraypaint
```

- **Templates**: `paint!("{red.bold Error:} disk full")`, checked at compile
  time, with nested spans, inline values and colour literals.
- **Methods**: `"text".red().bold()` on anything that implements `Display`,
  reusable `Style`s, and gradients.
- **Per-stream detection**: stdout and stderr each get their own colour
  level, from `NO_COLOR`, `FORCE_COLOR`, `CLICOLOR_FORCE` and the terminal.
- **Automatic downgrade**: a truecolour value becomes the nearest colour a
  256-colour or 16-colour terminal has.
- **Small**: no dependencies off Windows beyond the optional macro crate, no
  `unsafe`.

**The full guide is the crate documentation on
[docs.rs/spraypaint](https://docs.rs/spraypaint):** the template grammar, the
detection precedence, Windows behaviour, the compatibility policy and the
known limitations.

## Quick start

```rust
use spraypaint::{paint, styled, Color, Colorize, Style};

fn main() {
    // paint! prints a template, as println! prints a format string
    paint!("{red.bold Error:} something went wrong");
    paint!("Hello {green.italic world}!");

    // Values go inside their braces; styled! returns a String
    let name = "Ferris";
    let greeting = styled!("Hello {green.bold {name}}!");
    println!("{greeting}");

    // The method API: chain styles on any Display value, then print it
    "Warning".yellow().on_red().italic().paint();
    42_i32.cyan().bold().paint();

    // Styled values compose with format strings and loggers
    let status = "OK".green().bold();
    println!("Status: {status}");

    // Reusable styles and gradients
    const HEADING: Style = Style::new().bold().underline();
    HEADING.apply("Report").paint();
    "spraypaint".gradient([Color::MAGENTA, Color::CYAN]).paint();
}
```

## Template grammar in one screen

```rust
use spraypaint::{paint, styled};

let (name, count, ratio) = ("Ferris", 42_u32, 0.4267_f64);

// {style.style text} is a span; style tokens are joined by dots
paint!("{green.italic.underline Success:} done!");

// Spans nest: the inner one adds to the style around it
paint!("{blue Welcome to {bold.underline spraypaint}!}");

// Any other group is a Rust expression, with an optional format spec
paint!("Hello {green.bold {name}}, {count:>5} messages, {cyan {ratio:.2}} read");

// A style token on its own is a variable; parentheses force an expression
let red = 255_u8;
paint!("red channel: {red}, one less: {(red - 1)}");

// {{ and }} are literal braces
paint!("{{ \"name\": \"{name}\" }}");

// Colour literals: #rgb, #rrggbb, rgb(r,g,b), xterm(n), and each after on_
paint!("{#ff8800 orange} {on_#222.bold dark panel}");
paint!("{rgb(255, 136, 0).on_xterm(17) orange on navy}");

// Flags come first: inline (no newline) and stderr (stderr's colour level)
paint!(inline, "{yellow Loading...}");
paint!(stderr, "{red.bold FATAL:} unrecoverable error");
paint!(stderr, inline, "{yellow Retrying...}");

// styled! returns the String; styled!(stderr, ...) renders it for stderr
let warning = styled!(stderr, "{yellow.bold Warning:} disk almost full");
eprintln!("{warning}");
```

| Style tokens | |
|---|---|
| Colours | `black` `red` `green` `yellow` `blue` `magenta` `cyan` `white`, and each after `bright_` |
| Backgrounds | `on_` then a colour or a colour literal: `on_red`, `on_bright_blue`, `on_#222` |
| Attributes | `bold` `dim` `italic` `underline` `blink` `blink_fast` `reverse` `hidden` `strikethrough` |
| Colour literals | `#f80` `#ff8800` `rgb(255,136,0)` `xterm(208)` |

Every style token is also a method: `"text".bright_red().on_black().bold()`.

A mistake in a template is a compile error that names the token and its
column:

```text
error: unknown style token `blod` in paint! template at column 2
       hint: did you mean `bold`?
```

There are no arguments after the template: `{}` and `paint!("{}", x)` are
compile errors. The
[guide](https://docs.rs/spraypaint/latest/spraypaint/#templates) has the
rest of the grammar.

## Colour detection in brief

- `NO_COLOR` turns colour off; it beats everything.
- `FORCE_COLOR` (`0` to `3`) and `CLICOLOR_FORCE` turn colour on even in a
  pipe.
- Otherwise piped or redirected output is plain text, and a terminal gets
  the depth that `COLORTERM` and `TERM` report.
- `set_color_level` overrides detection for the process (a `--color` flag);
  `with_color_level` overrides it for one closure (a test).
- `eprintln!("{}", x.red())` renders at stdout's level. For stderr, write
  `x.red().paint_err()` or `paint!(stderr, …)`.

The
[precedence table](https://docs.rs/spraypaint/latest/spraypaint/#detection-precedence)
has all six steps.

## Cargo features

| Feature | Default | What it does |
|---|---|---|
| `macros` | on | The `paint!` and `styled!` template macros. |

For the method API alone, turn the feature off and skip compiling the
proc-macro stack (`syn` and friends):

```sh
cargo add spraypaint --no-default-features
```

## Examples

```sh
cargo run --example basic        # colors and attributes
cargo run --example paint_macro  # paint! and styled! templates
cargo run --example gradient     # gradient text
cargo run --example detect       # color level detection
```

## Minimum supported Rust version

Rust 1.85. The
[compatibility policy](https://docs.rs/spraypaint/latest/spraypaint/#compatibility-policy)
says when it may rise and what semantic versioning covers.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
