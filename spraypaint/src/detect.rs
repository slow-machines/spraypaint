//! Colour level detection.
//!
//! The level is detected on first use and cached; [`set_color_level`]
//! overrides it. Detection is split in three:
//!
//! - `precedence`: the six-step table, a pure function of an environment
//!   lookup and a terminal flag.
//! - `depth`: step 6 of the table, with the platform-specific signals.
//! - `probe`: the impure edge that reads the real environment and stream.

use std::sync::atomic::{AtomicU8, Ordering};

mod depth;
mod precedence;
mod probe;

/// An environment lookup: the value of a variable, or `None` when it is unset.
type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The tier of colour capability a terminal has. Ordered: a higher level
/// shows every colour a lower one does.
///
/// A colour the level cannot show is downgraded to its nearest equivalent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum ColorLevel {
    /// No escape sequences at all, including bold and underline.
    Off = 0,
    /// The 16 ANSI colours.
    Ansi16 = 1,
    /// The 256-colour palette.
    Ansi256 = 2,
    /// 24-bit truecolour.
    TrueColor = 3,
}

impl ColorLevel {
    fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Off,
            1 => Self::Ansi16,
            2 => Self::Ansi256,
            _ => Self::TrueColor,
        }
    }
}

const UNSET: u8 = 255;
static LEVEL: AtomicU8 = AtomicU8::new(UNSET);

/// The colour level in use: detected on the first call, then cached.
///
/// Detection reads the environment and whether stdout is a terminal, in this
/// order of precedence. An empty variable counts as unset.
///
/// 1. `NO_COLOR` set: [`ColorLevel::Off`].
/// 2. `FORCE_COLOR`: `0` or `false` is Off; `1` or `true` is Ansi16; `2` is
///    Ansi256; `3` is TrueColor; any other value is Ansi16.
/// 3. `CLICOLOR_FORCE` set and not `0`: colour is on, at the depth from
///    step 6.
/// 4. stdout is not a terminal: Off.
/// 5. `TERM=dumb` or `CLICOLOR=0`: Off.
/// 6. Depth: `COLORTERM` of `truecolor` or `24bit` is TrueColor; `TERM`
///    containing `256color` is Ansi256; otherwise Ansi16. On Windows,
///    `WT_SESSION` or `TERM_PROGRAM=vscode` is also TrueColor.
///
/// Output that is piped or redirected therefore carries no escape sequences
/// unless `FORCE_COLOR` or `CLICOLOR_FORCE` asks for them. `CI` is not a
/// signal.
pub fn color_level() -> ColorLevel {
    let v = LEVEL.load(Ordering::Relaxed);
    if v == UNSET {
        let detected = probe::detect();
        LEVEL
            .compare_exchange(UNSET, detected as u8, Ordering::Relaxed, Ordering::Relaxed)
            .ok();
        ColorLevel::from_u8(LEVEL.load(Ordering::Relaxed))
    } else {
        ColorLevel::from_u8(v)
    }
}

/// Force a colour level for the whole process, bypassing detection.
pub fn set_color_level(level: ColorLevel) {
    LEVEL.store(level as u8, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_ordering() {
        assert!(ColorLevel::Off < ColorLevel::Ansi16);
        assert!(ColorLevel::Ansi16 < ColorLevel::Ansi256);
        assert!(ColorLevel::Ansi256 < ColorLevel::TrueColor);
    }

    #[test]
    fn round_trip_u8() {
        for v in 0u8..=3 {
            assert_eq!(ColorLevel::from_u8(v) as u8, v);
        }
    }
}
