//! A stand-in for detection in the crate's unit tests, so a test can give
//! the two streams known levels without a real terminal.
//!
//! It replaces only the last step of the lookup order (detection), and only
//! on the thread that asked, so tests using it run in parallel.

use std::cell::Cell;

use crate::detect::{ColorLevel, Stream};

thread_local! {
    /// The faked stdout and stderr levels, while a [`FakeDetection`] is alive.
    static FAKE: Cell<Option<(ColorLevel, ColorLevel)>> = const { Cell::new(None) };
}

/// Ends the faked detection when dropped.
#[must_use = "the fake ends when this guard is dropped"]
pub(crate) struct FakeDetection {
    previous: Option<(ColorLevel, ColorLevel)>,
}

/// Makes detection on this thread answer `stdout` and `stderr` until the
/// returned guard is dropped.
pub(crate) fn fake_detection(stdout: ColorLevel, stderr: ColorLevel) -> FakeDetection {
    let previous = FAKE.replace(Some((stdout, stderr)));
    FakeDetection { previous }
}

impl Drop for FakeDetection {
    fn drop(&mut self) {
        FAKE.set(self.previous);
    }
}

/// The faked level of `stream`, if detection is faked on this thread.
pub(super) fn level(stream: Stream) -> Option<ColorLevel> {
    let (stdout, stderr) = FAKE.get()?;
    Some(match stream {
        Stream::Stdout => stdout,
        Stream::Stderr => stderr,
    })
}
