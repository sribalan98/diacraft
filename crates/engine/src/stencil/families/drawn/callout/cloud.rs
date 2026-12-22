use super::{G, Look, arc, hf, mv, reference, wf};
use crate::stencil::Units;
use crate::stencil::maths::SameMaths;

/// The outline of a cloud: bumps of one length along an ellipse (the box's aspect is the made size's), each an arc through a point pushed out from the middle, as shares of the box.
#[expect(clippy::cast_precision_loss, reason = "the ellipse is sampled SAMPLES (720) times and split into BUMPS (14), both exact in f64")]
pub(super) fn cloud_rows() -> Vec<G> {
    const BUMPS: usize = 14;
    const SAMPLES: usize = 720;
    let (cx, cy, rx, ry, push) = (0.5_f64, 0.5_f64, 0.43_f64, 0.36_f64, 1.12_f64);
    let made = reference::of(Look::Cloud, Units::Metric).size;
    let aspect = made.0 / made.1;
    // The ellipse in the box's own proportions, walked by its parameter, with the length so far: the vertices are the places where that length is a whole number of bumps.
    let point = |t: f64| (rx * aspect * t.same_cos(), ry * t.same_sin());
    let mut length = vec![0.0_f64];
    let mut last = point(0.0);
    for i in 1..=SAMPLES {
        let at = point(std::f64::consts::TAU * i as f64 / SAMPLES as f64);
        let before = length.last().copied().unwrap_or(0.0);
        length.push(before + ((at.0 - last.0).powi(2) + (at.1 - last.1).powi(2)).sqrt());
        last = at;
    }
    let whole = length.last().copied().unwrap_or(1.0);
    // The parameter at `share` of the way round.
    let param_at = |share: f64| -> f64 {
        let want = whole * share;
        let i = length.partition_point(|l| *l < want).min(SAMPLES);
        std::f64::consts::TAU * i as f64 / SAMPLES as f64
    };
    let at = |share: f64, scale: f64| -> (String, String) {
        let t = param_at(share);
        (wf(cx + rx * scale * t.same_cos()), hf(cy + ry * scale * t.same_sin()))
    };
    let first = at(0.0, 1.0);
    let mut rows = vec![mv(first.0, first.1)];
    for k in 0..BUMPS {
        let (to_share, via_share) = ((k + 1) as f64 / BUMPS as f64, (k as f64 + 0.5) / BUMPS as f64);
        let (to, via) = (at(to_share, 1.0), at(via_share, push));
        rows.push(arc(to.0, to.1, via.0, via.1));
    }
    rows
}
