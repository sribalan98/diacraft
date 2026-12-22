//! Line patterns, caps and joins.
//!
//! **A dash is a multiple of the line's weight**, so a 3-point line dashes three times as long as a 1-point one, on paper, whatever
//! the drawing's scale; a renderer that keeps the lengths in points draws every weight's dashes alike. A line thinner than its target can
//! show is drawn at the narrowest width the target has, its dashes still in units of its weight ([`Widths`]). On screen a
//! thin straight run along the pixel grid is centred on a row or a column of pixels ([`on_pixel_middles`], [`SNAP_MAX_PX`]); an export keeps
//! the line at its paper coordinates. A compound line (`CompoundType` 1 to 4: two or three bands sharing the weight) is a
//! stroke for each band, along the path offset to the band's side ([`bands`], [`offset_path`]).

mod piece;
mod widths;

use piece::Piece;
pub(crate) use widths::Widths;

use kurbo::{Affine, BezPath, Cap, CubicBez, Join, PathEl, Point, QuadBez, Stroke, Vec2};

use crate::frames::limits::{MAX_DASHES, MIN_DASH_PERIOD_PX};
use crate::painting::line::dash_styles::DashStyle;

/// The mitre limit: the length of a mitre over the weight, past which a corner is bevelled. Files give 3 on every stroke.
pub(crate) const MITRE_LIMIT: f64 = 3.0;

// ---- thin lines on a raster's pixels --------------------------------------------------------------------------------

/// The widest line, in device pixels of its weight, that a raster target centres on whole pixels ([`on_pixel_middles`]). Measured on the
/// target app's screen at zoom 100%: at Windows' 125% (120 dots to the inch) lines of 0.40 and 1.25 pixels (0.24 and 0.75 points) sit on the
/// middle of a row whichever way a half-pixel move takes them, and one of 1.67 pixels (1 point) falls where it is; at 100% (96 dots to the
/// inch, its view at 95 pixels to the inch) lines of 0.32, 0.99 and 1.32 pixels (0.24, 0.75 and 1 point) all sit on a row. The change lies
/// between 1.32 and 1.67 pixels; holding it at 1.5 is our rule, the same at every density, and no measurement places it closer. **Change it
/// here** if one does.
pub(crate) const SNAP_MAX_PX: f64 = 1.5;

/// How far before the edge of two pixels a line's middle may fall and still count as on that edge, in device pixels: a drawing's numbers
/// come to a raster through scales and files that move them by far less, so a line drawn on the edge of two pixels takes the same one
/// whatever its last digits are.
const EDGE_PX: f64 = 1.0 / 256.0;

/// Two device coordinates closer than this are one: a segment whose ends differ by less across it runs along the pixel grid.
const SAME_PX: f64 = 1.0e-6;

/// The work of offsetting a segment that is a line, a move or a close, in the units of the frame's budget.
const WORK_PER_LINE_OFFSET: u64 = 1;
/// The work of offsetting a curve: the offset may cut it into a few hundred pieces (`kurbo::offset` stops at a depth of 8), so it is charged more than a line is.
const WORK_PER_CURVE_OFFSET: u64 = 32;

/// A length below which a segment has no direction to offset by (paper inches).
const NO_LENGTH: f64 = 1.0e-9;

/// How a line is stroked.
pub(crate) struct StrokePlan {
    pub stroke: Stroke,
    /// Whether the pattern was dropped because it would make too many dashes.
    pub solid_for_count: bool,
    /// How many dashes the stroke makes, rounded up: 0 for a solid line (the work of the stroke).
    pub dashes: u64,
}

// ---- compound lines --------------------------------------------------------------------------------------------------

/// One band of a compound line: where its middle lies across the path and how wide it is, in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Band {
    /// The distance of the band's middle from the path, positive on the **left** of the direction of travel (above a line that runs to the right, in a drawing whose y runs up).
    pub offset: f64,
    pub width: f64,
}

