//! The phases of the graphic properties' cells: fill, line and shadow.

use super::super::styles::{Kind, P};
use super::super::typed::Typed;
use super::{Base, Out, Own, View, dash_pattern, draws_ground, fill_pattern, line_end};
use crate::read::Reader;
use crate::read::values::cells;

/// The fill cells.
pub(super) fn fill_cells(r: &mut Reader, view: &View<'_>, own: Own<'_>, out: &mut Out) {
    let g = Kind::Graphic;
    let o = |p: P| own(g, p);
    if o(P::Fill) || o(P::FillGradientName) || o(P::FillHatchSolid) {
        fill_pattern(r, view, out);
    }
    if o(P::FillColor)
        && let Some(c) = view.colour(r, g, P::FillColor)
    {
        out.direct.push(("FillForegnd", cells::text(&c)));
    }
    if o(P::Opacity)
        && let Some(p) = view.percent(r, g, P::Opacity)
    {
        // To nine places, as a share is written: 1 - 0.55 is 0.44999999999999996, which is no share a person set.
        let trans = cells::round9((1.0 - p / 100.0).clamp(0.0, 1.0));
        out.direct.push(("FillForegndTrans", cells::plain(trans)));
        // One opacity says the marks' share, and the ground's too only where the fill draws a ground, a hatch over its colour: a solid, an empty and a
        // gradient fill have no ground to give it to, so the style's own `FillBkgndTrans` stands.
        if draws_ground(r, view) {
            out.direct.push(("FillBkgndTrans", cells::plain(trans)));
        }
    }
}

/// The line cells.
pub(super) fn line_cells(r: &mut Reader, view: &View<'_>, own: Own<'_>, base: &Base, out: &mut Out) {
    let g = Kind::Graphic;
    let o = |p: P| own(g, p);
    if o(P::Stroke) || o(P::StrokeDash) {
        match view.value(r, g, P::Stroke) {
            Some("none") => out.direct.push(("LinePattern", cells::plain(0.0))),
            Some("solid") => out.direct.push(("LinePattern", cells::plain(1.0))),
            Some("dash") => {
                let pattern = dash_pattern(r, view, base);
                out.direct.push(("LinePattern", cells::plain(f64::from(pattern))));
            }
            Some(_) => r.keep("property_value"),
            None => {}
        }
    }
    if o(P::StrokeWidth)
        && let Some(w) = view.length(r, g, P::StrokeWidth)
    {
        r.saw_px(w);
        out.direct.push(("LineWeight", cells::length(w.inches.max(0.0), w.unit.word())));
    }
    if o(P::StrokeColor)
        && let Some(c) = view.colour(r, g, P::StrokeColor)
    {
        out.direct.push(("LineColor", cells::text(&c)));
    }
    if o(P::StrokeOpacity)
        && let Some((typed, _)) = view.typed(r, g, P::StrokeOpacity)
    {
        let opacity = if let Typed::Share(share) = typed { *share } else { None };
        match opacity {
            Some(op) => {
                let trans = ((1.0 - op).clamp(0.0, 1.0) / 0.005).round() * 0.005;
                out.direct.push(("LineColorTrans", cells::plain(cells::round9(trans))));
            }
            None => r.keep("property_value"),
        }
    }
    if o(P::StrokeLinecap)
        && let Some(text) = view.value(r, g, P::StrokeLinecap)
    {
        match super::cap_of(text) {
            Some(cap) => out.direct.push(("LineCap", cells::plain(f64::from(cap)))),
            None => r.keep("property_value"),
        }
    }
    for (end, width, arrow, size) in
        [(P::MarkerStart, P::MarkerStartWidth, "BeginArrow", "BeginArrowSize"), (P::MarkerEnd, P::MarkerEndWidth, "EndArrow", "EndArrowSize")]
    {
        if o(end) || o(width) {
            line_end(r, view, base, (end, width), (arrow, size), out);
        }
    }
}

/// The shadow cells.
pub(super) fn shadow_cells(r: &mut Reader, view: &View<'_>, own: Own<'_>, out: &mut Out) {
    let g = Kind::Graphic;
    let o = |p: P| own(g, p);
    if o(P::Shadow) {
        match view.value(r, g, P::Shadow) {
            Some("visible") => {
                out.direct.push(("ShdwPattern", cells::plain(1.0)));
                out.direct.push(("ShapeShdwType", cells::plain(1.0)));
            }
            Some("hidden") => out.direct.push(("ShdwPattern", cells::plain(0.0))),
            Some(_) => r.keep("property_value"),
            None => {}
        }
    }
    if o(P::ShadowColor)
        && let Some(c) = view.colour(r, g, P::ShadowColor)
    {
        out.direct.push(("ShdwForegnd", cells::text(&c)));
    }
    if o(P::ShadowOpacity)
        && let Some(p) = view.percent(r, g, P::ShadowOpacity)
    {
        out.direct.push(("ShdwForegndTrans", cells::plain(cells::round9((1.0 - p / 100.0).clamp(0.0, 1.0)))));
    }
    if o(P::ShadowOffsetX)
        && let Some(l) = view.length(r, g, P::ShadowOffsetX)
    {
        out.direct.push(("ShapeShdwOffsetX", cells::length(l.inches, l.unit.word())));
    }
    if o(P::ShadowOffsetY)
        && let Some(l) = view.length(r, g, P::ShadowOffsetY)
    {
        // ODF's y runs down the page and the cell's up.
        out.direct.push(("ShapeShdwOffsetY", cells::length(-l.inches, l.unit.word())));
    }
}
