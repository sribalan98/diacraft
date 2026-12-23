//! An attribute's value: text, or a number read under [`Rules::numbers`] (its bits and its unit).

use std::cmp::Ordering;

use super::Hash;

/// An attribute's value: text, or a number read under [`Rules::numbers`] (its bits and its unit).
///
/// **A `Text` and an `Owned` of one string are one value** (equal, ordered alike, hashed alike): the owned one is text a rule made (a folded key, a value read through
/// the namespaces in scope, the place a [`Placed`] child leaves out), and it stands for what the other side writes. The two never meet in the other rules: they are
/// made by the name of the attribute, which both sides share.
#[derive(Debug, Clone)]
pub(crate) enum Val<'a> {
    Text(&'a str),
    Num(u64, &'a str),
    /// A value made from another: a folded key, or a value read through the namespaces in scope (an owned text).
    Owned(String),
}

impl Val<'_> {
    /// The text of a text value, and the kind (text before numbers).
    fn rank(&self) -> (u8, &str) {
        match self {
            Val::Text(s) => (0, s),
            Val::Owned(s) => (0, s.as_str()),
            Val::Num(_, unit) => (1, unit),
        }
    }
}

impl Val<'_> {
    pub(super) fn len(&self) -> usize {
        match self {
            Val::Text(s) => s.len(),
            Val::Num(_, unit) => 8 + unit.len(),
            Val::Owned(s) => s.len(),
        }
    }

    pub(crate) fn feed(&self, h: &mut Hash) {
        match self {
            Val::Text(s) => {
                h.byte(0);
                h.str(s);
            }
            Val::Num(bits, unit) => {
                h.byte(1);
                h.u64(*bits);
                h.str(unit);
            }
            // Alike to a text of the same string: they are one value (see [`Val`]).
            Val::Owned(s) => {
                h.byte(0);
                h.str(s);
            }
        }
    }
}

impl PartialEq for Val<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Val<'_> {}

impl PartialOrd for Val<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Val<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        let bits = |v: &Val<'_>| if let Val::Num(bits, _) = v { *bits } else { 0 };
        self.rank().cmp(&other.rank()).then_with(|| bits(self).cmp(&bits(other)))
    }
}
