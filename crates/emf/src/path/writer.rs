//! Writes the figures of a path, a run at a time.

use crate::limits::{MAX_CURVE_POINTS, MAX_LINE_POINTS};
use crate::path::Step;
use crate::records::{Out, ty};

/// Writes the figures of a path, a run at a time.
pub(super) struct Writer<'a> {
    pub(super) out: &'a mut Out,
    pub(super) cur: [i32; 2],
    pub(super) curves: bool,
    pub(super) run: Vec<[i32; 2]>,
}

impl Writer<'_> {
    pub(super) fn flush(&mut self) {
        let Some(last) = self.run.last().copied() else {
            return;
        };
        let (mut l, mut t, mut r, mut b) = (self.cur[0], self.cur[1], self.cur[0], self.cur[1]);
        for p in &self.run {
            (l, t, r, b) = (l.min(p[0]), t.min(p[1]), r.max(p[0]), b.max(p[1]));
        }
        let kind = if self.curves { ty::POLYBEZIERTO } else { ty::POLYLINETO };
        let n = self.run.len();
        // The reader keeps the record's points, and one more, as it adds them to the path, and reads each.
        if !self.out.charge_reader(n as u64 + 1, n as u64) {
            self.run.clear();
            return;
        }
        if let Some(mut rec) = self.out.rec(kind, 20usize.saturating_add(n.saturating_mul(8))) {
            rec.i32(l).i32(t).i32(r).i32(b).u32(u32::try_from(n).unwrap_or(u32::MAX));
            for p in &self.run {
                rec.i32(p[0]).i32(p[1]);
            }
        }
        self.cur = last;
        self.run.clear();
    }

    pub(super) fn step(&mut self, s: Step) {
        match s {
            Step::Start(p) => {
                self.flush();
                if let Some(mut rec) = self.out.rec(ty::MOVETOEX, 8) {
                    rec.i32(p[0]).i32(p[1]);
                }
                self.cur = p;
            }
            Step::Line(p) => {
                if self.curves {
                    self.flush();
                    self.curves = false;
                }
                self.run.push(p);
                if self.run.len() >= MAX_LINE_POINTS {
                    self.flush();
                }
            }
            Step::Cubic(a, b, p) => {
                if !self.curves {
                    self.flush();
                    self.curves = true;
                }
                self.run.extend_from_slice(&[a, b, p]);
                if self.run.len() >= MAX_CURVE_POINTS {
                    self.flush();
                }
            }
            Step::Close => {
                self.flush();
                self.out.simple(ty::CLOSEFIGURE, &[]);
            }
        }
    }
}
