Prints a template: text with styled spans and interpolated values, to
stdout with a trailing newline.

```rust
use spraypaint::paint;

paint!("{red.bold Error:} something went wrong");
paint!("{blue Welcome to {bold.underline spraypaint}!}");

// Values are interpolated in place, with a format spec if wanted.
let (name, ratio) = ("Ferris", 0.4267_f64);
paint!("Hello {green.bold {name}}: {cyan {ratio:.2}} done");

// Colour literals, for the foreground and after `on_` for the background.
paint!("{#ff8800 orange} {rgb(255, 136, 0).on_xterm(17) orange on navy}");

// Flags: `inline` for no newline, `stderr` for stderr at its colour level.
paint!(inline, "{yellow Loading...}");
paint!(" {green done}");
paint!(stderr, "{red.bold FATAL:} disk full");
paint!(stderr, inline, "{yellow Retrying...}\n");
```

[`styled!`](crate::styled) takes the same templates and returns a `String`.
The [guide](crate#templates) has the whole grammar; what follows is the
reference from the macro crate.

