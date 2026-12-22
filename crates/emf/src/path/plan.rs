//! What a path writes: its box (left, top, right, bottom, both edges in) and the points it holds.

/// What a path writes: its box (left, top, right, bottom, both edges in) and the points it holds. A path with no figure has no box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Plan {
    pub bbox: Option<[i32; 4]>,
    pub points: u64,
}

impl Plan {
    pub(super) fn grow(&mut self, p: [i32; 2]) {
        self.bbox = Some(match self.bbox {
            None => [p[0], p[1], p[0], p[1]],
            Some([l, t, r, b]) => [l.min(p[0]), t.min(p[1]), r.max(p[0]), b.max(p[1])],
        });
    }
}
