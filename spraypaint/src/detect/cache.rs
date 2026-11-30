//! Each stream's detected colour level, found on first use and kept.

use std::sync::OnceLock;

use super::{ColorLevel, Stream, probe};

#[cfg(test)]
mod fake;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use fake::fake_detection;

/// One detected level per stream. Detection runs at most once for each.
pub(super) struct Cache {
    stdout: OnceLock<ColorLevel>,
    stderr: OnceLock<ColorLevel>,
}

impl Cache {
    pub(super) const fn new() -> Self {
        Self {
            stdout: OnceLock::new(),
            stderr: OnceLock::new(),
        }
    }

    /// The level of `stream`, calling `detect` if it is not yet known.
    pub(super) fn level(
        &self,
        stream: Stream,
        detect: impl FnOnce(Stream) -> ColorLevel,
    ) -> ColorLevel {
        let slot = match stream {
            Stream::Stdout => &self.stdout,
            Stream::Stderr => &self.stderr,
        };
        *slot.get_or_init(|| detect(stream))
    }
}

/// The levels detected for this process.
static DETECTED: Cache = Cache::new();

/// The detected level of `stream`: the environment and the stream are read
/// on the first call for that stream, and never again.
pub(super) fn detected(stream: Stream) -> ColorLevel {
    #[cfg(test)]
    if let Some(level) = fake::level(stream) {
        return level;
    }
    DETECTED.level(stream, probe::detect)
}
