//! The grid and the rulers: overlays on the drawing area, turned on and off from the View tab.
//!
//! The grid's lines are the engine's (`diacraft_engine::snap::GridCells::look`): the finest pitch and the major of each axis in the page's
//! unit, at the zoom and the display's scaling, and which of the four grays each line takes;
//! they are the lines a drag snaps to. This file draws them one device pixel wide and solid
//! at every scaling, a line between two pixels shared by both so that the two darken the paper by what one pixel would, with no move to
//! whole pixels, clipped to the page, under the shapes, and only in the part of the page in
//! view. The rulers follow, their ticks at whole multiples of a pitch counted
//! from the ruler's zero (`ruler_ticks`), so that their numbers are round numbers of the page's unit. Neither overlay is page content,
//! so `render` and the exports draw neither.

use diacraft_engine::snap::{GridLook, Marks};
use diacraft_units::Unit;
use egui::epaint::Mesh;
use egui::{Align2, Color32, Painter, Pos2, Rect, Shape, Stroke, pos2};

use super::page_drawing::{PageFrame, PageSettings};
use super::view::View;
use crate::window::theme::{self, Tokens};

/// The ruler's thickness, in points.
pub const RULER_THICKNESS: f32 = 22.0;

/// The smallest pitch of a ruler counted in halves, in its unit (1/8), which doubles until the ticks are far enough apart; and what a
/// grid line's pitch that is not a number reads as.
const BASE_PITCH: f64 = 0.125;

/// The farthest the pitch is allowed to grow to, in doublings of [`BASE_PITCH`] (2^24 eighths). A bound for the search, which a finite scale ends
/// far sooner.
const MAX_DOUBLINGS: i32 = 24;

/// The most lines or ticks one axis draws: a hostile spacing or zoom cannot make a frame draw millions.
const MAX_MARKS: usize = 4_000;

/// A share of a device pixel below which a line leaves the pixel as it is: under one level of opacity in 255, and a fifth of a level of gray.
const LEAST_COVER: f32 = 1.0 / 255.0;

/// The fewest and the most decimals a ruler's number takes: three tell apart the numbers of every unit at the usual zooms, and a unit as large as a mile or a
/// kilometre on a page at 1:1 has numbers millionths of a unit apart.
const LABEL_DECIMALS: (i32, i32) = (3, 12);

/// The grid the window draws on each axis: the snap's (`diacraft_engine::snap::GridCells::look`), which follows the drawing's units and
/// scale and the display's scaling, so that a drag snaps to the lines that are drawn. `None` on an axis with no line (a fixed
/// grid of spacing 0).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GridLines {
    pub x: Option<GridLook>,
    pub y: Option<GridLook>,
    /// The screen's device pixels to a point (egui's `pixels_per_point`): each line is one of them wide.
    pub ppp: f32,
}

/// One tick of a ruler: where it falls on paper, and the number written at it (only every few ticks has one).
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// Paper inches from the page's left edge (or its bottom edge).
    pub paper: f64,
    pub label: Option<String>,
}

/// How one ruler counts: in which unit, at what scale, and from where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RulerAxis {
    /// The unit the numbers are in (`DrawingScale`'s `U`).
    pub unit: Unit,
    /// Paper inches over drawing inches.
    pub drawing_scale: f64,
    /// Where zero falls, in drawing inches from the page's edge (`XRulerOrigin`, `YRulerOrigin`).
    pub origin: f64,
}

/// Which side a ruler lies along.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Top,
    Left,
}

/// The least distance between two ticks, in points, at the ruler's density: 32 gives 8, 16 gives 16, 8 gives 32.
/// Any other density reads as 16.
fn ruler_min_points(density: f64) -> f64 {
    match density.round() as i64 {
        32 => 8.0,
        16 => 16.0,
        8 => 32.0,
        _ => 16.0,
    }
}

