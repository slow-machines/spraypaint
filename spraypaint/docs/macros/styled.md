Returns a template as a `String`, with its styles rendered as escape
sequences: [`paint!`](crate::paint) without the printing.

```rust
use spraypaint::{styled, with_color_level, ColorLevel};

let count = 3;
let render = || styled!("{red.bold Error:} {count} files failed");

let coloured = with_color_level(ColorLevel::Ansi16, render);
assert_eq!(coloured, "\x1b[1;31mError:\x1b[0m 3 files failed");

let plain = with_color_level(ColorLevel::Off, render);
assert_eq!(plain, "Error: 3 files failed");

// `stderr` renders at stderr's colour level, for text written there.
let warning = styled!(stderr, "{yellow.bold Warning:} disk almost full");
eprintln!("{warning}");
```

The [guide](crate#templates) has the whole grammar; what follows is the
reference from the macro crate.

