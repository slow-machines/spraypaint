//! [`Attrs`]: the set of text attributes a [`Style`](super::Style) carries.

/// A set of SGR text attributes, one bit each. Private: the public API names
/// attributes only through the builders (ADR 0008).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct Attrs(u16);

/// Defines one flag per row and [`Attrs::SGR`], which pairs each flag with
/// its SGR parameter. The flag for parameter `n` is bit `n - 1`.
macro_rules! attr_flags {
    ($($flag:ident = $sgr:literal;)*) => {
        impl Attrs {
            $(
                #[doc = concat!("SGR ", $sgr)]
                pub(crate) const $flag: Attrs = Attrs(1 << ($sgr - 1));
            )*

            /// Every flag with its SGR parameter, in ascending order.
            pub(crate) const SGR: &[(Attrs, u8)] = &[$((Attrs::$flag, $sgr)),*];
        }
    };
}
attr_flags! {
    BOLD = 1;
    DIM = 2;
    ITALIC = 3;
    UNDERLINE = 4;
    BLINK = 5;
    BLINK_FAST = 6;
    REVERSE = 7;
    HIDDEN = 8;
    STRIKETHROUGH = 9;
}

impl Attrs {
    /// The empty set.
    pub(crate) const NONE: Attrs = Attrs(0);

    /// Whether every attribute in `other` is in `self`.
    pub(crate) const fn contains(self, other: Attrs) -> bool {
        self.0 & other.0 == other.0
    }

    /// The attributes in `self`, `other` or both.
    pub(crate) const fn union(self, other: Attrs) -> Attrs {
        Attrs(self.0 | other.0)
    }

    /// Whether no attribute is set.
    pub(crate) const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_are_distinct_bits_in_sgr_order() {
        for (i, &(flag, sgr)) in Attrs::SGR.iter().enumerate() {
            assert_eq!(usize::from(sgr), i + 1);
            assert_eq!(flag, Attrs(1 << i));
        }
        assert_eq!(Attrs::SGR.len(), 9);
    }

    #[test]
    fn union_and_contains() {
        let both = Attrs::BOLD.union(Attrs::ITALIC);
        assert!(both.contains(Attrs::BOLD) && both.contains(Attrs::ITALIC));
        assert!(!both.contains(Attrs::DIM));
        assert!(!Attrs::BOLD.contains(both));
        assert!(Attrs::NONE.is_empty() && !both.is_empty());
        assert_eq!(Attrs::default(), Attrs::NONE);
    }
}