/// Marks and gaps of `LinePattern` 2 to 23, in weights, alternating mark, gap. A mark of 0 is a dot.
pub(crate) fn pattern_list(number: i64) -> Option<&'static [f64]> {
    Some(match number {
        2 => &[7.0, 5.0],
        3 => &[0.0, 5.0],
        4 => &[7.0, 5.0, 0.0, 5.0],
        5 => &[7.0, 5.0, 0.0, 5.0, 0.0, 5.0],
        6 => &[7.0, 5.0, 7.0, 5.0, 0.0, 5.0],
        7 => &[19.0, 5.0, 7.0, 5.0],
        8 => &[19.0, 5.0, 7.0, 5.0, 7.0, 5.0],
        9 => &[3.0, 3.0],
        10 => &[0.0, 3.0],
        11 => &[3.0, 3.0, 0.0, 3.0],
        12 => &[3.0, 3.0, 0.0, 3.0, 0.0, 3.0],
        13 => &[3.0, 3.0, 3.0, 3.0, 0.0, 3.0],
        14 => &[9.0, 3.0, 3.0, 3.0],
        15 => &[9.0, 3.0, 3.0, 3.0, 3.0, 3.0],
        16 => &[15.0, 9.0],
        17 => &[0.0, 9.0],
        18 => &[15.0, 9.0, 0.0, 9.0],
        19 => &[15.0, 9.0, 0.0, 9.0, 0.0, 9.0],
        20 => &[15.0, 9.0, 15.0, 9.0, 0.0, 9.0],
        21 => &[39.0, 9.0, 15.0, 9.0],
        22 => &[39.0, 9.0, 15.0, 9.0, 15.0, 9.0],
        23 => &[1.0, 2.0],
        _ => return None,
    })
}

/// The cap and join of a `LineCap`: 0 is a round cap with a round join; 1 is a flat cap and 2 a projecting square one,
/// both with a mitre join. (The names the sources give 1 and 2, square and extended, are the other way round.)
pub(crate) fn cap_and_join(line_cap: u8) -> (Cap, Join) {
    match line_cap {
        1 => (Cap::Butt, Join::Miter),
        2 => (Cap::Square, Join::Miter),
        _ => (Cap::Round, Join::Round),
    }
}

/// The stroke of a line of `widths` with `pattern`, for a path `length` long (paper inches) drawn at `px_per_inch`.
///
/// The table's lists are for a round or projecting cap, which adds half a weight past each end of a mark; under a flat cap each mark is a
/// weight longer and each gap a weight shorter, so that the mark as seen is the same length under all three caps.
///
/// **A line drawn wider than its unit keeps the marks and gaps the pattern gives it, as seen**. The lists are in units of
/// the line's own weight, not of the width it is drawn at: the same marks fall at the same places on paper in the window, in a PNG, and in an
/// SVG or a PDF, and widening the ink changes how thick the line is and not where its marks are. A cap adds half the drawn width at each end
/// of a mark, so each mark is cut by the width the cap adds beyond the one the list counted, and the gap that follows is lengthened by the
/// same, which keeps the period, and the mark as seen, what the pattern says.
pub(crate) fn plan(widths: Widths, pattern: i64, line_cap: u8, length: f64, px_per_inch: f64) -> StrokePlan {
    plan_list(widths, pattern_list(pattern), line_cap, length, px_per_inch)
}

/// [`plan`] for DiaCraft's dash style `style`, in place of the pattern's list (`dash_styles.rs`): the style's array in the round-cap form the lists take, so that the stroke's own cap draws
/// the mark as seen at the length the style gives it, and the same cost guards apply.
pub(crate) fn plan_style(widths: Widths, style: &DashStyle, line_cap: u8, length: f64, px_per_inch: f64) -> StrokePlan {
    let list: Vec<f64> = style.round_form().collect();
    plan_list(widths, Some(&list), line_cap, length, px_per_inch)
}

