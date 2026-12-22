//! The rows of DiaCraft's own line ends and dash styles: under Home > Line > Arrows, **Decorative Begin Ends** and **Decorative End Ends** (the 30 designs), and under
//! Home > Line, **Decorative Dashes** (the 20 styles). Each row runs `format.shape` with the design's id, shows a picture drawn from the design's own geometry or array, and is marked when
//! every shape selected has that design. **The pictures are drawn from the engine's data** (`diacraft_engine::line_styles`), so a design is one set of numbers: what a row shows is what the
//! page draws. The ids and captions of these rows are ours.

use diacraft_engine::line_styles::{BUTT, DASH_STYLES, END_DESIGNS, EndDesign, Paint, Shape as Figure, outline};
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, pos2};

use super::spec::{Ctl, Sample, c, i};
use crate::window::icons::Base;
use crate::window::theme::document_colour;

/// A row of one end: `format.shape` with the design's id for the begin or the end of the line.
macro_rules! marker {
    ($n:literal, $id:literal, begin) => {
        c(concat!("BeginMarker", $n), i(Base::PenLine))
            .g(END_DESIGNS[$n].name)
            .cmd_with("format.shape", concat!("{\"begin_marker\":\"", $id, "\"}"))
            .sample(Sample::Marker { index: $n, begin: true })
    };
    ($n:literal, $id:literal, end) => {
        c(concat!("EndMarker", $n), i(Base::PenLine))
            .g(END_DESIGNS[$n].name)
            .cmd_with("format.shape", concat!("{\"end_marker\":\"", $id, "\"}"))
            .sample(Sample::Marker { index: $n, begin: false })
    };
}

/// The rows of the 30 designs for one end of the line.
macro_rules! markers {
    ($side:tt) => {
        &[
            marker!(0, "reed-spear", $side),
            marker!(1, "silt-delta", $side),
            marker!(2, "gull-fork", $side),
            marker!(3, "barbed-tern", $side),
            marker!(4, "mica-seed", $side),
            marker!(5, "kelp-eye", $side),
            marker!(6, "salt-pearl", $side),
            marker!(7, "tide-halo", $side),
            marker!(8, "folio-stop", $side),
            marker!(9, "reed-window", $side),
            marker!(10, "pier-gate", $side),
            marker!(11, "firth-crowfoot", $side),
            marker!(12, "quill-barb", $side),
            marker!(13, "low-skeg", $side),
            marker!(14, "needle-twin", $side),
            marker!(15, "mooring-pin", $side),
            marker!(16, "xylem-cross", $side),
            marker!(17, "anchor-tee", $side),
            marker!(18, "shell-crescent", $side),
            marker!(19, "slip-hook", $side),
            marker!(20, "lentil-pair", $side),
            marker!(21, "cove-socket", $side),
            marker!(22, "bracken-fan", $side),
            marker!(23, "salt-lantern", $side),
            marker!(24, "stair-beak", $side),
            marker!(25, "twill-knot", $side),
            marker!(26, "harbor-cleat", $side),
            marker!(27, "pebble-nest", $side),
            marker!(28, "furled-sail", $side),
            marker!(29, "cutwater-tip", $side),
        ]
    };
}

macro_rules! dash_style {
    ($n:literal, $id:literal) => {
        c(concat!("DashStyle", $n), i(Base::PenLine))
            .g(DASH_STYLES[$n].name)
            .cmd_with("format.shape", concat!("{\"dash_style\":\"", $id, "\"}"))
            .sample(Sample::Style($n))
    };
}

pub(crate) const BEGIN_MARKER_ITEMS: &[Ctl] = markers!(begin);
pub(crate) const END_MARKER_ITEMS: &[Ctl] = markers!(end);

pub(crate) const DASH_STYLE_ITEMS: &[Ctl] = &[
    dash_style!(0, "reed-pulse"),
    dash_style!(1, "dune-track"),
    dash_style!(2, "harbor-break"),
    dash_style!(3, "silt-speck"),
    dash_style!(4, "ink-stitch"),
    dash_style!(5, "sand-ripple"),
    dash_style!(6, "rook-cadence"),
    dash_style!(7, "ferry-wake"),
    dash_style!(8, "twin-pebble"),
    dash_style!(9, "narrows-beat"),
    dash_style!(10, "mica-triplet"),
    dash_style!(11, "folio-fold"),
    dash_style!(12, "sedge-braid"),
    dash_style!(13, "pearl-passage"),
    dash_style!(14, "tern-rhythm"),
    dash_style!(15, "barley-step"),
    dash_style!(16, "ebb-ledger"),
    dash_style!(17, "pond-echo"),
    dash_style!(18, "brine-meter"),
    dash_style!(19, "jetty-chain"),
];

/// Points of the menu row for one recipe pixel: the tallest design (29 pixels) is about 19 points in a row of 24.
const PER_PIXEL: f32 = 0.65;

