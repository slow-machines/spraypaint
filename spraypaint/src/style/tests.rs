use super::*;

#[test]
fn builder_chaining() {
    let s = Style::new().red().bold().underline();
    assert_eq!(s.fg, Some(Color::RED));
    assert!(s.attrs.contains(Attrs::BOLD));
    assert!(s.attrs.contains(Attrs::UNDERLINE));
}

#[test]
fn merge_styles() {
    let base = Style::new().red().bold();
    let overlay = Style::new().blue().italic();
    let merged = base.merge(overlay);
    assert_eq!(merged.fg, Some(Color::BLUE));
    assert!(merged.attrs.contains(Attrs::BOLD));
    assert!(merged.attrs.contains(Attrs::ITALIC));
}