/// The stroke of a line of `widths` whose marks and gaps are `list` (`None` for a solid line), a list: weights, for a round or projecting cap.
fn plan_list(widths: Widths, list: Option<&[f64]>, line_cap: u8, length: f64, px_per_inch: f64) -> StrokePlan {
    let (cap, join) = cap_and_join(line_cap);
    let mut stroke = Stroke::new(widths.drawn).with_caps(cap).with_join(join).with_miter_limit(MITRE_LIMIT);
    let Some(list) = list else {
        return StrokePlan { stroke, solid_for_count: false, dashes: 0 };
    };
    let unit = widths.unit;
    if !unit.is_finite() || unit <= 0.0 {
        return StrokePlan { stroke, solid_for_count: false, dashes: 0 };
    }
    let flat = cap == Cap::Butt;
    // What a round or projecting cap adds to a mark beyond the weight the list counted on: nothing when the line is drawn at its weight.
    let extra = if flat { 0.0 } else { (widths.drawn - unit).max(0.0) };
    // A zero-length mark is a dot; a mark of a thousandth of a weight draws one under a round cap, and under a flat cap the table's own
    // longer form (one weight) is a square dot.
    let floor = unit * 1.0e-3;
    let mut carry = 0.0;
    let dashes: Vec<f64> = list
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let len = if i % 2 == 0 {
                if flat {
                    (n + 1.0) * unit
                } else {
                    let mark = (n * unit - extra).max(floor);
                    carry = (n * unit - mark).max(0.0);
                    mark
                }
            } else if flat {
                (n - 1.0).max(0.0) * unit
            } else {
                n * unit + std::mem::take(&mut carry)
            };
            len.max(floor)
        })
        .collect();
    let period: f64 = dashes.iter().sum();
    if !(period.is_finite() && period > 0.0) {
        return StrokePlan { stroke, solid_for_count: true, dashes: 0 };
    }
    let count = length / period * dashes.len() as f64;
    if period * px_per_inch < MIN_DASH_PERIOD_PX || !count.is_finite() || count > MAX_DASHES {
        return StrokePlan { stroke, solid_for_count: true, dashes: 0 };
    }
    stroke = stroke.with_dashes(0.0, dashes);
    // At most `MAX_DASHES` and not negative (a length is not), so the cast keeps it.
    StrokePlan { stroke, solid_for_count: false, dashes: count.max(0.0).ceil() as u64 }
}

/// The elements of `path`'s sub-paths made only of `MoveTo`, `LineTo` and `ClosePath`: what [`snap_work`] charges for. A sub-path with a curve is left where it
/// is, and nothing of it is charged.
pub(crate) fn snap_elements(path: &BezPath) -> usize {
    let elements = path.elements();
    let mut total = 0_usize;
    let mut start = 0;
    while start < elements.len() {
        let end = elements.iter().skip(start + 1).position(|el| matches!(el, PathEl::MoveTo(_))).map_or(elements.len(), |k| start + 1 + k);
        if let Some(subpath) = elements.get(start..end)
            && subpath.iter().all(|el| matches!(el, PathEl::MoveTo(_) | PathEl::LineTo(_) | PathEl::ClosePath))
        {
            total = total.saturating_add(subpath.len());
        }
        start = end;
    }
    total
}

/// Extra work for aligning a shaft to pixels. The per-shape drawing charge includes an ordinary rectangular
/// outline (a move, four lines and a close). Beyond that, charge each extra element for each level of the
/// sorts and binary searches. The count is [`snap_elements`]'s, so a path of curves is charged nothing.
pub(crate) fn snap_work(elements: usize) -> u64 {
    let levels = u64::from(usize::BITS - elements.leading_zeros());
    u64::try_from(elements.saturating_sub(6)).unwrap_or(u64::MAX).saturating_mul(levels)
}

/// The middle of the pixel that a line with its middle at `v` (device pixels) is drawn on: the pixel `v` falls in, and for a `v` on the edge
/// of two pixels (to within [`EDGE_PX`]) the one after it (below, or to the right), as the measured screen chose.
fn pixel_middle(v: f64) -> f64 {
    (v + EDGE_PX).floor() + 0.5
}

