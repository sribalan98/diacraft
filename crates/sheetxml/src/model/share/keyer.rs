//! The two keys of a decode.

use std::hash::{BuildHasher, Hasher, RandomState};

use diacraft_container::xml::El;

use super::{Hashing, Ours, Scope, walk};

/// The two keys of a decode.
pub(super) struct Keyer {
    pub(super) a: RandomState,
    pub(super) b: RandomState,
    /// Every unit has the one key (a test of what a collision does).
    pub(super) collide: bool,
}

impl Keyer {
    /// The key of `root`, a hash of its stream, the stream's length, and whether the subtree is relative to its part (see [`open`](crate::model::share::open)).
    pub(super) fn key_len(&self, root: &El, sc: &Scope<Ours>) -> (u128, u64, bool) {
        let mut out = Hashing { a: self.a.build_hasher(), b: self.b.build_hasher(), len: 0, relative: false };
        walk(root, sc, &mut out);
        let key = if self.collide { 0 } else { (u128::from(out.a.finish()) << 64) | u128::from(out.b.finish()) };
        (key, out.len, out.relative)
    }
}
