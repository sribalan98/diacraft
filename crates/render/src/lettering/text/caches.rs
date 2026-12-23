//! What the renderer keeps between frames for text.

mod kept;

use std::sync::Arc;

use diacraft_fonts::Face;
use diacraft_text::{GlyphRun, Laid, Line, Note};
use kurbo::{BezPath, PathEl};

use crate::frames::limits::{MAX_LAYOUT_BYTES, MAX_OUTLINE_BYTES};
use kept::Kept;

/// The fewest bytes of outlines and of layouts a share's cache keeps, however many shares there are.
const MIN_SHARE_BYTES: usize = 256 * 1024;

/// What the renderer keeps between frames for text. A face's outline would be parsed again on each call, and laying out characters no
/// face covers is slow (75 ms for 2,048 of them on one measure), so panning over the same text does not pay for either again.
pub(crate) struct Caches {
    /// Outlines by face and glyph; `None` for a glyph the face draws as blank.
    outlines: Kept<(u64, u32), Option<Arc<BezPath>>>,
    /// Laid-out blocks by a hash of everything the layout was given.
    layouts: Kept<u64, Arc<Laid>>,
    /// How many blocks have been laid out since the renderer was made (not put back to 0 by [`Caches::clear`]).
    pub(super) laid_out: u64,
    /// Pictures decoded.
    pub(crate) pictures: crate::painting::picture::Pictures,
}

impl Caches {
    /// Caches that keep at most `outline_bytes` of outlines and `layout_bytes` of layouts.
    fn within(outline_bytes: usize, layout_bytes: usize) -> Caches {
        Caches {
            outlines: Kept::within(outline_bytes),
            layouts: Kept::within(layout_bytes),
            laid_out: 0,
            pictures: crate::painting::picture::Pictures::default(),
        }
    }

    /// One of `parts` caches that together keep what a whole one does (`share.rs`: each share of a parallel walk keeps its own).
    pub(crate) fn one_of(parts: usize) -> Caches {
        Caches::within(part_of(MAX_OUTLINE_BYTES, parts), part_of(MAX_LAYOUT_BYTES, parts))
    }

    /// Another frame begins: what the frame before the last asked for, and neither of the two since, gives its room to what this one needs.
    pub(crate) fn begin_frame(&mut self) {
        self.outlines.begin_frame();
        self.layouts.begin_frame();
        self.pictures.begin_frame();
    }

    /// How many blocks have been laid out.
    pub(crate) fn laid_out(&self) -> u64 {
        self.laid_out
    }

    pub(crate) fn clear(&mut self) {
        self.outlines.clear();
        self.layouts.clear();
        self.pictures.clear();
    }

    /// The layout kept under `key`.
    pub(super) fn layout(&mut self, key: u64) -> Option<Arc<Laid>> {
        self.layouts.get(&key)
    }

    /// Keeps a layout for the frames that follow, if there is room.
    pub(super) fn keep_layout(&mut self, key: u64, laid: &Arc<Laid>) {
        self.layouts.keep(key, Arc::clone(laid), laid_bytes(laid));
    }

    pub(crate) fn outline(&mut self, face: &Face, gid: u32) -> Option<Arc<BezPath>> {
        let key = (face.id(), gid);
        if let Some(known) = self.outlines.get(&key) {
            return known;
        }
        let outline = face.outline(gid).filter(|p| !p.is_empty()).map(Arc::new);
        let bytes = outline.as_ref().map_or(0, |path| size_of::<BezPath>().saturating_add(size_of_val::<[PathEl]>(path.elements())));
        self.outlines.keep(key, outline.clone(), bytes);
        outline
    }
}

impl Default for Caches {
    fn default() -> Caches {
        Caches::within(MAX_OUTLINE_BYTES, MAX_LAYOUT_BYTES)
    }
}

/// The bytes that each of `parts` caches may keep of the `most` one keeps: equal parts, and no fewer than [`MIN_SHARE_BYTES`].
fn part_of(most: usize, parts: usize) -> usize {
    (most / parts.max(1)).max(MIN_SHARE_BYTES)
}

/// The bytes a layout holds: its lists at the room they were given, and the words of its notes.
fn laid_bytes(laid: &Laid) -> usize {
    let run = |run: &GlyphRun| run.glyphs.capacity().saturating_mul(size_of::<diacraft_text::PlacedGlyph>());
    let line = |line: &Line| {
        let runs = line.runs.capacity().saturating_mul(size_of::<GlyphRun>());
        let decorations = line.decorations.capacity().saturating_mul(size_of::<diacraft_text::Decoration>());
        line.runs.iter().chain(line.bullet.iter()).map(run).fold(runs.saturating_add(decorations), usize::saturating_add)
    };
    let words = |note: &Note| match note {
        Note::StandIn { requested, used } => requested.capacity().saturating_add(used.capacity()),
        Note::FaceFailed { family } => family.capacity(),
        _ => 0,
    };
    let lists = laid.lines.capacity().saturating_mul(size_of::<Line>()).saturating_add(laid.notes.capacity().saturating_mul(size_of::<Note>()));
    let held = size_of::<Laid>().saturating_add(lists);
    laid.lines.iter().map(line).chain(laid.notes.iter().map(words)).fold(held, usize::saturating_add)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/lettering/text/caches/tests.rs"]
mod tests;