/// The values `origin + k * pitch` that lie in `lo..=hi`, at most [`MAX_MARKS`] of them, each with its `k`.
fn marks(axis: Marks, lo: f64, hi: f64) -> impl Iterator<Item = (i64, f64)> {
    let pitch = if axis.pitch > 0.0 && axis.pitch.is_finite() { axis.pitch } else { BASE_PITCH };
    let first = ((lo - axis.origin) / pitch).ceil();
    let first = if first.is_finite() { first.clamp(-1.0e15, 1.0e15) as i64 } else { 0 };
    (0..MAX_MARKS as i64).map_while(move |i| {
        let k = first.checked_add(i)?;
        let v = axis.origin + k as f64 * pitch;
        (v <= hi + 1e-9).then_some((k, v))
    })
}

/// The device pixels a line one device pixel wide centred `at` device pixels along covers, and how much of each: **one pixel, whole,
/// when the line is centred on it**, else the two it straddles, whose shares add up to one. Pixel `j` spans `j` to `j + 1`; a share under
/// [`LEAST_COVER`] is left out. `None` for a place that is no number.
pub(crate) fn line_pixels(at: f64) -> Option<[(i64, f32); 2]> {
    let start = at - 0.5;
    if !start.is_finite() || start.abs() > 1.0e15 {
        return None;
    }
    let first = start.floor();
    let into = (start - first) as f32;
    Some([(first as i64, 1.0 - into), (first as i64 + 1, into)])
}

/// Adds one line of level `level`, one device pixel wide, across the whole of `span` (points), at `at` device pixels along the other axis, to `mesh`:
/// each pixel it covers a quad of the level's gray made as transparent as the pixel is uncovered (`horizontal`: the line runs along x, and `at` is down).
fn add_line(mesh: &mut Mesh, at: f64, span: (f32, f32), ppp: f32, t: &Tokens, level: usize, horizontal: bool) {
    let Some(pixels) = line_pixels(at) else { return };
    for (pixel, share) in pixels {
        if share < LEAST_COVER {
            continue;
        }
        let (from, to) = (pixel as f32 / ppp, (pixel as f32 + 1.0) / ppp);
        let rect = if horizontal {
            Rect::from_min_max(pos2(span.0, from), pos2(span.1, to))
        } else {
            Rect::from_min_max(pos2(from, span.0), pos2(to, span.1))
        };
        mesh.add_colored_rect(rect, t.grid_share(level, share));
    }
}

/// Paints the grid `lines` over the page `frame`, clipped to the page and to the drawing area, on a screen of `lines.ppp` device pixels to a point: the
/// lines of each gray in one mesh, the lightest first, so that a darker line is over a lighter one where two cross. → how many lines were drawn across
/// and down.
pub(crate) fn paint_grid(
    painter: &Painter,
    t: &Tokens,
    view: &View,
    area: Rect,
    frame: &PageFrame,
    s: &PageSettings,
    lines: &GridLines,
) -> (usize, usize) {
    let clip = frame.rect.intersect(area);
    if clip.width() <= 0.0 || clip.height() <= 0.0 {
        return (0, 0);
    }
    let ppp = if lines.ppp.is_finite() && lines.ppp > 0.0 { lines.ppp } else { 1.0 };
    let painter = painter.with_clip_rect(clip);
    let (w, h) = s.size;
    // Only the lines of the part of the page in view: at a high zoom the page holds far more lines than the screen shows.
    let (lo, hi) = view.visible(area);
    let (x0, x1) = (lo.0.max(0.0), hi.0.min(w));
    let (y0, y1) = (lo.1.max(0.0), hi.1.min(h));
    let mut meshes: [Mesh; 4] = Default::default();
    let (mut across, mut down) = (0, 0);
    if let Some(look) = lines.x {
        for (i, x) in marks(look.lines, x0, x1) {
            let at = f64::from(view.to_screen(area, (x, 0.0)).x) * f64::from(ppp);
            let level = look.tone(i);
            if let Some(mesh) = meshes.get_mut(level) {
                add_line(mesh, at, (clip.top(), clip.bottom()), ppp, t, level, false);
            }
            across += 1;
        }
    }
    if let Some(look) = lines.y {
        for (i, y) in marks(look.lines, y0, y1) {
            let at = f64::from(view.to_screen(area, (0.0, y)).y) * f64::from(ppp);
            let level = look.tone(i);
            if let Some(mesh) = meshes.get_mut(level) {
                add_line(mesh, at, (clip.left(), clip.right()), ppp, t, level, true);
            }
            down += 1;
        }
    }
    for mesh in meshes.into_iter().rev() {
        if !mesh.is_empty() {
            painter.add(Shape::mesh(mesh));
        }
    }
    (across, down)
}

