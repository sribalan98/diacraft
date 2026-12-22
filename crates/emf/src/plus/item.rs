//! The EMF+ records of one item, as it writes them: the comment they go in, the bytes of the file, and the objects it holds.

use crate::limits::MAX_PATH_OBJECT_POINTS;
use crate::records::Out;

use crate::plus::{Comment, Data, Floats, IDENTITY, Objects, Pen, VERSION, id, kind, matrix, pty};

/// `RegionNodeDataTypeInfinite` (MS-EMFPLUS §2.1.1.26).
const REGION_INFINITE: u32 = 0x1000_0003;

/// The EMF+ records of one item, as it writes them: the comment they go in, the bytes of the file, and the objects it holds. Made by the
/// target's item hook (`EmfTarget::plus_item`), which writes the comment before the item's GDI records and outside any GetDC section.
pub(crate) struct Item<'a> {
    pub(crate) out: &'a mut Out,
    pub(crate) comment: &'a mut Comment,
    pub(crate) objects: &'a mut Objects,
}

impl Item<'_> {
    /// Adds a record. False when the file is refused.
    pub(crate) fn record(&mut self, ty: u16, flags: u16, data: &[u8]) -> bool {
        self.comment.record(self.out, ty, flags, data)
    }

    /// Writes the object `data` of kind `kind` to `id`, unless `id` holds the same bytes already (a pen or a font equal to the one in use).
    /// False when the file is refused.
    pub(crate) fn object(&mut self, kind: u16, id: u8, data: &[u8]) -> bool {
        if self.objects.holds(id, data) {
            return self.out.ok();
        }
        self.put(kind, id, data)
    }

    /// Writes the object `data` of kind `kind` to `id` whatever it holds. False when the file is refused.
    pub(crate) fn put(&mut self, kind: u16, id: u8, data: &[u8]) -> bool {
        if !self.record(pty::OBJECT, object_flags(kind, id), data) {
            return false;
        }
        self.objects.keep(id, data);
        true
    }

    /// Writes `path` as the path object `id`, charging its points to the EMF+ half, and answers its points; `None` when the file
    /// is refused. A path of no point, or past [`MAX_PATH_OBJECT_POINTS`], is the caller's to keep out: it is not written (`Some(0)`).
    // Holds a path object to MAX_PATH_OBJECT_POINTS points.
    #[expect(clippy::cast_possible_truncation, reason = "a path object holds at most MAX_PATH_OBJECT_POINTS (7,277) points, which fits u32")]
    pub(crate) fn path(&mut self, id: u8, path: &Floats) -> Option<u64> {
        let n = path.pts.len();
        if n == 0 || n > MAX_PATH_OBJECT_POINTS || path.types.len() != n {
            return self.out.ok().then_some(0);
        }
        // The reader keeps the object's points while it is held (the second count, and the reader's).
        if !self.out.charge_plus_points(n as u64) || !self.out.charge_plus_reader(n as u64, 1) {
            return None;
        }
        let mut d = Data::with_capacity(path_object_len(n).unwrap_or(0));
        // Version, the count, and PathPointFlags 0: float points, a plain type byte to each.
        d.u32(VERSION).u32(n as u32).u32(0);
        for p in &path.pts {
            d.f32(p[0]).f32(p[1]);
        }
        d.bytes(&path.types).pad();
        self.put(kind::PATH, id, &d.0).then_some(n as u64)
    }

    /// Writes `pen` to [`id::PEN`] unless it is the pen there. False when the file is refused.
    pub(crate) fn pen(&mut self, pen: &Pen) -> bool {
        self.object(kind::PEN, id::PEN, &pen.data().0)
    }

    /// `FillPath` of the path in `path_id`, its colour in the record (flag `0x8000`), as `ARGB`. The reader charges the path's
    /// `points` again for the item, and works through it.
    pub(crate) fn fill_path(&mut self, path_id: u8, argb: u32, points: u64) -> bool {
        if !self.out.charge_plus_reader(points, points.saturating_add(1)) {
            return false;
        }
        let mut d = Data::with_capacity(4);
        d.u32(argb);
        self.record(pty::FILL_PATH, 0x8000 | u16::from(path_id), &d.0)
    }

    /// `DrawPath` of the path in `path_id` with the pen in [`id::PEN`].
    pub(crate) fn draw_path(&mut self, path_id: u8, points: u64) -> bool {
        if !self.out.charge_plus_reader(points, points.saturating_add(1)) {
            return false;
        }
        let mut d = Data::with_capacity(4);
        d.u32(u32::from(id::PEN));
        self.record(pty::DRAW_PATH, u16::from(path_id), &d.0)
    }

    /// `Save` with the stack index `k`.
    pub(crate) fn save(&mut self, k: u32) -> bool {
        let mut d = Data::with_capacity(4);
        d.u32(k);
        self.record(pty::SAVE, 0, &d.0)
    }

    /// `Restore` of the stack index `k`.
    pub(crate) fn restore(&mut self, k: u32) -> bool {
        let mut d = Data::with_capacity(4);
        d.u32(k);
        self.record(pty::RESTORE, 0, &d.0)
    }

    /// `SetClipPath` of the path in `path_id`, intersected with the clip in force (`CombineModeIntersect`, 1, in flag bits 8 to 11).
    pub(crate) fn set_clip_path(&mut self, path_id: u8) -> bool {
        self.record(pty::SET_CLIP_PATH, 0x0100 | u16::from(path_id), &[])
    }

    /// The opening of an item's frame (the reference app's order): `Save` with the stack index `k`, the text rendering hint
    /// `AntialiasGridFit` (3), anti-aliasing on at `AntiAlias8x4` (`0x0009`), the interpolation mode `HighQualityBicubic` (7), and the
    /// item's world transform `m`. 88 bytes.
    pub(crate) fn open(&mut self, k: u32, m: &[f32; 6]) -> bool {
        self.save(k)
            && self.record(pty::SET_TEXT_RENDERING_HINT, 0x0003, &[])
            && self.record(pty::SET_ANTI_ALIAS_MODE, 0x0009, &[])
            && self.record(pty::SET_INTERPOLATION_MODE, 0x0007, &[])
            && self.record(pty::SET_WORLD_TRANSFORM, 0, &matrix(m).0)
    }

    /// The close of an item's frame: the identity twice and `Restore` of `k`. 88 bytes.
    pub(crate) fn close(&mut self, k: u32) -> bool {
        self.record(pty::SET_WORLD_TRANSFORM, 0, &matrix(&IDENTITY).0)
            && self.record(pty::SET_WORLD_TRANSFORM, 0, &matrix(&IDENTITY).0)
            && self.restore(k)
    }

    /// `GetDC`: the EMF records after the comment, up to the next EMF+ record, are a GetDC section.
    pub(crate) fn get_dc(&mut self) -> bool {
        self.record(pty::GET_DC, 0, &[])
    }

    /// The clip reset at the end: a region of one infinite node in id 2, and `SetClipRegion` replace of it.
    pub(crate) fn reset_clip(&mut self) -> bool {
        let mut d = Data::with_capacity(12);
        d.u32(VERSION).u32(0).u32(REGION_INFINITE);
        // CombineModeReplace (0) in flag bits 8 to 11, the region's id in the low byte.
        self.put(kind::REGION, id::CLIP, &d.0) && self.record(pty::SET_CLIP_REGION, u16::from(id::CLIP), &[])
    }

    /// `EmfPlusEndOfFile`.
    pub(crate) fn end_of_file(&mut self) -> bool {
        self.record(pty::END_OF_FILE, 0, &[])
    }
}

/// The flags of an `EmfPlusObject` record: the object type in bits 8 to 14 and the id in the low byte (MS-EMFPLUS §2.3.5.1).
pub(crate) fn object_flags(kind: u16, id: u8) -> u16 {
    ((kind & 0x7F) << 8) | u16::from(id)
}

/// The bytes of a path object of `n` points: `Version`, the count, the flags, the points, the types, padding. `None` past `u32`.
pub(crate) fn path_object_len(n: usize) -> Option<usize> {
    n.checked_mul(9)?.checked_add(12)?.checked_next_multiple_of(4)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/plus/item/tests.rs"]
mod tests;