/// The path a raster target strokes for a thin line along `path` (paper inches, drawn through `to_px`): each subpath made only of straight
/// segments that run along a row or a column of the target's pixels has each such row's line moved to the middle of the pixel row it falls
/// in, and each column's to the middle of its pixel column, so a line under [`SNAP_MAX_PX`] shows its full colour on whole pixels and keeps
/// its weight's coverage. An end of a run along the run's own direction stays where it is, so a line keeps its length and its dashes their
/// places. A subpath with a curve or a slanted segment is left as it is, and so is a path whose transform has no inverse or a number that is
/// none. `None` when nothing moves.
///
/// The work is about the points times the logarithm of the lines: each point's row and column is found by a search of the subpath's lines,
/// sorted, so a path as long as the geometry allows (4,000,000 elements) is moved in a moment.
pub(crate) fn on_pixel_middles(path: &BezPath, to_px: Affine) -> Option<BezPath> {
    on_pixel_middles_counted(path, to_px, &mut 0)
}

/// As [`on_pixel_middles`], counting in `probes` each line a search looks at.
fn on_pixel_middles_counted(path: &BezPath, to_px: Affine, probes: &mut u64) -> Option<BezPath> {
    let det = to_px.determinant();
    if !(det.is_finite() && det.abs() > 1.0e-12) {
        return None;
    }
    let back = to_px.inverse();
    let mut out = BezPath::new();
    let mut moved = false;
    let elements = path.elements();
    let mut start = 0;
    while start < elements.len() {
        let end = elements.iter().skip(start + 1).position(|el| matches!(el, PathEl::MoveTo(_))).map_or(elements.len(), |k| start + 1 + k);
        let subpath = elements.get(start..end).unwrap_or(&[]);
        match snap_subpath(subpath, to_px, back, probes) {
            Some(snapped) => {
                moved = true;
                snapped.into_iter().for_each(|el| out.push(el));
            }
            None => subpath.iter().for_each(|el| out.push(*el)),
        }
        start = end;
    }
    moved.then_some(out)
}

/// The line of `lines` (sorted, no repeats) that `v` lies on, to within [`SAME_PX`], moved to the middle of its pixel; each line the search
/// looks at is counted in `probes`.
fn on_line(lines: &[f64], v: f64, probes: &mut u64) -> Option<f64> {
    let k = lines.partition_point(|line| {
        *probes = probes.saturating_add(1);
        *line < v - SAME_PX
    });
    lines.get(k).filter(|line| (*line - v).abs() <= SAME_PX).map(|line| pixel_middle(*line))
}

/// One subpath of [`on_pixel_middles`], snapped: `None` when it has a curve or a slanted segment, runs along no row or column, or does not move.
fn snap_subpath(subpath: &[PathEl], to_px: Affine, back: Affine, probes: &mut u64) -> Option<Vec<PathEl>> {
    let mut points = Vec::with_capacity(subpath.len());
    for el in subpath {
        match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => points.push(to_px * p),
            PathEl::ClosePath => {}
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => return None,
        }
    }
    if points.iter().any(|p| !(p.x.is_finite() && p.y.is_finite())) {
        return None;
    }
    let closed = subpath.iter().any(|el| matches!(el, PathEl::ClosePath));
    let closing = points.last().zip(points.first()).filter(|_| closed).map(|(a, b)| (*a, *b));
    // The lines of the rows and columns the subpath runs along, in device pixels.
    let (mut rows, mut columns) = (Vec::new(), Vec::new());
    let (mut first_segment, mut last_segment) = (None, None);
    for (index, (a, b)) in points.windows(2).map(|w| (w[0], w[1])).chain(closing).enumerate() {
        let (across_x, across_y) = ((b.x - a.x).abs(), (b.y - a.y).abs());
        match (across_x <= SAME_PX, across_y <= SAME_PX) {
            (true, true) => continue,
            (false, true) => rows.push(a.y),
            (true, false) => columns.push(a.x),
            (false, false) => return None,
        }
        if !closed {
            let horizontal = across_y <= SAME_PX;
            first_segment.get_or_insert((index, horizontal));
            last_segment = Some((index, horizontal));
        }
    }
    for lines in [&mut rows, &mut columns] {
        lines.sort_by(f64::total_cmp);
        lines.dedup();
    }
    let mut snapped = Vec::with_capacity(points.len());
    for (index, p) in points.iter().enumerate() {
        // Zero-length segments can repeat an open endpoint. All its copies move only across the incident segment.
        let endpoint = first_segment.filter(|(first, _)| index <= *first).or_else(|| last_segment.filter(|(last, _)| index > *last));
        let x = if matches!(endpoint, Some((_, true))) { p.x } else { on_line(&columns, p.x, probes).unwrap_or(p.x) };
        let y = if matches!(endpoint, Some((_, false))) { p.y } else { on_line(&rows, p.y, probes).unwrap_or(p.y) };
        snapped.push(Point::new(x, y));
    }
    if snapped == points {
        return None;
    }
    let mut paper = snapped.into_iter().map(|q| back * q);
    let mut out = Vec::with_capacity(subpath.len());
    for el in subpath {
        match el {
            PathEl::MoveTo(_) => out.push(PathEl::MoveTo(paper.next()?)),
            PathEl::LineTo(_) => out.push(PathEl::LineTo(paper.next()?)),
            PathEl::ClosePath => out.push(PathEl::ClosePath),
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => return None,
        }
    }
    Some(out)
}