/// The smallest of 1, 2 and 5 times a power of ten that is at least `x`. 1 for a `x` that is not above 0.
fn ladder_at_least(x: f64) -> f64 {
    if !(x.is_finite() && x > 0.0) {
        return 1.0;
    }
    let base = 10f64.powf(x.log10().floor().clamp(-9.0, 15.0));
    [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * base).find(|c| *c >= x * (1.0 - 1e-9)).unwrap_or(10.0 * base)
}

/// Whether a ruler counts in halves (eighths and their doublings), against tens: the fractional inch and mile (`IN_F`,
/// `MI_F`), and feet and inches, whose ruler writes inches; every other unit, the decimal inch and mile among them, steps by 1, 2 and 5 times a power of ten, as the reference's
/// ruler on a decimal-inch page read.
fn counts_in_halves(unit: Unit) -> bool {
    matches!(unit, Unit::InchFine | Unit::MileFine | Unit::FeetInches)
}

/// The ticks of a ruler between `lo` and `hi` paper inches, at `points_per_inch` screen points to a paper inch and at least `min_points`
/// apart.
///
/// **Whole numbers from zero.** Zero is the ruler origin, and the ticks lie at whole multiples of a pitch counted from it, in the page's
/// own unit, so the numbers written are the multiples and nothing else: a ruler whose zero is 0.37 inch along still reads 0, 1, 2. (The
/// first ruler laid its ticks from the page's edge and subtracted the origin from each, which printed 0.63, 1.63.) The unit is
/// `DrawingScale`'s, so a page in millimetres reads millimetres, and the numbers are at the drawing's scale. The pitch is a
/// project rule (gives none for units but the inch): the inches (and feet, yards, miles) halve from an eighth, and every other
/// unit steps by 1, 2 and 5 times a power of ten; a number is written at every fourth or fifth tick, or at every whole unit when the ticks
/// are closer than a quarter.
pub(crate) fn ruler_ticks(axis: RulerAxis, points_per_inch: f64, min_points: f64, lo: f64, hi: f64) -> Vec<Tick> {
    let scale = if axis.drawing_scale.is_finite() && axis.drawing_scale > 0.0 { axis.drawing_scale } else { 1.0 };
    // The drawing inches in one unit of the ruler: an inch on a page in feet and inches, a day's inch for the units of time.
    let per_unit = diacraft_engine::lengths::inches_per_unit(diacraft_engine::lengths::ruler_unit(axis.unit));
    let origin = if axis.origin.is_finite() { axis.origin } else { 0.0 };
    let Some((pitch, per_label)) = ruler_pitch(axis, points_per_inch, min_points) else { return Vec::new() };
    // A value in units is `paper / (scale * per_unit) - origin / per_unit`.
    let to_value = |paper: f64| paper / (scale * per_unit) - origin / per_unit;
    let (from, to) = (to_value(lo) / pitch, to_value(hi) / pitch);
    if !(from.is_finite() && to.is_finite()) {
        return Vec::new();
    }
    let first = from.min(to).ceil().clamp(-1.0e9, 1.0e9) as i64;
    // Two numbers are `per_label` pitches apart: the decimals they need to read differently.
    let decimals = label_decimals(pitch * per_label as f64);
    let mut ticks = Vec::new();
    for i in 0..MAX_MARKS as i64 {
        let Some(k) = first.checked_add(i) else { break };
        if k as f64 > from.max(to) + 1e-9 {
            break;
        }
        let value = k as f64 * pitch;
        let label = (k.rem_euclid(per_label) == 0).then(|| label_with(value, decimals));
        ticks.push(Tick { paper: (origin + value * per_unit) * scale, label });
    }
    ticks
}

