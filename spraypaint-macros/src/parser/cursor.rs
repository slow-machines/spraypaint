//! A position in a template that the parser moves forward.

/// The template being parsed and how far the parser has read.
pub(super) struct Cursor<'a> {
    template: &'a str,
    offset: usize,
}

impl<'a> Cursor<'a> {
    pub(super) fn new(template: &'a str) -> Self {
        Cursor {
            template,
            offset: 0,
        }
    }

    /// How many bytes of the template have been read.
    pub(super) fn offset(&self) -> usize {
        self.offset
    }

    /// The text not yet read.
    pub(super) fn rest(&self) -> &'a str {
        &self.template[self.offset..]
    }

    /// Reads one character.
    pub(super) fn bump(&mut self) -> Option<char> {
        let c = self.rest().chars().next()?;
        self.offset += c.len_utf8();
        Some(c)
    }

    /// Reads `expected` if it is next, and says whether it was.
    pub(super) fn eat(&mut self, expected: char) -> bool {
        let found = self.rest().starts_with(expected);
        if found {
            self.offset += expected.len_utf8();
        }
        found
    }

    /// Reads `len` bytes, which must end on a character boundary.
    pub(super) fn skip(&mut self, len: usize) {
        self.offset += len;
    }
}
