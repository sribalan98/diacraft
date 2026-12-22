//! Builders for the hand-made snap results, cases and empty pages of the classification tests.

use super::*;

pub(super) fn hit(target: Target, axis: Option<Axis>, line: f64, anchor: Anchor, shape: Option<u32>) -> Hit {
    Hit { target, axis, normal: None, line, at: None, anchor, shape, point: None, span: None, gap: None, extension: None }
}

pub(super) fn result(dx: f64, dy: f64, hits: Vec<Hit>) -> Snapped {
    Snapped { dx, dy, hits, ..Snapped::default() }
}

pub(super) fn case_of_subject(doc: Document, subject: Subject, own: Vec<P>, zoom: f64) -> Case {
    Case { doc, subject, using: Use::Place, moving: Vec::new(), own, settings: SnapSettings { strength: calibrated(), ..SnapSettings::none() }, zoom }
}

pub(super) fn page_of_nothing() -> Document {
    boxes_page(&[])
}
