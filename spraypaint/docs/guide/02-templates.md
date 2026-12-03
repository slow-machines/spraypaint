## Templates

A template is the string literal given to [`paint!`] or [`styled!`]. It holds
plain text, **spans** that style their content, and **interpolations** that
format a value into the output. Both macros need the `macros` feature.

```text
template       = { text | "{{" | "}}" | span | interpolation }
span           = "{" style-spec whitespace content "}"
style-spec     = style-token { "." style-token }
content        = { text | "{{" | span | interpolation }      (not empty)
interpolation  = "{" expression [ ":" format-spec ] "}"
```

The examples in this section render with colour off to show the text a
template produces, and at a pinned level to show its escape sequences.

### The two macros and their flags

`paint!` prints the template; `styled!` returns it as a `String`. Flags come
before the template and combine in any order.

| Call | Writes to | Ends with | Colour level |
|---|---|---|---|
| `paint!("…")` | stdout | newline | stdout's |
| `paint!(inline, "…")` | stdout | flush, no newline | stdout's |
| `paint!(stderr, "…")` | stderr | newline | stderr's |
| `paint!(stderr, inline, "…")` or `paint!(inline, stderr, "…")` | stderr | flush, no newline | stderr's |
| `styled!("…")` | the returned `String` | | stdout's |
| `styled!(stderr, "…")` | the returned `String` | | stderr's |

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{paint, styled};

paint!(inline, "{yellow Loading}");
paint!(inline, "...");
paint!(" {green done}");

paint!(stderr, "{red.bold FATAL:} unrecoverable error");
paint!(stderr, inline, "{yellow Retrying...}");
paint!(inline, stderr, " {green ok}\n");

let warning = styled!(stderr, "{yellow.bold Warning:} disk almost full");
eprintln!("{warning}");
# }
```

A flag the macro does not have (`styled!` takes only `stderr`), or one given
twice, is a compile error that names the flag. Nothing may follow the
template, not even a comma. A write failure panics, as with `println!`.

### Spans

A span is a brace group that starts with a style spec, then whitespace, then
content: `{red.bold Error:}`. The style spec is one or more
[style tokens](#style-tokens) joined by `.`.

- Exactly one whitespace character separates the spec from the content. Any
  further whitespace is content.
- A span needs content: `{red }` is a compile error.
- When two tokens of one spec set the same thing, the later one wins.

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel};

let line = with_color_level(ColorLevel::Ansi16, || {
    styled!("{red.bold Error:} disk full")
});
assert_eq!(line, "\x1b[1;31mError:\x1b[0m disk full");

with_color_level(ColorLevel::Off, || {
    // One separator; the second space and the trailing one are content.
    assert_eq!(styled!("[{on_blue  padded }]"), "[ padded ]");
});
# }
```

### Interpolations

Every brace group that is not a span is an interpolation: a Rust expression
whose value is formatted into the output with `Display`, or as its format
spec says.

- **A style token on its own is a variable.** `{red text}` is a span, but
  `{red}` is the variable `red`, and `{name}` is the variable `name`.
- **Parentheses force an interpolation.** `{red + 1}` is a span around the
  text `+ 1`; `{(red + 1)}` is the expression.
- **Any expression works**, not only a name: `{items.len()}`,
  `{user.name}`, `{u8::MAX}`.
- **There are no arguments after the template.** `{}` is a compile error,
  and so is `paint!("{} {}", a, b)`. Each expression goes inside its braces.

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel};

with_color_level(ColorLevel::Off, || {
    let red = 255_u8;
    let items = ["a", "b"];
    assert_eq!(styled!("{red}"), "255");
    assert_eq!(styled!("{(red - 1)}"), "254");
    assert_eq!(styled!("{red - 1}"), "- 1"); // a span around "- 1"
    assert_eq!(styled!("{items.len()} of {u8::MAX}"), "2 of 255");
    // An interpolation inside a span is styled with it.
    assert_eq!(styled!("{green.bold {red}} left"), "255 left");
});
# }
```

### Format specs

`{expr:spec}` formats the value with a standard format spec, the part of a
`format!` placeholder after its colon: `{count:>5}`, `{ratio:.2}`,
`{value:?}`, `{count:>width$}`.

The spec starts at the first colon that is not part of `::` and is not
inside parentheses, brackets, braces or a string or character literal. So
`{u8::MAX:>5}` works as written, and an expression with a colon of its own
goes in parentheses.

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel};

with_color_level(ColorLevel::Off, || {
    let (count, ratio, width) = (42_u32, 0.4267_f64, 6);
    assert_eq!(styled!("[{count:>5}]"), "[   42]");
    assert_eq!(styled!("[{count:>width$}]"), "[    42]");
    assert_eq!(styled!("{ratio:.2}"), "0.43");
    assert_eq!(styled!("{Some(count):?}"), "Some(42)");
    assert_eq!(styled!("[{u8::MAX:>5}]"), "[  255]");
    assert_eq!(styled!("[{(|x: u8| x)(1):>3}]"), "[  1]");
    // Inside a span too.
    assert_eq!(styled!("{cyan {ratio:.1}}"), "0.4");
});
# }
```

### Literal braces

`{{` prints `{` and `}}` prints `}`, as in `format!`. A lone `}` outside
every group, and a group that is never closed, are compile errors.

