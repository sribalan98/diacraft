//! The ways an end may leave: one, or any.

use super::Dir;

/// The ways an end may leave: one, or any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirSet(u8);

impl DirSet {
    /// Any of the four ways.
    pub const ANY: DirSet = DirSet(0b1111);

    /// Just `way`.
    pub const fn only(way: Dir) -> DirSet {
        DirSet(1 << way.index())
    }

    pub const fn contains(self, way: Dir) -> bool {
        self.0 >> way.index() & 1 == 1
    }

    /// Whether more than one way is allowed.
    #[cfg_attr(not(kani), expect(dead_code, reason = "the proof harness reads it"))]
    pub(crate) const fn is_any(self) -> bool {
        self.0.count_ones() != 1
    }

    /// The single way, when there is just one.
    pub const fn single(self) -> Option<Dir> {
        match self.0 {
            0b0001 => Some(Dir::Right),
            0b0010 => Some(Dir::Up),
            0b0100 => Some(Dir::Left),
            0b1000 => Some(Dir::Down),
            _ => None,
        }
    }
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/route/src/geom/dir_set/kani_k9.rs"]
mod kani_k9;
