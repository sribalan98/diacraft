use super::Bx;
use crate::stencil::family_general::figure::Path;

/// A chart of bars of the given heights (shares of the box).
#[expect(clippy::cast_precision_loss, reason = "a wireframe histogram has at most four bars, exact in f64")]
pub(in crate::stencil) fn bar_chart(b: Bx, heights: &[f64]) -> Vec<Path> {
    let n = heights.len().max(1) as f64;
    let mut out: Vec<Path> = heights
        .iter()
        .enumerate()
        .map(|(k, hgt)| {
            let x = (k as f64 + 0.2) / n;
            b.rect(x, 0.05, x + 0.6 / n, 0.05 + hgt * 0.9)
        })
        .collect();
    out.push(b.line(&[(0.0, 0.05), (1.0, 0.05)]));
    out
}
