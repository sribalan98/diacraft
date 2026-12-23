//! What a query reads of the shapes near the subject that the library asks for: connection points and outlines, under the engine's budgets, which are the call's (`Spent`), not the query's.

use craft_snap as cs;
use diacraft_doc::Document;
use kurbo::{BezPath, Point};

use super::super::geometry::outline;
use super::super::{MAX_CONNECTION_ROWS, MAX_OUTLINE_SHAPES, SnapPage};
use super::Spent;
use crate::draw::Reader;

/// What a query reads of the shapes near the subject that the library asks for: connection points and outlines, under the engine's budgets, which are the
/// call's (`Spent`), not the query's.
pub(super) struct DocDetail<'a> {
    pub(super) doc: &'a Document,
    pub(super) page: &'a SnapPage,
    pub(super) reader: Reader<'a>,
    pub(super) points: bool,
    pub(super) outlines: bool,
    pub(super) spent: &'a mut Spent,
    /// For a connector's end: the shapes whose layers allow no glue, whose points and outlines are not read.
    pub(super) no_glue: Option<&'a std::collections::HashSet<u32>>,
}

impl DocDetail<'_> {
    /// Whether the shape `id` is one whose layers allow no glue, for a connector's end.
    fn barred(&self, id: u32) -> bool {
        self.no_glue.is_some_and(|set| set.contains(&id))
    }
}

impl cs::Detail for DocDetail<'_> {
    fn points(&mut self, id: cs::Id, spend: &mut cs::Spend<'_>, out: &mut Vec<(Point, cs::Kind, u32)>) {
        if !self.points {
            return;
        }
        let Some(item) = u32::try_from(id.0).ok().filter(|n| !self.barred(*n)).and_then(|n| self.page.shapes(self.doc).find(n)) else { return };
        // Counted over the layers and charged to the query before any row is merged.
        let rows = self.reader.connection_rows(&item.at);
        if rows > MAX_CONNECTION_ROWS || rows > self.spent.rows_left {
            self.spent.cut = true;
        } else if rows > 0 && spend.detail(rows as u64) {
            self.spent.rows_left -= rows;
            for cp in self.reader.connection_points_within(&item.at, rows).unwrap_or_default() {
                out.push((Point::new(cp.x / self.page.k, cp.y / self.page.k), cs::Kind::Point(0), cp.index));
            }
        }
    }

    fn outline(&mut self, id: cs::Id, _spend: &mut cs::Spend<'_>, out: &mut Vec<BezPath>) {
        if !self.outlines {
            return;
        }
        let Some((n, item)) =
            u32::try_from(id.0).ok().filter(|n| !self.barred(*n)).and_then(|n| self.page.shapes(self.doc).find(n).map(|item| (n, item)))
        else {
            return;
        };
        // Built once a call: a shape a later query asks for again is given the paths of the first, and is counted and charged once (the shapes whose outlines a call
        // reads are the call's distinct shapes, at most `MAX_OUTLINE_SHAPES`, whatever the number of queries it makes).
        if let Some(paths) = self.spent.outlines_read.get(&n) {
            out.extend(paths.iter().cloned());
            return;
        }
        if self.spent.outlined >= MAX_OUTLINE_SHAPES {
            self.spent.cut = true;
            return;
        }
        self.spent.outlined += 1;
        let shape = outline(&self.reader, &item.at, self.page.k, &mut self.spent.geometry);
        if shape.too_big > 0 {
            self.spent.cut = true;
        }
        out.extend(shape.paths.iter().cloned());
        self.spent.outlines_read.insert(n, shape.paths);
    }
}
