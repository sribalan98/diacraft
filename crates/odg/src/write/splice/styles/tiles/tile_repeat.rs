//! How a tile covers a fill: `style:repeat`'s three words.

/// How a tile covers a fill: `style:repeat`'s three words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TileRepeat {
    /// Repeated: `repeat`.
    Repeat,
    /// One copy at the centre: `no-repeat`.
    Centre,
    /// One copy stretched to the fill: `stretch`.
    Stretch,
}

impl TileRepeat {
    /// The word of `style:repeat`.
    pub(crate) fn word(self) -> &'static str {
        match self {
            TileRepeat::Repeat => "repeat",
            TileRepeat::Centre => "no-repeat",
            TileRepeat::Stretch => "stretch",
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/styles/tiles/tile_repeat/tests.rs"]
mod tests;
