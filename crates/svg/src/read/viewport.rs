//! Viewports: the `viewBox` and `preserveAspectRatio` of a drawing, and the clip paths that change nothing.

use std::collections::HashMap;
use std::str::FromStr as _;

use diacraft_container::xml::El;
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _};
use svgtypes::{Align, AspectRatio, ViewBox};

use super::error::ReadError;
use super::geometry;
use super::scene::Item;
use super::tidy;
use super::values::{Measure, bounded, length, share, transform};

/// A viewport in the user units of what holds it.
#[derive(Clone, Copy)]
pub(super) struct Viewport {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// How what is inside a viewport is mapped into it.
pub(super) struct Mapped {
    /// From the inside's user units to the holder's.
    pub map: Affine,
    /// The size percentages inside are of.
    pub size: (f64, f64),
}

impl Viewport {
    pub(super) fn rect(self) -> Rect {
        Rect::new(self.x, self.y, self.x + self.width, self.y + self.height)
    }
}

/// The `viewBox` of `el`, if it has one.
pub(super) fn view_box(el: &El) -> Result<Option<ViewBox>, ReadError> {
    let bad = ReadError::Malformed { element: "svg", what: "an unreadable view box" };
    let Some(text) = el.attr("viewBox") else { return Ok(None) };
    let b = ViewBox::from_str(text.trim()).map_err(|_| bad.clone())?;
    if [b.x, b.y, b.w, b.h].into_iter().all(|n| bounded(n).is_some()) { Ok(Some(b)) } else { Err(bad) }
}

/// The map of `el`'s `viewBox` and `preserveAspectRatio` into `area`.
pub(super) fn map(el: &El, area: Viewport) -> Result<Mapped, ReadError> {
    let Some(b) = view_box(el)? else {
        return Ok(Mapped { map: Affine::translate((area.x, area.y)), size: (area.width, area.height) });
    };
    let aspect = match el.attr("preserveAspectRatio") {
        Some(text) => AspectRatio::from_str(text.trim()).map_err(|_| ReadError::Malformed { element: "svg", what: "an unreadable aspect ratio" })?,
        None => AspectRatio { defer: false, align: Align::XMidYMid, slice: false },
    };
    let (mut sx, mut sy) = (area.width / b.w, area.height / b.h);
    if aspect.align != Align::None {
        let s = if aspect.slice { sx.max(sy) } else { sx.min(sy) };
        (sx, sy) = (s, s);
    }
    // Where the box goes in the room it leaves over: 0 at the start, a half in the middle, 1 at the end.
    let (ax, ay) = match aspect.align {
        Align::None | Align::XMinYMin => (0.0, 0.0),
        Align::XMidYMin => (0.5, 0.0),
        Align::XMaxYMin => (1.0, 0.0),
        Align::XMinYMid => (0.0, 0.5),
        Align::XMidYMid => (0.5, 0.5),
        Align::XMaxYMid => (1.0, 0.5),
        Align::XMinYMax => (0.0, 1.0),
        Align::XMidYMax => (0.5, 1.0),
        Align::XMaxYMax => (1.0, 1.0),
    };
    let tx = area.x - b.x * sx + (area.width - b.w * sx) * ax;
    let ty = area.y - b.y * sy + (area.height - b.h * sy) * ay;
    Ok(Mapped { map: Affine::new([sx, 0.0, 0.0, sy, tx, ty]), size: (b.w, b.h) })
}

/// The id a `url(#id)` names.
fn named(value: &str) -> Option<&str> {
    let inside = value.trim().strip_prefix("url(")?.strip_suffix(')')?.trim();
    inside.trim_matches(|c| c == '"' || c == '\'').trim().strip_prefix('#')
}

/// The reference point a `symbol`'s `refX` and `refY` name, in its own units after its `viewBox` and `preserveAspectRatio` (SVG 2, "The
/// symbol element"): `None` in a dimension whose attribute is absent. `fallback` is the size the shares are of when there is no view box.
pub(super) fn reference(el: &El, fallback: (f64, f64), font_size: f64) -> Result<(Option<f64>, Option<f64>), ReadError> {
    let view = view_box(el)?;
    let (width, height) = view.map_or(fallback, |b| (b.w, b.h));
    let read = |name: &str, keywords: [(&str, f64); 3], share_of: f64| -> Result<Option<f64>, ReadError> {
        let Some(text) = el.attr(name) else { return Ok(None) };
        let text = text.trim();
        if let Some((_, share)) = keywords.iter().find(|(keyword, _)| *keyword == text) {
            return Ok(Some(share_of * share));
        }
        length(text, Measure { percent_of: share_of, font_size })
            .map(Some)
            .ok_or(ReadError::Malformed { element: "use", what: "an unreadable reference point" })
    };
    let x = read("refX", [("left", 0.0), ("center", 0.5), ("right", 1.0)], width)?;
    let y = read("refY", [("top", 0.0), ("center", 0.5), ("bottom", 1.0)], height)?;
    Ok((x, y))
}

/// The one element that could be a clip path's shape: `None` when it holds none, or more than one.
pub(super) fn clip_child(clip: &El) -> Option<&El> {
    let mut shapes = clip.elements().filter(|c| !matches!(c.local(), "title" | "desc"));
    let (only, more) = (shapes.next()?, shapes.next());
    more.is_none().then_some(only)
}

/// The box of `path` when it is that box itself: four of its corners, one after another along its sides, closed or not (a clip is filled, so an
/// open figure closes). A bow tie through the corners has a side that runs across the box.
fn rectangle(path: &BezPath) -> Option<Rect> {
    let elements = path.elements();
    let mut points = Vec::new();
    for (i, el) in elements.iter().enumerate() {
        match el {
            PathEl::MoveTo(p) if i == 0 => points.push(*p),
            PathEl::LineTo(p) if i == points.len() => points.push(*p),
            PathEl::ClosePath if i + 1 == elements.len() => {}
            _ => return None,
        }
    }
    if points.len() == 5 && points.first() == points.last() {
        points.pop();
    }
    if points.len() != 4 {
        return None;
    }
    let b = path.bounding_box();
    // Four different corners of the box, each side along an axis: the box's own outline, and nothing else.
    let corners = points.iter().enumerate().all(|(i, p)| {
        let corner = (p.x == b.x0 || p.x == b.x1) && (p.y == b.y0 || p.y == b.y1);
        corner && points.get(..i).is_some_and(|before| !before.contains(p))
    });
    let sides = points.iter().zip(points.iter().cycle().skip(1)).all(|(a, z)| a.x == z.x || a.y == z.y);
    (corners && sides).then_some(b)
}

/// The box of the one rectangle a clip path holds, in its own units, and whether the units are the clipped box's.
fn clip_rect(clip: &El) -> Option<(Rect, Affine, bool)> {
    let only = clip_child(clip)?;
    if only.attr("rx").is_some() || only.attr("ry").is_some() || only.attr("clip-path").is_some() {
        return None;
    }
    let own = |el: &El| el.attr("transform").map_or(Some(Affine::IDENTITY), transform);
    let map = own(clip)? * own(only)?;
    let boxed = clip.attr("clipPathUnits") == Some("objectBoundingBox");
    let rect = match only.local() {
        "rect" => {
            let get = |name: &str| match only.attr(name) {
                None => Some(0.0),
                Some(v) => {
                    let m = Measure { percent_of: 0.0, font_size: 0.0 };
                    if boxed {
                        share(v)
                    } else if v.contains('%') {
                        None
                    } else {
                        length(v, m)
                    }
                }
            };
            let (x, y) = (get("x")?, get("y")?);
            let (width, height) = (get("width")?, get("height")?);
            // A negative size is an error and a size of zero draws nothing: either way the clip path keeps nothing.
            if !(width > 0.0 && height > 0.0) {
                return None;
            }
            Rect::new(x, y, x + width, y + height)
        }
        "path" => {
            // The reader's own path data, which bounds the curves an arc may make.
            rectangle(&geometry::path_data(only.attr("d").filter(|d| d.len() < 512)?, 0.1, &mut geometry::Segments::new(64)).ok()?)?
        }
        _ => return None,
    };
    Some((rect, map, boxed))
}

/// Whether `value` names something in this drawing that is no clip path, or nothing: such a `clip-path` clips nothing (CSS Masking 1).
pub(super) fn names_no_clip_path(ids: &HashMap<&str, &El>, value: &str) -> bool {
    named(value).is_some_and(|id| ids.get(id).is_none_or(|target| target.local() != "clipPath"))
}

/// The clip path `value` names.
pub(super) fn clip_path<'t>(ids: &HashMap<&'t str, &'t El>, value: &str) -> Option<&'t El> {
    named(value).and_then(|id| ids.get(id)).copied().filter(|c| c.local() == "clipPath")
}

/// Whether every corner of the unit square is in `rect` turned by `own`, so that it holds the whole square.
fn covers_unit_square(rect: Rect, own: Affine) -> bool {
    let det = own.determinant();
    if !(det.is_finite() && det.abs() > 1.0e-12) {
        return false;
    }
    let back = own.inverse();
    let room = rect.abs().inflate(1.0e-9, 1.0e-9);
    [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].into_iter().all(|(x, y)| {
        let p = back * Point::new(x, y);
        p.x >= room.x0 && p.x <= room.x1 && p.y >= room.y0 && p.y <= room.y1
    })
}

/// Whether `rect`, put in viewport pixels by `to_px`, stays upright and reaches round `painted`.
fn holds_painted(to_px: Affine, rect: Rect, painted: Rect) -> bool {
    let c = to_px.as_coeffs();
    // Upright: no turn or skew, or a quarter turn.
    let upright = (c[1].abs() < 1.0e-9 && c[2].abs() < 1.0e-9) || (c[0].abs() < 1.0e-9 && c[3].abs() < 1.0e-9);
    upright && tidy::holds(to_px.transform_rect_bbox(rect).inflate(0.5, 0.5), painted)
}

/// Whether the clip path `clip`, of an element whose map to viewport pixels is `map`, holds all of `drawn`, so that it changes nothing: a clip path
/// of one rectangle that reaches round all that is painted, whose box is `all`.
pub(super) fn clip_changes_nothing(clip: &El, map: Affine, drawn: &[Item], all: Option<Rect>) -> bool {
    let Some(all) = all else { return true };
    let Some((rect, own, boxed)) = clip_rect(clip) else { return false };
    if !boxed {
        return holds_painted(map * own, rect, all);
    }
    // Shares of the clipped element's box, which is the box of its geometry: what the geometry fills is held by a rectangle that covers the unit
    // square. A stroke paints past the box, and then the rectangle, put on the box, has to hold what is painted.
    if !covers_unit_square(rect, own) {
        return false;
    }
    if !drawn.iter().any(tidy::stroked) {
        return true;
    }
    let det = map.determinant();
    if !(det.is_finite() && det.abs() > 1.0e-18) {
        return false;
    }
    let Some(b) = tidy::geometry_box(drawn, map.inverse()) else { return false };
    holds_painted(map * Affine::translate((b.x0, b.y0)) * Affine::scale_non_uniform(b.width(), b.height()) * own, rect, all)
}