Inside a span a `}` always closes the span. That is what lets nested groups
end in `}}`, as in `{green.bold {name}}`. `{{` still prints `{` there, but a
literal `}` has to sit outside the span.

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel};

with_color_level(ColorLevel::Off, || {
    let name = "ferris";
    assert_eq!(styled!("{{ \"name\": \"{name}\" }}"), "{ \"name\": \"ferris\" }");
    assert_eq!(styled!("{{{name}}}"), "{ferris}");
    assert_eq!(styled!("{red {{x}"), "{x");
});

// The first `}` closes the span; `}}` after it is a literal brace.
let closed = with_color_level(ColorLevel::Ansi16, || styled!("{red a}}}"));
assert_eq!(closed, "\x1b[31ma\x1b[0m}");
# }
```

### Style tokens

**Colours:** `black` `red` `green` `yellow` `blue` `magenta` `cyan` `white`,
and each after `bright_`, as in `bright_red`.

**Backgrounds:** `on_` then any colour: `on_red`, `on_bright_blue`.

**Attributes:** `bold` `dim` `italic` `underline` `blink` `blink_fast`
`reverse` `hidden` `strikethrough`.

Each of these is also a method of the same name on [`Colorize`], [`Styled`]
and [`Style`]; one table generates all of them.

**Colour literals:**

| Token | Colour | As a background |
|---|---|---|
| `#rgb` | three hex digits, each doubled: `#f80` is `#ff8800` | `on_#f80` |
| `#rrggbb` | six hex digits | `on_#ff8800` |
| `rgb(r,g,b)` | three components from 0 to 255 | `on_rgb(10,20,30)` |
| `xterm(n)` | an index into the 256-colour palette | `on_xterm(17)` |

Spaces are allowed inside the parentheses: `{rgb(255, 136, 0) text}`. Every
literal is checked at compile time: a bad hex digit, a component above 255
or the wrong number of components is a compile error that names the token.

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel};

let render = || styled!("{#f80 a}{rgb(255, 136, 0).on_xterm(17) b}");
let truecolor = with_color_level(ColorLevel::TrueColor, render);
assert_eq!(
    truecolor,
    "\x1b[38;2;255;136;0ma\x1b[0m\x1b[38;2;255;136;0m\x1b[48;5;17mb\x1b[0m"
);

// The same template on a 16-colour terminal: the colours are downgraded.
let ansi16 = with_color_level(ColorLevel::Ansi16, || styled!("{#f80 a}"));
assert_eq!(ansi16, "\x1b[93ma\x1b[0m");
# }
```

```rust,compile_fail
# // Without the `macros` feature this fails to build too: no `styled!`.
let bad = spraypaint::styled!("{rgb(256,0,0) too much red}");
```

### Nested spans

A span inside a span adds to the style around it: an inner foreground or
background replaces the outer one, and attributes accumulate. When the inner
span ends, the outer style is in effect again.

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel};

let line = with_color_level(ColorLevel::Ansi16, || {
    styled!("{blue Welcome to {bold.underline spraypaint}!}")
});
// "Welcome to " and "!" are blue; "spraypaint" is blue, bold and underlined.
assert_eq!(
    line,
    "\x1b[34mWelcome to \x1b[0m\x1b[1;4;34mspraypaint\x1b[0m\x1b[34m!\x1b[0m"
);
# }
```

The macro works this out at compile time. It flattens the spans into sibling
**runs**, each with the merged style of the spans around it, and writes each
run straight to the destination.

An interpolated value may be styled already, and a styled value ends with a
full reset. So after every interpolation inside a span the macro emits the
span's style again:

```rust
# #[cfg(feature = "macros")]
# {
use spraypaint::{styled, with_color_level, ColorLevel, Colorize};

let name = "Ferris";
let line = with_color_level(ColorLevel::Ansi16, || {
    styled!("{blue User {name.red()} has logged in}")
});
// " has logged in" is still blue.
assert_eq!(
    line,
    "\x1b[34mUser \x1b[31mFerris\x1b[0m\x1b[34m has logged in\x1b[0m"
);
# }
```

This holds inside a template only. Outside one,
`format!("{}", inner.red()).blue()` loses the blue after `inner`, because a
styled value does not scan what it wraps.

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

The column counts characters of the template's text from 1, and a template
of several lines gets `at line 2, column 4`. The compiler underlines the
whole template: a macro on stable Rust cannot point inside a string literal.

These are errors too, each with a message of its own:

| Template | Error |
|---|---|
| `{blod text}` | Unknown style token: the group reads as a span, and is not a Rust expression. |
| `{rgb(256,0,0) x}`, `{#ff88 x}`, `{xterm(300) x}` | Invalid colour literal. |
| `{hex(#ff8800) x}` | Removed style token: write `{#ff8800 x}`. |
| `{red }` | Empty span. |
| `{}` | Empty group: there are no arguments to fill it from. |
| `{@x}`, `{$x}` | Reserved: groups starting with `@` or `$` are kept for later versions. |
| `{red text` | Unclosed `{`. |
| `text }` | Unmatched `}`: write `}}`. |
| `paint!("{} {}", a, b)` | No arguments after the template. |
| `paint!(stdout, "x")`, `paint!(inline, inline, "x")` | Unknown or repeated flag. |

A group that is neither a span nor one of these is handed to the compiler as
a Rust expression, so a mistake in the expression is an ordinary Rust error.
The wording of every message may change between releases.