/// The layout of a compound type across the weight, from the left edge of the line to the right: whether each part is a band (and not a gap) and its share of the weight. Type 1 is
/// a third each, a gap between two bands; 2 is a thick band (0.6), a gap and a thin one (0.2 each), the thick one first, and 3 its mirror; 4 is thin, thick, thin (a sixth, a
/// sixth, a third, a sixth and a sixth). Any other type, and 0, is one line: no layout.
fn layout(compound: u8) -> &'static [(bool, f64)] {
    const THIRD: f64 = 1.0 / 3.0;
    const SIXTH: f64 = 1.0 / 6.0;
    match compound {
        1 => &[(true, THIRD), (false, THIRD), (true, THIRD)],
        2 => &[(true, 0.6), (false, 0.2), (true, 0.2)],
        3 => &[(true, 0.2), (false, 0.2), (true, 0.6)],
        4 => &[(true, SIXTH), (false, SIXTH), (true, THIRD), (false, SIXTH), (true, SIXTH)],
        _ => &[],
    }
}

/// The bands of a compound line `total` paper inches wide, from the left of the direction of travel: none for a single line (type 0, or one that is none of the five), whose stroke is drawn
/// as it is. The bands and the gaps between them add up to `total`, so the line is as wide as its weight.
pub(crate) fn bands(compound: u8, total: f64) -> Vec<Band> {
    if !(total.is_finite() && total > 0.0) {
        return Vec::new();
    }
    let mut from_left = 0.0;
    let mut out = Vec::new();
    for (is_band, share) in layout(compound) {
        let width = share * total;
        if *is_band {
            out.push(Band { offset: total / 2.0 - (from_left + width / 2.0), width });
        }
        from_left += width;
    }
    out
}

/// The work of offsetting `path` once for each of `bands` bands, charged before it is done.
pub(crate) fn offset_work(path: &BezPath, bands: usize) -> u64 {
    let once = path
        .elements()
        .iter()
        .map(|el| match el {
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => WORK_PER_CURVE_OFFSET,
            PathEl::MoveTo(_) | PathEl::LineTo(_) | PathEl::ClosePath => WORK_PER_LINE_OFFSET,
        })
        .fold(0_u64, u64::saturating_add);
    once.saturating_mul(u64::try_from(bands).unwrap_or(u64::MAX))
}

/// The left of `direction` (a vector of any length but 0), `d` long.
fn left_of(direction: Vec2, d: f64) -> Vec2 {
    let length = direction.hypot();
    if length > 0.0 { direction.turn_90() * (d / length) } else { Vec2::ZERO }
}

