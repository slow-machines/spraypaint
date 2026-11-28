//! Low-level ANSI SGR escape code writing.

use std::fmt;

use crate::color::Color;
use crate::detect::ColorLevel;
use crate::style::{Attrs, Style};

mod downgrade;

const ESC: &str = "\x1b[";
const RESET: &str = "\x1b[0m";

/// Most parameters one style can queue: nine attributes and two ANSI colours.
const MAX_PARAMS: usize = 11;

pub(crate) fn write_open(f: &mut fmt::Formatter<'_>, style: &Style) -> fmt::Result {
    let level = crate::detect::color_level();
    if level == ColorLevel::None {
        return Ok(());
    }
    let mut params = Params::default();
    for &(flag, sgr) in Attrs::SGR {
        if style.attrs.contains(flag) {
            params.push(sgr);
        }
    }
    if let Some(fg) = style.fg {
        params.color(f, downgrade::downgrade(fg, level), false)?;
    }
    if let Some(bg) = style.bg {
        params.color(f, downgrade::downgrade(bg, level), true)?;
    }
    params.flush(f)
}

pub(crate) fn write_close(f: &mut fmt::Formatter<'_>, style: &Style) -> fmt::Result {
    let level = crate::detect::color_level();
    if level == ColorLevel::None {
        return Ok(());
    }
    let has_style = style.fg.is_some() || style.bg.is_some() || !style.attrs.is_empty();
    if has_style {
        write!(f, "{RESET}")?;
    }
    Ok(())
}

/// One-byte SGR parameters waiting to be written as a single sequence.
#[derive(Default)]
struct Params {
    codes: [u8; MAX_PARAMS],
    len: usize,
}

impl Params {
    fn push(&mut self, code: u8) {
        self.codes[self.len] = code;
        self.len += 1;
    }

    /// Writes the queued parameters as one sequence and empties the queue.
    /// Writes nothing when the queue is empty.
    fn flush(&mut self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some((first, rest)) = self.codes[..self.len].split_first() else {
            return Ok(());
        };
        write!(f, "{ESC}{first}")?;
        for code in rest {
            write!(f, ";{code}")?;
        }
        self.len = 0;
        write!(f, "m")
    }

    /// Adds `color`, already downgraded to the active level, as a background
    /// or a foreground. An ANSI colour joins the queue; an extended colour
    /// flushes it and is written as its own sequence.
    fn color(&mut self, f: &mut fmt::Formatter<'_>, color: Color, is_bg: bool) -> fmt::Result {
        let extended = if is_bg { 48 } else { 38 };
        match color {
            Color::Ansi(c) if is_bg => self.push(c.bg_code()),
            Color::Ansi(c) => self.push(c.fg_code()),
            Color::Xterm(idx) => {
                self.flush(f)?;
                write!(f, "{ESC}{extended};5;{idx}m")?;
            }
            Color::Rgb(r, g, b) => {
                self.flush(f)?;
                write!(f, "{ESC}{extended};2;{r};{g};{b}m")?;
            }
        }
        Ok(())
    }
}