/// How far apart a ruler's ticks are at `points_per_inch`, in the ruler's unit, and how many ticks there are between two numbers: the pitch `ruler_ticks` lays its ticks at.
/// `None` for a zoom, a scale or a density that gives none.
fn ruler_pitch(axis: RulerAxis, points_per_inch: f64, min_points: f64) -> Option<(f64, i64)> {
    let scale = if axis.drawing_scale.is_finite() && axis.drawing_scale > 0.0 { axis.drawing_scale } else { 1.0 };
    // The drawing inches in one unit of the ruler: an inch on a page in feet and inches, a day's inch for the units of time.
    let per_unit = diacraft_engine::lengths::inches_per_unit(diacraft_engine::lengths::ruler_unit(axis.unit));
    // Points to one unit of the ruler, and the least pitch in units.
    let points_per_unit = points_per_inch * scale * per_unit;
    if !(points_per_unit.is_finite() && points_per_unit > 0.0 && min_points.is_finite() && min_points > 0.0) {
        return None;
    }
    let least = min_points / points_per_unit;
    if counts_in_halves(axis.unit) {
        let mut pitch = BASE_PITCH;
        let mut doublings = 0;
        while pitch < least && doublings < MAX_DOUBLINGS {
            pitch *= 2.0;
            doublings += 1;
        }
        Some((pitch, if pitch < 0.25 { (1.0 / pitch).round() as i64 } else { 4 }))
    } else {
        let pitch = ladder_at_least(least);
        Some((pitch, ((ladder_at_least(4.0 * pitch) / pitch).round() as i64).max(1)))
    }
}

/// How far a ruler's ticks are apart at `points_per_inch` screen points to a paper inch, in paper inches, **as the window's ruler draws them** (`s` the page's settings,
/// `horizontal` the ruler along the top): what an arrow key moves a shape by when no place is ahead of it (`snap: {nudge: {tick}}`). `None` for a ruler with
/// no ticks at this zoom.
pub fn ruler_tick(s: &PageSettings, points_per_inch: f64, horizontal: bool) -> Option<f64> {
    let (density, origin) = if horizontal { (s.ruler_density.0, s.ruler_origin.0) } else { (s.ruler_density.1, s.ruler_origin.1) };
    let axis = RulerAxis { unit: s.ruler_unit, drawing_scale: s.drawing_scale, origin };
    let (pitch, _) = ruler_pitch(axis, points_per_inch, ruler_min_points(density))?;
    let scale = if axis.drawing_scale.is_finite() && axis.drawing_scale > 0.0 { axis.drawing_scale } else { 1.0 };
    // The drawing inches in one unit of the ruler: an inch on a page in feet and inches, a day's inch for the units of time.
    let per_unit = diacraft_engine::lengths::inches_per_unit(diacraft_engine::lengths::ruler_unit(axis.unit));
    let paper = pitch * per_unit * scale;
    (paper.is_finite() && paper > 0.0).then_some(paper)
}

/// The decimals two numbers `step` apart need to read differently, between [`LABEL_DECIMALS`].
fn label_decimals(step: f64) -> usize {
    let (fewest, most) = LABEL_DECIMALS;
    let needed = if step > 0.0 && step.is_finite() { (-step.log10()).ceil().clamp(f64::from(fewest), f64::from(most)) as i32 } else { fewest };
    usize::try_from(needed).unwrap_or(3)
}

/// A ruler's number: whole when it is, else up to three decimals without trailing zeros. The sign of a value that rounds to
/// zero is dropped.
pub(crate) fn ruler_label(value: f64) -> String {
    label_with(value, 3)
}

