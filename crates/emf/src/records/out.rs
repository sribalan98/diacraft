//! The bytes written so far, and what they may still grow to.

use crate::Refusal;
use crate::limits::{MAX_POINTS, MAX_RECORDS, READER_POINTS, READER_RECORDS, READER_WORK};
use crate::num::padded;
use crate::records::Rec;

/// The bytes written so far, and what they may still grow to.
pub(crate) struct Out {
    pub(super) bytes: Vec<u8>,
    pub(super) records: u32,
    pub(super) points: u64,
    /// What the reader will spend on what is written so far (`READER_POINTS`, `READER_WORK`).
    pub(super) reader_points: u64,
    pub(super) reader_work: u64,
    /// The EMF+ half of a Dual file: whether the file is Dual, whether a GetDC section is open, the points a player of EMF+ reads, and what the
    /// reader spends on that half (its points, its work, and its records, EMF and EMF+ together).
    pub(super) dual: bool,
    pub(crate) section: bool,
    pub(super) plus_points: u64,
    pub(super) plus_reader_points: u64,
    pub(super) plus_reader_work: u64,
    pub(super) reader_records: u64,
    pub(super) cap: usize,
    /// The first cap passed: from then on nothing more is written, and the file is refused.
    pub(crate) refused: Option<Refusal>,
}

impl Out {
    pub(crate) fn new(cap: usize) -> Out {
        Out {
            bytes: Vec::new(),
            records: 0,
            points: 0,
            reader_points: 0,
            reader_work: 0,
            dual: false,
            section: false,
            plus_points: 0,
            plus_reader_points: 0,
            plus_reader_work: 0,
            reader_records: 0,
            cap,
            refused: None,
        }
    }

    /// The bytes of an EMF+ Dual file: held to the second count as well.
    pub(crate) fn new_dual(cap: usize) -> Out {
        Out { dual: true, ..Out::new(cap) }
    }

    pub(crate) fn len(&self) -> usize {
        self.bytes.len()
    }

    pub(crate) fn records(&self) -> u32 {
        self.records
    }

    pub(crate) fn ok(&self) -> bool {
        self.refused.is_none()
    }

    /// Notes the first cap passed.
    pub(crate) fn refuse(&mut self, why: Refusal) {
        self.refused.get_or_insert(why);
    }

    /// Charges `n` points, or refuses the file if they pass [`MAX_POINTS`]. In a GetDC section they count toward the EMF+ half too.
    pub(crate) fn charge_points(&mut self, n: u64) -> bool {
        if !self.ok() {
            return false;
        }
        match self.points.checked_add(n) {
            Some(total) if total <= MAX_POINTS => self.points = total,
            _ => {
                self.refuse(Refusal::Points);
                return false;
            }
        }
        if self.dual && self.section { self.charge_plus_points(n) } else { true }
    }

    /// Charges `n` points of an EMF+ path object (or of a GDI record in a GetDC section) to the second count, or refuses the
    /// file past [`MAX_POINTS`], in the words of the points cap.
    pub(crate) fn charge_plus_points(&mut self, n: u64) -> bool {
        if !self.ok() {
            return false;
        }
        match self.plus_points.checked_add(n) {
            Some(total) if total <= MAX_POINTS => {
                self.plus_points = total;
                true
            }
            _ => {
                self.refuse(Refusal::Points);
                false
            }
        }
    }

    /// Charges what the reader spends on the EMF+ half, `points` and `work`, or refuses the file past the reader's caps.
    pub(crate) fn charge_plus_reader(&mut self, points: u64, work: u64) -> bool {
        if !self.ok() {
            return false;
        }
        match (self.plus_reader_points.checked_add(points), self.plus_reader_work.checked_add(work)) {
            (Some(p), Some(w)) if p <= READER_POINTS && w <= READER_WORK => {
                (self.plus_reader_points, self.plus_reader_work) = (p, w);
                true
            }
            _ => {
                self.refuse(Refusal::Reader);
                false
            }
        }
    }

