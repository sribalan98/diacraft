//! What the renderer keeps between frames for text.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_fonts::Face;
use diacraft_text::Laid;
use kurbo::BezPath;

use crate::frames::limits::{MAX_LAYOUT_CACHE, MAX_OUTLINE_CACHE};

/// The fewest entries a share's cache keeps, however many shares there are.
const MIN_SHARE_CACHE: usize = 64;

/// What the renderer keeps between frames for text. A face's outline would be parsed again on each call, and laying out characters no
/// face covers is slow (75 ms for 2,048 of them on one measure), so panning over the same text does not pay for either again.
pub(crate) struct Caches {
    /// Outlines by face and glyph; `None` for a glyph the face draws as blank.
    outlines: HashMap<(u64, u32), Option<Arc<BezPath>>>,
    /// Laid-out blocks by a hash of everything the layout was given.
    pub(super) layouts: HashMap<u64, Arc<Laid>>,
    /// How many blocks have been laid out since the renderer was made (not put back to 0 by [`Caches::clear`]).
    pub(super) laid_out: u64,
    /// Pictures decoded.
    pub(crate) pictures: crate::painting::picture::Pictures,
    /// How many outlines and layouts are kept before the table is emptied.
    max_outlines: usize,
    pub(super) max_layouts: usize,
}

impl Caches {
    /// Caches that keep at most `max_outlines` outlines and `max_layouts` layouts.
    pub(crate) fn with_caps(max_outlines: usize, max_layouts: usize) -> Caches {
        Caches {
            outlines: HashMap::new(),
            layouts: HashMap::new(),
            laid_out: 0,
            pictures: crate::painting::picture::Pictures::default(),
            max_outlines,
            max_layouts,
        }
    }

    /// One of `parts` caches that together keep what a whole one does (`share.rs`: each share of a parallel walk keeps its own).
    pub(crate) fn one_of(parts: usize) -> Caches {
        let parts = parts.max(1);
        Caches::with_caps((MAX_OUTLINE_CACHE / parts).max(MIN_SHARE_CACHE), (MAX_LAYOUT_CACHE / parts).max(MIN_SHARE_CACHE))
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

    pub(crate) fn outline(&mut self, face: &Face, gid: u32) -> Option<Arc<BezPath>> {
        let key = (face.id(), gid);
        if let Some(known) = self.outlines.get(&key) {
            return known.clone();
        }
        if self.outlines.len() >= self.max_outlines {
            self.outlines.clear();
        }
        let outline = face.outline(gid).filter(|p| !p.is_empty()).map(Arc::new);
        self.outlines.insert(key, outline.clone());
        outline
    }
}

impl Default for Caches {
    fn default() -> Caches {
        Caches::with_caps(MAX_OUTLINE_CACHE, MAX_LAYOUT_CACHE)
    }
}