/// The colour a part is painted in: the menu's ink for the line's own, the recipe's colour for an accent.
fn colour_of(paint: Paint, ink: Color32) -> Color32 {
    paint.rgb().map_or(ink, |(r, g, b)| document_colour(r, g, b))
}

/// Paints the picture of line end `index` in `rect`: a short shaft and the design at its begin (`begin`) or its end, the design turned half a turn at the begin as it is on the page.
pub(crate) fn paint_marker(painter: &Painter, rect: Rect, index: u8, begin: bool, ink: Color32) {
    let Some(design) = END_DESIGNS.get(usize::from(index)) else { return };
    let y = rect.center().y;
    // A few points are left past the tip so that a stroke on it is whole.
    let (tip, along) = if begin { (pos2(rect.left() + 3.0, y), -1.0_f32) } else { (pos2(rect.right() - 3.0, y), 1.0_f32) };
    let at = |(x, h): (f64, f64)| pos2(tip.x + along * x as f32 * PER_PIXEL, tip.y - along * h as f32 * PER_PIXEL);
    let back = design_back(design) as f32 * PER_PIXEL;
    let (from, to) = if begin { (tip.x + back, rect.right()) } else { (rect.left(), tip.x - back) };
    painter.line_segment([pos2(from, y), pos2(to, y)], Stroke::new(1.1, ink));
    for part in design.parts {
        let colour = colour_of(part.paint, ink);
        for figure in part.shapes {
            let (points, closed) = outline(figure);
            let points: Vec<Pos2> = points.into_iter().map(at).collect();
            match part.stroke {
                None => match *figure {
                    Figure::Circle { x, y, r } => {
                        painter.circle_filled(at((x, y)), r as f32 * PER_PIXEL, colour);
                    }
                    _ => fill(painter, points, colour),
                },
                Some((width, _)) => {
                    let stroke = Stroke::new((width as f32 * PER_PIXEL).max(1.0), colour);
                    painter.add(if closed { Shape::closed_line(points, stroke) } else { Shape::line(points, stroke) });
                }
            }
        }
    }
}

/// How far behind its tip a design reaches, in recipe pixels: where the shaft of a picture stops (the page cuts the line there too).
fn design_back(design: &EndDesign) -> f64 {
    design.parts.iter().flat_map(|p| p.shapes.iter()).flat_map(|s| outline(s).0).fold(0.0_f64, |most, (x, _)| most.max(-x))
}

/// Twice the area a closed run of points goes round, positive when it goes clockwise on the screen (y down).
fn turning(points: &[Pos2]) -> f32 {
    points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| a.x * b.y - b.x * a.y).sum()
}

/// Whether the closed run of points turns one way only.
fn is_convex(points: &[Pos2]) -> bool {
    let n = points.len();
    let turn = |i: usize| match (points.get(i % n), points.get((i + 1) % n), points.get((i + 2) % n)) {
        (Some(a), Some(b), Some(c)) => (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x),
        _ => 0.0,
    };
    let turns: Vec<f32> = (0..n).map(turn).filter(|t| t.abs() > 1.0e-4).collect();
    turns.iter().all(|t| *t > 0.0) || turns.iter().all(|t| *t < 0.0)
}

/// Fills a polygon of a design. A convex one is filled whole, wound clockwise so that the painter softens its edge. Any other (a dart, a staircase) is seen whole from its first point, so it
/// is a fan of plain triangles with a thin outline to soften the edge: thin triangles softened one by one would stick out past their points as spikes.
fn fill(painter: &Painter, mut points: Vec<Pos2>, colour: Color32) {
    if points.len() < 3 {
        return;
    }
    if is_convex(&points) {
        if turning(&points) < 0.0 {
            points.reverse();
        }
        painter.add(Shape::convex_polygon(points, colour, Stroke::NONE));
        return;
    }
    let mut mesh = Mesh::default();
    for point in &points {
        mesh.colored_vertex(*point, colour);
    }
    let count = u32::try_from(points.len()).unwrap_or(0);
    for i in 1..count.saturating_sub(1) {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::closed_line(points, Stroke::new(0.5, colour)));
}

/// Paints a sample of dash style `index` in `rect`: its marks and gaps from the left, with its cap.
pub(crate) fn paint_dash(painter: &Painter, rect: Rect, index: u8, ink: Color32) {
    let Some(style) = DASH_STYLES.get(usize::from(index)) else { return };
    let weight = 1.4_f32;
    let y = rect.center().y;
    let round = style.cap != BUTT;
    let mut x = rect.left();
    for (k, length) in style.array.iter().cycle().enumerate() {
        if x >= rect.right() || k > 200 {
            break;
        }
        let run = *length as f32 * weight;
        if k % 2 == 0 {
            let end = (x + run).min(rect.right());
            painter.line_segment([pos2(x, y), pos2(end, y)], Stroke::new(weight, ink));
            if round {
                painter.circle_filled(pos2(x, y), weight * 0.5, ink);
                painter.circle_filled(pos2(end, y), weight * 0.5, ink);
            }
        }
        x += run;
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/ribbon/line_styles/tests.rs"]
mod tests;
