//! A template mistake in `styled!`: the same parser, the same message.

fn main() {
    let _ = spraypaint::styled!("{blod x}");
}
