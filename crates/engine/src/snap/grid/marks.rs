//! Lines on one axis: at `origin + n * pitch` for whole `n`, in paper inches.

/// Lines on one axis: at `origin + n * pitch` for whole `n`, in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    /// The distance between two lines, in paper inches: more than 0 and finite.
    pub pitch: f64,
    /// Where a line falls, in paper inches.
    pub origin: f64,
}

impl Marks {
    /// Lines `pitch` drawing inches apart through `origin` drawing inches, in paper inches; `None` for numbers that make no line.
    pub(super) fn new(pitch: f64, origin: f64, k: f64) -> Option<Marks> {
        let ok = |n: f64| n.is_finite();
        if !(ok(pitch) && ok(origin) && ok(k) && pitch > 0.0 && k > 0.0) {
            return None;
        }
        let marks = Marks { pitch: pitch / k, origin: origin / k };
        (marks.pitch.is_finite() && marks.pitch > 0.0 && marks.origin.is_finite()).then_some(marks)
    }

    /// The line nearest `v`, if there is a finite one.
    pub fn nearest(&self, v: f64) -> Option<f64> {
        if !v.is_finite() {
            return None;
        }
        let n = ((v - self.origin) / self.pitch).round();
        if !n.is_finite() || n.abs() > 1.0e12 {
            return None;
        }
        let line = self.origin + n * self.pitch;
        line.is_finite().then_some(line)
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/snap/grid/marks/kani_proofs.rs"]
mod kani_proofs;
