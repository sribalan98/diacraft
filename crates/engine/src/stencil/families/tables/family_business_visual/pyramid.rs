//! Our own drawing of Pyramid Shapes (M18): triangles, cones and funnels cut into bands a person writes in, with caption
//! boxes beside them where the spec names them. A caption's placeholder sentence is not copied.

use super::build::Figure;
use super::kit::{filled, label_handle, oval, part, poly, rect, tidy, tint, unpainted};
use super::spec::Extra;
use crate::stencil::family_general::figure::{Facts, Member};

const BANDS: [&str; 5] = ["Band 1", "Band 2", "Band 3", "Band 4", "Band 5"];
const CAPTIONS: [&str; 5] = ["Caption 1", "Caption 2", "Caption 3", "Caption 4", "Caption 5"];

/// Band `k` (0 at the bottom) of five of a triangle over the shares `left` to `right` of the box, with a gap between bands; upside down where `inverted`.
fn band(k: usize, left: f64, right: f64, inverted: bool, gap: f64) -> Member {
    #[expect(clippy::cast_precision_loss, reason = "five bands")]
    let (y0, y1) = (k as f64 / 5.0, (k as f64 + 1.0) / 5.0 - gap);
    let half = (right - left) / 2.0;
    let middle = left + half;
    // The triangle's half width at a height share `y`: the whole at the base, none at the apex.
    let at = |y: f64| if inverted { half * y } else { half * (1.0 - y) };
    let (b0, b1) = (at(y0), at(y1));
    let frame = (tidy(middle - b0.max(b1)), tidy(y0), tidy(middle + b0.max(b1)), tidy(y1));
    let width = 2.0 * b0.max(b1);
    let share = |b: f64| tidy(0.5 - b / width.max(1e-9));
    let outline = vec![poly(&[(share(b0), 0.0), (1.0 - share(b0), 0.0), (1.0 - share(b1), 1.0), (share(b1), 1.0)])];
    label_handle(filled(part(BANDS[k], frame, outline), &tint(k + 1, 40)))
}

/// A caption box beside band `k`.
fn caption(k: usize, left: f64, right: f64) -> Member {
    #[expect(clippy::cast_precision_loss, reason = "five bands")]
    let (y0, y1) = (k as f64 / 5.0 + 0.02, (k as f64 + 1.0) / 5.0 - 0.02);
    part(CAPTIONS[k], (left, tidy(y0), right, tidy(y1)), vec![rect(0.0, 0.0, 1.0, 1.0)])
}

pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    let id = facts.id;
    match id {
        "pyramid.basic-pyramid" | "pyramid.inverted-pyramid" => {
            for k in 0..5 {
                fig.pen.member(band(k, 0.0, 1.0, id == "pyramid.inverted-pyramid", 0.012));
            }
        }
        "pyramid.basic-pyramid-with-caption"
        | "pyramid.inverted-pyramid-with-caption"
        | "pyramid.stepped-pyramid"
        | "pyramid.pyramid-with-labels" => {
            let inverted = id == "pyramid.inverted-pyramid-with-caption";
            for k in 0..5 {
                fig.pen.member(band(k, 0.0, 0.74, inverted, if id == "pyramid.stepped-pyramid" { 0.0 } else { 0.012 }));
                fig.pen.member(caption(k, 0.78, 1.0));
            }
        }
        "pyramid.layered-pyramid" => {
            fig.pen.member(part(
                "Base",
                (0.0, 0.0, 1.0, 0.01),
                vec![crate::stencil::family_business_visual::kit::polyline(&[(0.0, 0.0), (1.0, 0.0)])],
            ));
            for (k, (half, high)) in [(0.5, 1.0), (0.4, 0.82), (0.3, 0.66), (0.2, 0.5), (0.1, 0.34)].into_iter().enumerate() {
                let frame = (tidy(0.5 - half), 0.0, tidy(0.5 + half), high);
                fig.pen.member(filled(part(BANDS[k], frame, vec![poly(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)])]), &tint(k + 1, 40)));
            }
        }
        "pyramid.inverted-cone" | "pyramid.funnel" => {
            let funnel = id == "pyramid.funnel";
            let right = if funnel { 0.74 } else { 1.0 };
            for (k, name) in BANDS.into_iter().enumerate() {
                // A band with curved top and bottom edges: the ellipse of its top over it.
                #[expect(clippy::cast_precision_loss, reason = "five bands")]
                let (y0, y1) = (0.08 + k as f64 * 0.18, 0.08 + (k as f64 + 1.0) * 0.18);
                let half = |y: f64| right / 2.0 * (0.15 + 0.85 * y);
                let (b0, b1) = (half(y0), half(y1));
                let m = right / 2.0;
                let frame = (tidy(m - b1), tidy(y0), tidy(m + b1), tidy(y1));
                let w = 2.0 * b1;
                let s = tidy(0.5 - b0 / w);
                let shape = vec![poly(&[(s, 0.0), (1.0 - s, 0.0), (1.0, 1.0), (0.0, 1.0)]), oval(0.0, 0.9, 1.0, 1.0)];
                fig.pen.member(filled(part(name, frame, shape), &tint(k + 1, 40)));
                if funnel {
                    fig.pen.member(caption(k, 0.78, 1.0));
                }
            }
            if funnel {
                fig.pen.member(filled(part("Spout", (0.33, 0.0, 0.41, 0.08), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(6, 40)));
            }
        }
        "pyramid.custom-pyramid" => {
            fig.pen.path(poly(&[(0.0, 0.0), (1.0, 0.0), (0.9, 1.0), (0.1, 1.0)]));
        }
        "pyramid.custom-inverted-cone" => {
            fig.pen
                .member(filled(part("Band", (0.0, 0.0, 1.0, 0.82), vec![poly(&[(0.08, 0.0), (0.92, 0.0), (1.0, 1.0), (0.0, 1.0)])]), &tint(1, 40)));
            fig.pen.member(filled(part("Rim", (0.0, 0.7, 1.0, 1.0), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(1, 20)));
        }
        _ => fig.pen.member(part("Band", (0.0, 0.0, 1.0, 1.0), vec![unpainted()])),
    }
}
