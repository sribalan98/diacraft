use super::*;

pub(super) fn pt(x: f64, y: f64) -> Pt {
    Pt { x, y }
}

pub(super) fn near(a: Pt, b: Pt) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
}