/// The offset of the segment from `p0` to `p1`, `d` to its left: `None` for one with no length.
fn offset_line(p0: Point, p1: Point, d: f64) -> Option<Piece> {
    let direction = p1 - p0;
    (direction.hypot() > NO_LENGTH).then(|| {
        let shift = left_of(direction, d);
        Piece::Line { a: p0 + shift, b: p1 + shift }
    })
}

/// The offset of a cubic, `d` to its left, to within `tolerance`. A cubic whose control points lie on its chord is a line, and one that is a point has no offset.
fn offset_curve(c: CubicBez, d: f64, tolerance: f64) -> Option<Piece> {
    let chord = c.p3 - c.p0;
    let reach = chord.hypot();
    let off_chord = |p: Point| if reach > NO_LENGTH { (chord.cross(p - c.p0) / reach).abs() } else { (p - c.p0).hypot() };
    if off_chord(c.p1) <= NO_LENGTH && off_chord(c.p2) <= NO_LENGTH {
        return offset_line(c.p0, c.p3, d);
    }
    // A tangent at an end that is a point of the curve held in the control points: the first that is away from the end.
    let tangent = |from: Point, towards: [Point; 3]| towards.into_iter().map(|p| p - from).find(|v| v.hypot() > NO_LENGTH);
    let start_tangent = tangent(c.p0, [c.p1, c.p2, c.p3])?;
    let start = c.p0 + left_of(start_tangent, d);
    let mut offset = BezPath::new();
    kurbo::offset::offset_cubic(c, d, tolerance, &mut offset);
    let mut els = offset.elements().to_vec();
    if matches!(els.first(), Some(PathEl::MoveTo(_))) {
        els.remove(0);
    }
    let end = els.iter().rev().find_map(|el| match el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(*p),
        PathEl::ClosePath => None,
    })?;
    Some(Piece::Curve { start, end, els })
}

/// The miter of two lines that meet at `corner`: both are moved to meet at the point where their offsets cross, when that point is within `limit` offsets of the corner and neither line is
/// turned round by it. Two lines that do not meet so (parallel, or an acute corner past the limit) are left as they are, and the join between them is a bevel.
fn miter(first: &mut Piece, second: &mut Piece, corner: Point, d: f64, limit: f64) {
    let (Piece::Line { a: a0, b: b0 }, Piece::Line { a: a1, b: b1 }) = (&mut *first, &mut *second) else {
        return;
    };
    let (u0, u1) = (*b0 - *a0, *b1 - *a1);
    let turn = u0.cross(u1);
    let scale = u0.hypot() * u1.hypot();
    if !scale.is_finite() || scale <= 0.0 || turn.abs() < 1.0e-9 * scale {
        return;
    }
    let t = (*a1 - *b0).cross(u1) / turn;
    let at = *b0 + u0 * t;
    let (before, after) = (at - *a0, *b1 - at);
    let within = (at - corner).hypot() <= limit * d.abs();
    if at.x.is_finite() && at.y.is_finite() && within && before.dot(u0) >= 0.0 && after.dot(u1) >= 0.0 {
        *b0 = at;
        *a1 = at;
    }
}

/// The pieces of one subpath, offset: the segments of the path from `start`, each moved `d` to its left, with the corners between lines mitred. `closed` joins the last to the first.
fn offset_pieces(segments: &[PathEl], start: Point, closed: bool, d: f64, tolerance: f64) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::with_capacity(segments.len());
    // Where each piece began on the path itself: the corner a join is made at.
    let mut corners: Vec<Point> = Vec::with_capacity(segments.len());
    let mut at = start;
    for el in segments {
        let (piece, to) = match *el {
            PathEl::LineTo(p) => (offset_line(at, p, d), p),
            PathEl::QuadTo(c, p) => (offset_curve(QuadBez::new(at, c, p).raise(), d, tolerance), p),
            PathEl::CurveTo(c1, c2, p) => (offset_curve(CubicBez::new(at, c1, c2, p), d, tolerance), p),
            PathEl::MoveTo(_) | PathEl::ClosePath => continue,
        };
        if let Some(piece) = piece {
            corners.push(at);
            pieces.push(piece);
        }
        at = to;
    }
    for k in 1..pieces.len() {
        let (before, after) = pieces.split_at_mut(k);
        if let (Some(head), Some(tail), Some(corner)) = (before.last_mut(), after.first_mut(), corners.get(k)) {
            miter(head, tail, *corner, d, MITRE_LIMIT);
        }
    }
    if closed && pieces.len() > 1 {
        let last = pieces.len() - 1;
        let (before, after) = pieces.split_at_mut(last);
        if let (Some(first), Some(end), Some(corner)) = (before.first_mut(), after.first_mut(), corners.first()) {
            miter(end, first, *corner, d, MITRE_LIMIT);
        }
    }
    pieces
}

