//! The stream a render is for: stdout unless a stderr scope is open.

use std::panic::catch_unwind;

use super::{current, stderr_scope};
use crate::detect::Stream;

#[test]
fn rendering_is_for_stdout_by_default() {
    assert_eq!(current(), Stream::Stdout);
}

#[test]
fn a_stderr_scope_lasts_until_its_guard_drops() {
    let scope = stderr_scope();
    assert_eq!(current(), Stream::Stderr);
    drop(scope);
    assert_eq!(current(), Stream::Stdout);
}

#[test]
fn nested_scopes_restore_the_outer_one() {
    let _outer = stderr_scope();
    drop(stderr_scope());
    assert_eq!(current(), Stream::Stderr);
}

#[test]
fn a_panic_inside_a_scope_restores_stdout() {
    let panicked = catch_unwind(|| {
        let _scope = stderr_scope();
        panic!("inside the scope");
    });
    assert!(panicked.is_err());
    assert_eq!(current(), Stream::Stdout);
}

#[test]
fn a_scope_is_local_to_its_thread() {
    let _scope = stderr_scope();
    let elsewhere = std::thread::spawn(current).join();
    assert_eq!(elsewhere.ok(), Some(Stream::Stdout));
}
