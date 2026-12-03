//! An invalid hex colour as a background: the error names the whole token.

fn main() {
    spraypaint::paint!("{bold.on_#12 x}");
}
