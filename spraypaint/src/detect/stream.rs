//! Which stream the current render is for.
//!
//! A `Display` impl cannot see where its output is going, so it renders for
//! stdout. The routes that do know they write to stderr (`paint!(stderr, …)`,
//! `styled!(stderr, …)` and `.paint_err()`) open a [`StreamScope`] around
//! the render, and every style formatted on that thread until the scope
//! closes uses stderr's colour level.

use std::cell::Cell;
use std::marker::PhantomData;

use super::Stream;

#[cfg(all(test, feature = "macros"))]
mod macro_tests;
#[cfg(test)]
mod tests;

thread_local! {
    /// The stream renders on this thread are for.
    static CURRENT: Cell<Stream> = const { Cell::new(Stream::Stdout) };
}

/// The stream renders on this thread are for: stdout unless a
/// [`StreamScope`] is open.
pub(crate) fn current() -> Stream {
    // The thread-local is gone only while the thread is being torn down.
    CURRENT.try_with(Cell::get).unwrap_or(Stream::Stdout)
}

/// Keeps renders on this thread at stderr's colour level until dropped.
///
/// Plumbing for the macros: not part of the public API.
#[must_use = "the scope ends when this guard is dropped"]
#[derive(Debug)]
pub struct StreamScope {
    previous: Stream,
    /// The scope belongs to the thread that opened it.
    not_send: PhantomData<*const ()>,
}

/// Renders on this thread use stderr's colour level until the returned guard
/// is dropped, when the stream that was current before is restored.
pub fn stderr_scope() -> StreamScope {
    let previous = CURRENT.try_with(|current| current.replace(Stream::Stderr));
    StreamScope {
        previous: previous.unwrap_or(Stream::Stdout),
        not_send: PhantomData,
    }
}

impl Drop for StreamScope {
    fn drop(&mut self) {
        let _ = CURRENT.try_with(|current| current.set(self.previous));
    }
}
