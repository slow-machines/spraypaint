//! cargo run --example paint_macro
//!
//! A tour of the template grammar of `paint!` and `styled!`.

use spraypaint::{Colorize, paint, styled};

fn main() {
    let sections: [(&str, fn()); 8] = [
        ("Spans", spans),
        ("Nested spans", nested_spans),
        ("Interpolations", interpolations),
        ("Format specs", format_specs),
        ("Literal braces", literal_braces),
        ("Colour literals", colour_literals),
        ("Destination flags", destination_flags),
        ("styled!", styled_strings),
    ];
    for (title, section) in sections {
        paint!("\n{bold.underline {title}}");
        section();
    }
}

/// `{style.style text}`: style tokens joined by dots, then the content.
fn spans() {
    paint!("{red Error:} something went wrong");
    paint!("{green.italic hint:} try using --help");
    paint!("{black.on_yellow.bold  WARN } low disk space");
    paint!("{bright_blue.underline link:} https://example.com");
}

/// A span inside a span adds to the style around it.
fn nested_spans() {
    paint!("{blue Welcome to {bold.underline spraypaint}!}");
    paint!("{dim (c) 2026 {italic spraypaint contributors}}");
    paint!("{red.on_white.bold a{blue.italic b}c}");

    // A value that is styled itself does not end the span's style.
    let user = "Ferris";
    paint!("{blue User {user.red()} has logged in}");
}

/// Every group that is not a span is a Rust expression.
fn interpolations() {
    let name = "Ferris";
    let inbox = [3_u32, 14, 25];
    paint!("Hello {green.bold {name}}, you have {cyan {inbox.len()}} folders.");
    paint!("spraypaint v{yellow {env!(\"CARGO_PKG_VERSION\")}}");

    // A style token on its own is a variable; parentheses force an expression.
    let red = 255_u8;
    paint!("red channel: {red}, one less: {(red - 1)}");
}

/// `{expr:spec}` takes a standard format spec.
fn format_specs() {
    let rows = [("build", 0.9731_f64), ("test", 0.4267), ("docs", 1.0)];
    for (step, ratio) in rows {
        paint!("{bold {step:<6}} {cyan {ratio:>6.2}} [{green {step:?}}]");
    }
    paint!("largest u8: {u8::MAX:>5}, in hex: {u8::MAX:#06x}");
}

/// `{{` and `}}` are literal braces.
fn literal_braces() {
    let name = "Ferris";
    paint!("{{ \"name\": \"{name}\" }}");
    // Inside a span a `}` closes it, so the literal `}` comes after the span.
    paint!("{dim fn main() {{}}}");
}

/// `#rgb`, `#rrggbb`, `rgb(r,g,b)` and `xterm(n)`, and each after `on_`.
fn colour_literals() {
    paint!("{#f80 short hex} {#ff8800 long hex} {rgb(255, 136, 0) rgb}");
    paint!("{xterm(208) palette index} {on_xterm(17).bold on navy}");
    paint!("{#fff.on_#6c5ce7  white on purple } {black.on_rgb(253,121,168)  on pink }");
}

/// `inline` ends with no newline; `stderr` writes to stderr at its level.
fn destination_flags() {
    paint!(inline, "{yellow Loading}");
    for _ in 0..3 {
        paint!(inline, ".");
    }
    paint!(" {green done}");

    paint!(stderr, "{red.bold [ERROR]} this goes to stderr");
    paint!(stderr, inline, "{yellow retrying...}");
    paint!(inline, stderr, " {green ok}\n");
}

/// `styled!` returns the `String` instead of printing it.
fn styled_strings() {
    let greeting = styled!("Hello {green Ferris}!");
    let len = greeting.len();
    println!("{greeting} ({len} bytes including escapes)");

    let warning = styled!(stderr, "{yellow.bold Warning:} rendered for stderr");
    eprintln!("{warning}");
}
