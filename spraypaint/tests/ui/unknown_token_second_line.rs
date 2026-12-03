//! A mistake on a later line of the template: the place is a line and a column.

fn main() {
    spraypaint::paint!("ab\n  {blod x}");
}