    /// Charges one EMF+ record of `size` bytes: the reader counts it among its records and works through its words.
    pub(crate) fn charge_plus_record(&mut self, size: usize) -> bool {
        if !self.ok() {
            return false;
        }
        match self.reader_records.checked_add(1) {
            Some(n) if n <= READER_RECORDS => self.reader_records = n,
            _ => {
                self.refuse(Refusal::Reader);
                return false;
            }
        }
        self.charge_plus_reader(0, (size / 4) as u64 + 1)
    }

    /// Charges what the reader will spend, `points` and `work`, or refuses the file if it passes the reader's caps. In a GetDC section a
    /// reader of the EMF+ half spends them too.
    pub(crate) fn charge_reader(&mut self, points: u64, work: u64) -> bool {
        if !self.ok() {
            return false;
        }
        match (self.reader_points.checked_add(points), self.reader_work.checked_add(work)) {
            (Some(p), Some(w)) if p <= READER_POINTS && w <= READER_WORK => (self.reader_points, self.reader_work) = (p, w),
            _ => {
                self.refuse(Refusal::Reader);
                return false;
            }
        }
        if self.dual && self.section { self.charge_plus_reader(points, work) } else { true }
    }

    /// The points still to be charged.
    pub(crate) fn points_left(&self) -> u64 {
        MAX_POINTS.saturating_sub(self.points)
    }

    /// The points still to be charged to the EMF+ half's count.
    pub(crate) fn plus_points_left(&self) -> u64 {
        MAX_POINTS.saturating_sub(self.plus_points)
    }

    /// Starts a record of type `ty` whose fields take `fields` bytes after its type and size, or `None` (and the file refused) when it would
    /// pass a cap. The record is padded to whole words.
    pub(crate) fn rec(&mut self, ty: u32, fields: usize) -> Option<Rec<'_>> {
        if !self.ok() {
            return None;
        }
        let Some(size) = fields.checked_add(8).and_then(padded) else {
            self.refuse(Refusal::Bytes(self.cap));
            return None;
        };
        if self.records >= MAX_RECORDS {
            self.refuse(Refusal::Records);
            return None;
        }
        // The reader works through every word of every record, whichever half it plays.
        if !self.charge_reader(0, (size / 4) as u64 + 1) {
            return None;
        }
        if self.dual {
            let words = (size / 4) as u64 + 1;
            if !self.section && !self.charge_plus_reader(0, words) {
                return None;
            }
            match self.reader_records.checked_add(1) {
                Some(n) if n <= READER_RECORDS => self.reader_records = n,
                _ => {
                    self.refuse(Refusal::Reader);
                    return None;
                }
            }
        }
        let Some(end) = self.bytes.len().checked_add(size).filter(|end| *end <= self.cap) else {
            self.refuse(Refusal::Bytes(self.cap));
            return None;
        };
        // Grow by doubling, but never past the cap: the writer's memory stays below it.
        if end > self.bytes.capacity() {
            let want = end.max(self.bytes.capacity().saturating_mul(2)).min(self.cap).max(end);
            self.bytes.reserve_exact(want.saturating_sub(self.bytes.len()));
        }
        self.records += 1;
        self.bytes.extend_from_slice(&ty.to_le_bytes());
        // `padded` keeps the size within a `u32`.
        self.bytes.extend_from_slice(&u32::try_from(size).unwrap_or(u32::MAX).to_le_bytes());
        Some(Rec { bytes: &mut self.bytes, end })
    }

    /// A record of plain 32-bit fields.
    pub(crate) fn simple(&mut self, ty: u32, fields: &[u32]) {
        if let Some(mut r) = self.rec(ty, fields.len().saturating_mul(4)) {
            for f in fields {
                r.u32(*f);
            }
        }
    }

    /// Overwrites the `u32` at `at` (a header field), if it is there.
    pub(crate) fn patch(&mut self, at: usize, v: u32) {
        if let Some(slot) = at.checked_add(4).and_then(|end| self.bytes.get_mut(at..end)) {
            slot.copy_from_slice(&v.to_le_bytes());
        }
    }

    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/records/out/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/emf/src/records/out/kani_k10.rs"]
mod kani_k10;