/// Draws `pieces` into `out` as one subpath: a move to the first, a line over a gap between two that do not meet (a bevel), and each piece. `closed` closes it.
fn emit(out: &mut BezPath, pieces: &[Piece], closed: bool) {
    let Some(first) = pieces.first() else { return };
    out.move_to(first.start());
    let mut pen = first.start();
    for piece in pieces {
        if (piece.start() - pen).hypot() > NO_LENGTH {
            out.line_to(piece.start());
        }
        match piece {
            Piece::Line { b, .. } => out.line_to(*b),
            Piece::Curve { els, .. } => els.iter().for_each(|el| out.push(*el)),
        }
        pen = piece.end();
    }
    if closed {
        out.close_path();
    }
}

/// Whether every coordinate of the path is a number.
fn is_finite_path(path: &BezPath) -> bool {
    let finite = |p: &Point| p.x.is_finite() && p.y.is_finite();
    path.elements().iter().all(|el| match el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => finite(p),
        PathEl::QuadTo(a, b) => finite(a) && finite(b),
        PathEl::CurveTo(a, b, c) => finite(a) && finite(b) && finite(c),
        PathEl::ClosePath => true,
    })
}

/// The path `d` paper inches to the left of `path`, to within `tolerance`: every subpath offset on its own, its corners between lines mitred (to the limit of a stroke's miter, [`MITRE_LIMIT`])
/// and bevelled past it, a curve offset by `kurbo`. A segment with no length has no direction to offset by and is left out; a path with any coordinate that is no number has no offset.
///
/// The bands of a compound line are strokes of this path at the band's width.
pub(crate) fn offset_path(path: &BezPath, d: f64, tolerance: f64) -> BezPath {
    let mut out = BezPath::new();
    if !d.is_finite() || !tolerance.is_finite() || tolerance <= 0.0 || !is_finite_path(path) {
        return out;
    }
    let (mut start, mut at) = (Point::ZERO, Point::ZERO);
    let mut segments: Vec<PathEl> = Vec::new();
    // A subpath that comes back to where it began is closed, as a drawing's outline is whether or not it says so: its first corner is mitred like the others.
    let closes = |segments: &[PathEl], start: Point, at: Point| segments.len() > 1 && (at - start).hypot() <= NO_LENGTH;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                let closed = closes(&segments, start, at);
                emit(&mut out, &offset_pieces(&segments, start, closed, d, tolerance), closed);
                segments.clear();
                (start, at) = (p, p);
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                segments.push(*el);
                at = p;
            }
            PathEl::ClosePath => {
                if (at - start).hypot() > NO_LENGTH {
                    segments.push(PathEl::LineTo(start));
                }
                emit(&mut out, &offset_pieces(&segments, start, true, d, tolerance), true);
                segments.clear();
                at = start;
            }
        }
    }
    let closed = closes(&segments, start, at);
    emit(&mut out, &offset_pieces(&segments, start, closed, d, tolerance), closed);
    out
}

/// The marks and gaps of `LinePattern` `number` in line weights, alternating mark, gap; `None` for a number the table does not hold.
#[must_use]
pub fn line_pattern_lengths(number: i64) -> Option<&'static [f64]> {
    pattern_list(number)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/line/dash/tests.rs"]
mod tests;
