//! The buckets of one kind of box: a slot number for each box, in the cells it covers.

use std::collections::BTreeMap;

use crate::geom::Rect;
use crate::work::{Step, Work};

/// The most buckets one box may cover before it is a big box, one of a list every query looks at.
pub(crate) const MAX_BUCKETS_PER_BOX: i64 = 16;
/// A window of more columns than this is answered by one scan of the buckets in its columns instead of one probe for each column.
const MAX_WINDOW_COLUMNS: i64 = 64;

/// The buckets of one kind of box: a slot number for each box, in the cells it covers.
#[derive(Clone, Debug)]
pub(super) struct Index {
    cell: f64,
    map: BTreeMap<(i64, i64), Vec<u32>>,
    big: Vec<u32>,
}

impl Index {
    pub(super) fn new(cell: f64) -> Index {
        Index { cell, map: BTreeMap::new(), big: Vec::new() }
    }

    fn span(&self, r: &Rect) -> (i64, i64, i64, i64) {
        (bucket_of(r.x0, self.cell), bucket_of(r.x1, self.cell), bucket_of(r.y0, self.cell), bucket_of(r.y1, self.cell))
    }

    pub(super) fn insert(&mut self, slot: u32, r: &Rect) {
        let (x0, x1, y0, y1) = self.span(r);
        let count = (x1 - x0).saturating_add(1).saturating_mul((y1 - y0).saturating_add(1));
        if count > MAX_BUCKETS_PER_BOX {
            self.big.push(slot);
            return;
        }
        for bx in x0..=x1 {
            for by in y0..=y1 {
                self.map.entry((bx, by)).or_default().push(slot);
            }
        }
    }

    pub(super) fn remove(&mut self, slot: u32, r: &Rect) {
        let (x0, x1, y0, y1) = self.span(r);
        let count = (x1 - x0).saturating_add(1).saturating_mul((y1 - y0).saturating_add(1));
        if count > MAX_BUCKETS_PER_BOX {
            self.big.retain(|s| *s != slot);
            return;
        }
        for bx in x0..=x1 {
            for by in y0..=y1 {
                if let Some(list) = self.map.get_mut(&(bx, by)) {
                    list.retain(|s| *s != slot);
                    if list.is_empty() {
                        self.map.remove(&(bx, by));
                    }
                }
            }
        }
    }

    /// The slots in the buckets the window touches, each once and in order, at most [`MAX_QUERY_VISITS`](crate::MAX_QUERY_VISITS) entries looked at and each charged. `true` when the query was cut.
    pub(super) fn gather(&self, window: &Rect, work: &mut Work, out: &mut Vec<u32>, cap: usize) -> bool {
        out.clear();
        if !(window.x0.is_finite() && window.y0.is_finite() && window.x1.is_finite() && window.y1.is_finite()) {
            return true;
        }
        let mut visits = 0usize;
        let mut cut = false;
        // One visit of the query: charged, counted, and refused past the cap or the work.
        let mut visit = |work: &mut Work| -> bool {
            if visits >= cap || !work.charge_for(Step::Visit, 1) {
                return false;
            }
            visits += 1;
            work.walk(Step::Visit, 1);
            true
        };
        'all: {
            for slot in &self.big {
                if !visit(work) {
                    cut = true;
                    break 'all;
                }
                out.push(*slot);
            }
            let (x0, x1, y0, y1) = self.span(window);
            let columns = (x1 - x0).saturating_add(1);
            if columns <= MAX_WINDOW_COLUMNS {
                for bx in x0..=x1 {
                    if !visit(work) {
                        cut = true;
                        break 'all;
                    }
                    for (_, list) in self.map.range((bx, y0)..=(bx, y1)) {
                        if !visit(work) {
                            cut = true;
                            break 'all;
                        }
                        for slot in list {
                            if !visit(work) {
                                cut = true;
                                break 'all;
                            }
                            out.push(*slot);
                        }
                    }
                }
            } else {
                for ((_, by), list) in self.map.range((x0, i64::MIN)..=(x1, i64::MAX)) {
                    if !visit(work) {
                        cut = true;
                        break 'all;
                    }
                    if *by < y0 || *by > y1 {
                        continue;
                    }
                    for slot in list {
                        if !visit(work) {
                            cut = true;
                            break 'all;
                        }
                        out.push(*slot);
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        cut
    }
}

/// The bucket a coordinate falls in: no overflow for any input, and a number that is not finite goes to the outermost bucket on its side (NaN to the middle one).
#[expect(clippy::cast_possible_truncation, reason = "a bucket beyond i64's range saturates")]
pub fn bucket_of(v: f64, cell: f64) -> i64 {
    if v.is_nan() || cell.is_nan() || cell <= 0.0 || !cell.is_finite() {
        return 0;
    }
    let v = v.clamp(-crate::geom::MAX_COORD, crate::geom::MAX_COORD);
    (v / cell).floor() as i64
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/route/src/buckets/index/kani_k9.rs"]
mod kani_k9;
