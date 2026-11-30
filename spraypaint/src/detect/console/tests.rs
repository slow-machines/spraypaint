//! Which Windows terminals need escape processing switched on.

use super::interprets_escapes_itself;

fn env_of(pairs: &'static [(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    move |name| {
        let found = pairs.iter().find(|(key, _)| *key == name);
        found.map(|(_, value)| (*value).to_owned())
    }
}

#[test]
fn a_classic_console_sets_no_term_so_it_needs_switching_on() {
    assert!(!interprets_escapes_itself(&env_of(&[])));
}

#[test]
fn a_terminal_that_sets_term_interprets_escapes_itself() {
    let env = env_of(&[("TERM", "xterm-256color")]);
    assert!(interprets_escapes_itself(&env));
}

#[test]
fn an_empty_term_counts_as_unset() {
    assert!(!interprets_escapes_itself(&env_of(&[("TERM", "")])));
}

#[test]
fn windows_terminal_alone_still_goes_through_the_console() {
    let env = env_of(&[("WT_SESSION", "1")]);
    assert!(!interprets_escapes_itself(&env));
}
