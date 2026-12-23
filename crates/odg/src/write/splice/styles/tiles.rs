//! The tiles of the custom fill patterns a save writes as bitmap fills (ours).
//!
//! A fill whose pattern is a master (`FillPattern` 254, `USE("<name>")`) has no form in an OpenDocument drawing, and this crate draws nothing: the caller draws each tile
//! ([`WriteOptions::pattern_tiles`](super::super::super::WriteOptions::pattern_tiles), one PNG for each master's name) and the save writes the fill as `draw:fill="bitmap"`, naming a `draw:fill-image` of
//! DiaCraft's own in `office:styles` whose picture is `Pictures/DiaCraft_tile_<hash>.png` (`fx.rs`, `TileDef`), with `style:repeat` from the pattern's mode. The `USE` formula and the master
//! travel in DiaCraft's own data as every cell the markup cannot say, so DiaCraft reads its own pattern back and another program shows the tile.
//!
//! **The tiles are the save's own for as long as it runs** ([`in_force()`]): a save runs on one thread, and the style writers ask for a tile by the name a cell holds, where nothing else of the
//! options reaches. A tile is named by a hash of its bytes (64 bits, FNV-1a), so the same picture is one definition and one entry however many masters draw it, and a file saved again keeps them.
mod in_force;
mod tile_repeat;

pub use tile_repeat::TileRepeat;

pub(crate) use in_force::InForce;
use std::cell::RefCell;
use std::sync::Arc;

/// The most distinct tile pictures a save takes: past it the rest are not written as bitmaps (their fills are carried, as any fill the markup cannot say).
pub const MOST_TILES: usize = 256;

/// The most names a save takes for its tile pictures: a picture may be given under more than one name (a master's `NameU` and its `UniqueID`).
const MOST_TILE_NAMES: usize = 2 * MOST_TILES;

/// The most bytes one tile's picture may hold: a larger one is not written as a bitmap.
pub(crate) const MOST_TILE_BYTES: usize = 4 * 1024 * 1024;

/// The most bytes a tile's name may hold, as a cell's name may ([`diacraft_doc::MAX_NAME_BYTES`]): a master named longer has no tile, and its fill is carried.
pub(crate) const MOST_TILE_NAME_BYTES: usize = diacraft_doc::MAX_NAME_BYTES;

thread_local! {
    static TILES: RefCell<Vec<Tile>> = const { RefCell::new(Vec::new()) };
}

/// The tile of a fill pattern master, drawn by the caller.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternTile {
    /// The name a `USE` finds the master by: its `NameU` (or its `UniqueID`).
    pub name: String,
    /// The picture, a PNG.
    pub png: Arc<[u8]>,
    pub repeat: TileRepeat,
    /// The tile's size on paper, in inches.
    pub width: f64,
    pub height: f64,
}

/// A tile in force: what a style writer needs of it.
#[derive(Clone, Debug)]
pub(crate) struct Tile {
    pub name: String,
    pub png: Arc<[u8]>,
    pub repeat: TileRepeat,
    /// Thousandths of an inch, at least 1.
    pub width: u32,
    pub height: u32,
    pub hash: u64,
}

/// The FNV-1a hash of `bytes`, 64 bits.
pub(crate) fn hash_of(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// A length in thousandths of an inch, at least 1 and at most a million inches: `None` for one that is no number above 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the length is clamped to 1 to 1,000,000,000 thousandths of an inch, inside u32"
)]
fn mils(inches: f64) -> Option<u32> {
    (inches.is_finite() && inches > 0.0).then(|| (inches * 1000.0).round().clamp(1.0, 1.0e9) as u32)
}

/// Puts the tiles of `given` in force for the save on this thread: at most [`MOST_TILES`] distinct pictures (the same picture under a further name is taken too), at most
/// [`MOST_TILE_NAMES`] names in all, each with a name of at most [`MOST_TILE_NAME_BYTES`] bytes, a picture of at most [`MOST_TILE_BYTES`] bytes and a size above 0; a name given twice is the
/// first's.
pub(crate) fn in_force(given: &[PatternTile]) -> InForce {
    let mut now: Vec<Tile> = Vec::new();
    let mut pictures = 0usize;
    for t in given {
        if now.len() >= MOST_TILE_NAMES {
            break;
        }
        let (Some(width), Some(height)) = (mils(t.width), mils(t.height)) else { continue };
        if t.name.len() > MOST_TILE_NAME_BYTES || t.png.is_empty() || t.png.len() > MOST_TILE_BYTES || now.iter().any(|n| n.name == t.name) {
            continue;
        }
        let hash = hash_of(&t.png);
        if !now.iter().any(|n| n.hash == hash) {
            if pictures >= MOST_TILES {
                continue;
            }
            pictures += 1;
        }
        now.push(Tile { name: t.name.clone(), png: Arc::clone(&t.png), repeat: t.repeat, width, height, hash });
    }
    let before = TILES.with(|t| t.try_borrow_mut().map(|mut t| std::mem::replace(&mut *t, now)).unwrap_or_default());
    InForce { before }
}

/// The tile of the master named `name`, while a save has it in force.
pub(crate) fn find(name: &str) -> Option<Tile> {
    TILES.with(|t| t.try_borrow().ok().and_then(|t| t.iter().find(|tile| tile.name == name).cloned()))
}

/// The picture whose hash is `hash`, while a save has a tile of it in force.
pub(crate) fn picture(hash: u64) -> Option<Arc<[u8]>> {
    TILES.with(|t| t.try_borrow().ok().and_then(|t| t.iter().find(|tile| tile.hash == hash).map(|tile| Arc::clone(&tile.png))))
}

/// The package entry of the picture of hash `hash`.
pub(crate) fn picture_name(hash: u64) -> String {
    format!("Pictures/DiaCraft_tile_{hash:016x}.png")
}

/// The name a `FillPattern` cell's formula gives a master by `USE` (`USE("name")`, in any case, with white space round its parts), or `None` for any other formula. The text is read
/// here, as the file holds it: no evaluator runs in a save.
pub(crate) fn used_name(source: &str) -> Option<&str> {
    let text = source.trim();
    let head = text.get(..3)?;
    if !head.eq_ignore_ascii_case("USE") {
        return None;
    }
    let inner = text.get(3..)?.trim_start().strip_prefix('(')?.trim_end().strip_suffix(')')?.trim();
    let name = inner.strip_prefix('"')?.strip_suffix('"')?;
    (!name.contains('"')).then_some(name)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/styles/tiles/tests.rs"]
mod tests;
