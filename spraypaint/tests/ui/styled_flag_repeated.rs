//! `styled!` given `stderr` twice.

fn main() {
    let _ = spraypaint::styled!(stderr, stderr, "x");
}
