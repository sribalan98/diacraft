//! A figure of a path: its start, its segments and whether it was closed.

use crate::path::Seg;

/// A figure of a path: its start, its segments and whether it was closed. `figure` turns it into the points of a GDI record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Figure {
    pub start: [i32; 2],
    pub segs: Vec<Seg>,
    pub closed: bool,
}

impl Figure {
    /// Whether every segment is a line.
    pub(crate) fn line_only(&self) -> bool {
        self.segs.iter().all(|s| matches!(s, Seg::Line(_)))
    }

    /// The points of the figure as a line-only GDI record: its start, then each line's end, and no repeated start on a closed figure.
    pub(crate) fn line_points(&self) -> Vec<[i32; 2]> {
        let mut pts = Vec::with_capacity(self.segs.len().saturating_add(1));
        pts.push(self.start);
        pts.extend(self.segs.iter().filter_map(|s| if let Seg::Line(p) = s { Some(*p) } else { None }));
        if self.closed && pts.len() > 1 && pts.last() == Some(&self.start) {
            pts.pop();
        }
        pts
    }

    /// The points of the figure as a `POLYBEZIER` record, lines raised to cubics and a closed figure joined back to its start: its first
    /// point, then three points to each curve.
    pub(crate) fn bezier_points(&self) -> Vec<[i32; 2]> {
        let mut pts = Vec::with_capacity(self.segs.len().saturating_mul(3).saturating_add(4));
        pts.push(self.start);
        let mut cur = self.start;
        for seg in &self.segs {
            match *seg {
                Seg::Line(p) => {
                    pts.push(third(cur, p, 1.0 / 3.0));
                    pts.push(third(cur, p, 2.0 / 3.0));
                    pts.push(p);
                    cur = p;
                }
                Seg::Cubic(a, b, p) => {
                    pts.extend_from_slice(&[a, b, p]);
                    cur = p;
                }
            }
        }
        if self.closed && cur != self.start {
            let s = self.start;
            pts.push(third(cur, s, 1.0 / 3.0));
            pts.push(third(cur, s, 2.0 / 3.0));
            pts.push(s);
        }
        pts
    }
}

/// A point a `t` of the way from `a` to `b`, rounded to a whole twip.
#[expect(clippy::cast_possible_truncation, reason = "a point a third of the way between two i32 points stays within i32")]
fn third(a: [i32; 2], b: [i32; 2], t: f64) -> [i32; 2] {
    let at = |i: usize| (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * t).round() as i32;
    [at(0), at(1)]
}