/// [`ruler_label`] with up to `decimals` decimals.
fn label_with(value: f64, decimals: usize) -> String {
    let factor = 10f64.powi(i32::try_from(decimals).unwrap_or(3));
    let rounded = (value * factor).round() / factor;
    if rounded == 0.0 {
        return "0".to_owned();
    }
    let mut text = format!("{rounded:.decimals$}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text
}

/// Paints both rulers and the square where they meet. `bounds` is the whole drawing area including the rulers, `area` the
/// part inside them.
pub(crate) fn paint_rulers(painter: &Painter, t: &Tokens, view: &View, bounds: Rect, area: Rect, frame: &PageFrame, s: &PageSettings) {
    let corner = Rect::from_min_max(bounds.min, pos2(area.left(), area.top()));
    painter.rect_filled(corner, 0.0, t.ruler_fill);
    paint_ruler(painter, t, view, area, frame, s, Side::Top);
    paint_ruler(painter, t, view, area, frame, s, Side::Left);
    painter.line_segment([pos2(bounds.left(), area.top()), pos2(bounds.right(), area.top())], Stroke::new(1.0, t.separator));
    painter.line_segment([pos2(area.left(), bounds.top()), pos2(area.left(), bounds.bottom())], Stroke::new(1.0, t.separator));
}

fn paint_ruler(painter: &Painter, t: &Tokens, view: &View, area: Rect, frame: &PageFrame, s: &PageSettings, side: Side) {
    let scale = view.scale();
    let strip = match side {
        Side::Top => Rect::from_min_max(pos2(area.left(), area.top() - RULER_THICKNESS), pos2(area.right(), area.top())),
        Side::Left => Rect::from_min_max(pos2(area.left() - RULER_THICKNESS, area.top()), pos2(area.left(), area.bottom())),
    };
    let painter = painter.with_clip_rect(strip);
    painter.rect_filled(strip, 0.0, t.ruler_fill);
    // The part of the ruler over the page is lighter, as the page is lighter than the workspace.
    let over_page = match side {
        Side::Top => Rect::from_x_y_ranges(frame.rect.x_range(), strip.y_range()),
        Side::Left => Rect::from_x_y_ranges(strip.x_range(), frame.rect.y_range()),
    };
    painter.rect_filled(over_page.intersect(strip), 0.0, t.ruler_page_fill);
    let (density, origin) = match side {
        Side::Top => (s.ruler_density.0, s.ruler_origin.0),
        Side::Left => (s.ruler_density.1, s.ruler_origin.1),
    };
    let axis = RulerAxis { unit: s.ruler_unit, drawing_scale: s.drawing_scale, origin };
    // The page coordinates the strip shows, a little beyond its ends.
    let (lo, hi) = match side {
        Side::Top => (view.to_page(area, pos2(strip.left(), strip.top())).0, view.to_page(area, pos2(strip.right(), strip.top())).0),
        Side::Left => (view.to_page(area, pos2(strip.left(), strip.bottom())).1, view.to_page(area, pos2(strip.left(), strip.top())).1),
    };
    let font = theme::font(10.0);
    for Tick { paper, label } in ruler_ticks(axis, scale, ruler_min_points(density), lo, hi) {
        let ink = Stroke::new(1.0, if label.is_some() { t.ruler_tick } else { t.ruler_tick_minor });
        let len = if label.is_some() { RULER_THICKNESS * 0.62 } else { RULER_THICKNESS * 0.3 };
        match side {
            Side::Top => {
                let x = view.to_screen(area, (paper, 0.0)).x;
                painter.line_segment([pos2(x, strip.bottom() - len), pos2(x, strip.bottom())], ink);
                if let Some(label) = label {
                    painter.text(pos2(x + 2.0, strip.top() + 1.0), Align2::LEFT_TOP, label, font.clone(), t.ruler_text);
                }
            }
            Side::Left => {
                let y = view.to_screen(area, (0.0, paper)).y;
                painter.line_segment([pos2(strip.right() - len, y), pos2(strip.right(), y)], ink);
                if let Some(label) = label {
                    vertical_text(&painter, pos2(strip.left() + 1.0, y - 2.0), &label, &font, t.ruler_text);
                }
            }
        }
    }
}

/// `text` turned a quarter to the left, starting at `at` and running up.
fn vertical_text(painter: &Painter, at: Pos2, text: &str, font: &egui::FontId, colour: Color32) {
    let galley = painter.layout_no_wrap(text.to_owned(), font.clone(), colour);
    // Turned a quarter about its top left corner, the text runs up from there: that corner is where it starts.
    let shape = egui::epaint::TextShape::new(at, galley, colour).with_angle(-std::f32::consts::FRAC_PI_2);
    painter.add(Shape::Text(shape));
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/grid/tests.rs"]
mod tests;
