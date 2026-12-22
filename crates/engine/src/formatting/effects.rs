//! Gradients and shadows: `shape.gradient` and `shape.shadow` write the cells, and [`fx_look`] reads them back as the controls show them.
//!
//! `docs/commands/format.md`, "Transparency, patterns, gradients and shadows", states the rules. **A gradient**
//! is a flag, a layout, an angle and up to ten stops, written **in position order from `IX` 0**, and a row
//! of the shape's style or master that the new list does not reach is **deleted here** (`Del`). One turned on makes the shape paint
//! But not a member reached through a group that draws none, and leaves a member filled with its
//! own line colour (`formatting.rs`); with no stops it is made of two. **A shadow** is the
//! `Shdw` and `ShapeShdw` cells, its offset in paper inches along the page's axes, y up, which the pane shows as a distance and an angle
//! clockwise from the right; any setting turns it on, and one that follows the theme is a
//! [`ThemeLink`](super::ThemeLink) the Format Painter passes on.

mod gradient_format;
mod gradient_kind;
mod shadow_format;

pub use shadow_format::ShadowFormat;

pub use gradient_format::GradientFormat;

pub use gradient_kind::GradientKind;

use std::collections::BTreeMap;

use diacraft_doc::{Cell, CellAddr, CellName, Document, RowKey, SheetRef};
use diacraft_sort::SharedSort as _;

use super::look::{Reader, eval_ctx, pattern_shown};
use super::shape_cells::{MAX_STOP_ROWS, effective_stop_rows, row_addr, share, stop_rows};
use super::theme_link::{ThemedEffect, calls_theme, link_of, linked, plan_theme_link};
use super::{Edits, New, Rgb, fill_is_line, holds_exactly, holds_row, keeps_none, targets, targets_reached};
use crate::draw::Problem;

/// The most stops a gradient has.
pub const MAX_GRADIENT_STOPS: usize = MAX_STOP_ROWS;

/// The least and the most a shadow's size is, as a percent of the shape's. `shape.shadow` holds a number to the range.
pub(crate) const SHADOW_SIZE_RANGE: (f64, f64) = (0.0, 200.0);
/// The most a shadow's blur is, in points. `shape.shadow` holds a number to the range.
pub(crate) const SHADOW_MAX_BLUR_POINTS: f64 = 100.0;
/// The most a shadow's distance is, in points.
pub(crate) const SHADOW_MAX_POINTS: f64 = 1_000.0;

/// What a shadow starts as when it is turned on and a setting is not given: black, 60 percent clear, the size of the shape, 4 points blurred, 4 points away
/// at 45 degrees (down and to the right). **Ours**: no specification gives a default shadow (lists the presets as not described).
const START: ShadowFormat = ShadowFormat {
    on: Some(true),
    colour: Some(Rgb(0, 0, 0)),
    transparency: Some(60.0),
    size: Some(100.0),
    blur: Some(4.0),
    angle: Some(45.0),
    distance: Some(4.0),
    theme: None,
};

/// The words of the presets, in the order of the gallery.
pub const SHADOW_PRESETS: [&str; 10] = ["none", "bottom_right", "bottom", "bottom_left", "right", "center", "left", "top_right", "top", "top_left"];

/// Which of a shape's two gradients a command works on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientTarget {
    /// The inside: `FillGradientEnabled`, `FillGradientDir`, `FillGradientAngle`, `FillGradient`.
    Fill,
    /// The outline: `LineGradientEnabled`, `LineGradientDir`, `LineGradientAngle`, `LineGradient`.
    Line,
}

/// A stop to write: where (0 to 1), the colour and how see-through (percent).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StopFormat {
    pub position: f64,
    pub colour: Rgb,
    pub transparency: f64,
}

// ---- what the controls read ------------------------------------------------------------------------------------------------------

/// A stop as the controls show it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StopLook {
    /// 0 to 1.
    pub position: f64,
    pub colour: Rgb,
    /// Percent.
    pub transparency: f64,
}

/// A gradient as the controls show it.
#[derive(Clone, Debug, PartialEq)]
pub struct GradientLook {
    /// 0 to 13.
    pub dir: u8,
    /// Degrees, 0 up to but not including 360, clockwise from the right as seen on the page.
    pub angle: f64,
    pub rotate_with_shape: bool,
    /// In position order.
    pub stops: Vec<StopLook>,
}

/// A shadow as the controls show it, the page's defaults already in.
#[derive(Clone, Debug, PartialEq)]
pub struct ShadowLook {
    pub colour: Rgb,
    /// Percent.
    pub transparency: f64,
    /// Percent of the shape's size.
    pub size: f64,
    /// Points.
    pub blur: f64,
    /// Degrees, 0 up to but not including 360, clockwise from the right as seen on the page.
    pub angle: f64,
    /// Points.
    pub distance: f64,
    /// `ShapeShdwType` after the page's default is in: 1 outer, 2 oblique, 3 inner.
    pub kind: u8,
}

impl GradientTarget {
    fn section(self) -> &'static str {
        match self {
            GradientTarget::Fill => "FillGradient",
            GradientTarget::Line => "LineGradient",
        }
    }

    fn cell(self, what: &str) -> String {
        match self {
            GradientTarget::Fill => format!("Fill{what}"),
            GradientTarget::Line => format!("Line{what}"),
        }
    }

    /// The word a command takes and gives.
    pub fn word(self) -> &'static str {
        match self {
            GradientTarget::Fill => "fill",
            GradientTarget::Line => "line",
        }
    }

    pub fn from_word(word: &str) -> Option<GradientTarget> {
        [GradientTarget::Fill, GradientTarget::Line].into_iter().find(|t| t.word().eq_ignore_ascii_case(word))
    }
}

/// The angle a cell holds for a number of degrees: radians.
fn radians(degrees: f64) -> f64 {
    // Whole turns are kept off the cell: -90 and 270 are one angle, and the cell holds the first the person typed within a turn either way.
    radians_within_turn(degrees % 360.0)
}

/// [`radians`] of an angle within a turn either way (what the remainder by 360 leaves of it), to the ninth place, and 0 (never -0) for one that rounds to none.
pub(crate) fn radians_within_turn(turned: f64) -> f64 {
    let r = (turned.to_radians() * 1.0e9).round() / 1.0e9;
    // An angle a hair below 0 rounds to -0, which a cell would hold as `-0`.
    if r == 0.0 { 0.0 } else { r }
}

pub(super) fn rounded(n: f64, places: i32) -> f64 {
    let k = 10_f64.powi(places);
    let r = (n * k).round() / k;
    if r == 0.0 || !r.is_finite() { 0.0 } else { r }
}

/// The colour two stops start from when a shape has none: its own colour and a lighter one.
fn default_stops(colour: Rgb) -> Vec<StopFormat> {
    let luma = (0.299 * f64::from(colour.0) + 0.587 * f64::from(colour.1) + 0.114 * f64::from(colour.2)) / 255.0;
    let other = if luma > 0.85 { Rgb(166, 166, 166) } else { Rgb(255, 255, 255) };
    vec![StopFormat { position: 0.0, colour, transparency: 0.0 }, StopFormat { position: 1.0, colour: other, transparency: 0.0 }]
}

/// Sets the gradient cells of the shapes `ids` of a page, and the shapes inside them. → how many shapes were written to; the document is not touched when
/// that is none.
pub fn format_gradient(doc: &mut Document, page: u32, ids: &[u32], target: GradientTarget, f: &GradientFormat) -> Result<usize, Problem> {
    if let Some(stops) = &f.stops
        && !(2..=MAX_GRADIENT_STOPS).contains(&stops.len())
    {
        return Err(Problem::bad(format!("a gradient has from 2 to {MAX_GRADIENT_STOPS} stops, not {}", stops.len())));
    }
    let shapes = targets_reached(doc, page, ids)?;
    let mut edits = Edits::default();
    let mut formatted = 0_usize;
    {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        for shape in &shapes {
            edits.begin();
            let before = edits.planned();
            plan_gradient(doc, &reader, &SheetRef::Shape(shape.at.clone()), target, f, shape.through_group, &mut edits);
            formatted = formatted.saturating_add(usize::from(edits.planned() > before));
        }
    }
    if edits.is_empty() {
        return Ok(0);
    }
    edits.apply(doc, page)?;
    Ok(formatted)
}

/// What a gradient writes for one shape. **A shape reached through a group** (`through_group`) that is filled with its own line colour is left alone by a fill gradient, and one that draws no
/// line or no fill is not made to.
#[expect(clippy::cast_possible_truncation, reason = "a gradient holds at most MAX_GRADIENT_STOPS stops, so its row indexes fit u32")]
fn plan_gradient(
    doc: &Document,
    r: &Reader<'_, '_>,
    sheet: &SheetRef,
    target: GradientTarget,
    f: &GradientFormat,
    through_group: bool,
    edits: &mut Edits,
) {
    let direct = CellAddr::direct;
    if target == GradientTarget::Fill && fill_is_line(r, sheet, through_group) {
        return;
    }
    let enabled = target.cell("GradientEnabled");
    let on = f.on.unwrap_or(true);
    if !on {
        // Off is writing a 0 where the gradient is on: a shape that has none is left as it is.
        if r.num(sheet, &direct(&enabled), 0.0) != 0.0 {
            edits.put(doc, sheet, direct(&enabled), &New::whole(0));
        }
        return;
    }
    edits.put(doc, sheet, direct(&enabled), &New::whole(1));
    // A gradient on a pattern that paints nothing paints nothing, unless the shape is a member of a group that was made to draw none of it.
    let pattern_cell = if target == GradientTarget::Fill { "FillPattern" } else { "LinePattern" };
    if r.num(sheet, &direct(pattern_cell), 0.0) == 0.0 && !keeps_none(r, sheet, through_group, pattern_cell) {
        edits.put(doc, sheet, direct(pattern_cell), &New::whole(1));
    }
    if let Some(dir) = f.dir {
        edits.put(doc, sheet, direct(&target.cell("GradientDir")), &New::whole(u32::from(dir)));
    }
    if let Some(angle) = f.angle {
        edits.put(doc, sheet, direct(&target.cell("GradientAngle")), &New::number(radians(angle)));
    }
    if let Some(rotate) = f.rotate_with_shape.filter(|_| target == GradientTarget::Fill) {
        edits.put(doc, sheet, direct("RotateGradientWithShape"), &New::whole(u32::from(rotate)));
    }
    let section = target.section();
    let have = stop_rows(&r.res, sheet, section);
    let stops: Option<Vec<StopFormat>> = match &f.stops {
        Some(given) => Some(given.clone()),
        // Switched on with no stops: the shape's own, or two made from its colour.
        None if have.is_empty() => {
            let colour_cell = if target == GradientTarget::Fill { "FillForegnd" } else { "LineColor" };
            let colour =
                r.colour(sheet, &direct(colour_cell)).unwrap_or(if target == GradientTarget::Fill { Rgb(255, 255, 255) } else { Rgb(0, 0, 0) });
            Some(default_stops(colour))
        }
        None => None,
    };
    let Some(mut stops) = stops else { return };
    // Position order, equal positions in the order given.
    stops.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
    for (ix, stop) in stops.iter().enumerate() {
        let ix = ix as u32;
        let mut cells: BTreeMap<CellName, Cell> = BTreeMap::new();
        cells.insert(CellName::new("GradientStopColor"), New::Colour(stop.colour).written_over(None));
        cells.insert(CellName::new("GradientStopColorTrans"), New::number(share(stop.transparency)).written_over(None));
        cells.insert(CellName::new("GradientStopPosition"), New::number(rounded(stop.position.clamp(0.0, 1.0), 4)).written_over(None));
        // A row the shape holds exactly so is left as it is: a call that changes nothing is no undo step.
        if !holds_exactly(doc, sheet, section, ix, &cells) {
            edits.set_revived_row(sheet, section, ix, cells);
        }
    }
    // The rows the new list does not reach: deleted here when the style or the master holds them, and taken out when only the shape does.
    for ix in stops.len() as u32..MAX_GRADIENT_STOPS as u32 {
        if have.contains(&ix) || holds_row(doc, sheet, section, ix) {
            edits.set_deleted_row(sheet, section, ix);
        }
    }
}

/// The presets of the Shadow gallery, by the words `shape.shadow` takes for `preset`: `none`, and an outer shadow in each direction (ours:
/// the galleries' contents are `named` only). A preset is the starting shadow in a direction, and `center` has no distance and a
/// wider blur.
pub fn shadow_preset(name: &str) -> Option<ShadowFormat> {
    let name = name.to_ascii_lowercase();
    if name == "none" {
        return Some(ShadowFormat { on: Some(false), ..ShadowFormat::default() });
    }
    let (angle, distance, blur) = match name.as_str() {
        "right" => (0.0, 4.0, 4.0),
        "bottom_right" => (45.0, 4.0, 4.0),
        "bottom" => (90.0, 4.0, 4.0),
        "bottom_left" => (135.0, 4.0, 4.0),
        "left" => (180.0, 4.0, 4.0),
        "top_left" => (225.0, 4.0, 4.0),
        "top" => (270.0, 4.0, 4.0),
        "top_right" => (315.0, 4.0, 4.0),
        "center" | "centre" => (0.0, 0.0, 8.0),
        _ => return None,
    };
    Some(ShadowFormat { angle: Some(angle), distance: Some(distance), blur: Some(blur), ..START })
}

/// Sets the shadow cells of the shapes `ids` of a page, and the shapes inside them. → how many shapes were written to.
pub fn format_shadow(doc: &mut Document, page: u32, ids: &[u32], f: &ShadowFormat) -> Result<usize, Problem> {
    let shapes = targets(doc, page, ids)?;
    let mut edits = Edits::default();
    let mut formatted = 0_usize;
    {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        for at in &shapes {
            edits.begin();
            let before = edits.len();
            plan_shadow(doc, &reader, page, &SheetRef::Shape(at.clone()), f, &mut edits);
            formatted = formatted.saturating_add(usize::from(edits.len() > before));
        }
    }
    if edits.is_empty() {
        return Ok(0);
    }
    edits.apply(doc, page)?;
    Ok(formatted)
}

#[expect(clippy::cast_possible_truncation, reason = "a shadow type is a whole number cell rounded to i64")]
fn plan_shadow(doc: &Document, r: &Reader<'_, '_>, page: u32, sheet: &SheetRef, f: &ShadowFormat, edits: &mut Edits) {
    let direct = CellAddr::direct;
    if f.on == Some(false) {
        // No pattern, no shadow. The other cells stay. **Written on the shape even where none shows**, so that a theme's shadow does not show there either.
        edits.put(doc, sheet, direct("ShdwPattern"), &New::whole(0));
        return;
    }
    let now = shadow_of(r, sheet, page);
    // The cells that follow the theme are the call and no setting's constant.
    let themed = |name: &str| linked(f.theme.as_ref(), name);
    // A shadow that is off is made whole from the starting one; one that is on has only what is given written, except that a shadow whose type is
    // not 1 (the page's, `ShapeShdwType` 0) is given the shape's own cells with what it shows now, because the shape's own offsets and size are not read until
    // its type is 1.
    let whole = now.is_none();
    let own_type = r.num(sheet, &direct("ShapeShdwType"), 0.0).round() as i64;
    let carry = whole || own_type != 1;
    let start = |of: Option<f64>| of.unwrap_or(0.0);
    if whole && !themed("ShdwPattern") {
        edits.put(doc, sheet, direct("ShdwPattern"), &New::whole(1));
    }
    if own_type != 1 && !themed("ShapeShdwType") {
        edits.put(doc, sheet, direct("ShapeShdwType"), &New::whole(1));
    }
    if !themed("ShdwForegnd")
        && let Some(colour) = f.colour.or_else(|| whole.then_some(START.colour).flatten())
    {
        edits.put(doc, sheet, direct("ShdwForegnd"), &New::Colour(colour));
    }
    if !themed("ShdwForegndTrans")
        && let Some(t) = f.transparency.or_else(|| whole.then_some(START.transparency).flatten())
    {
        edits.put(doc, sheet, direct("ShdwForegndTrans"), &New::number(share(t)));
    }
    if !themed("ShapeShdwScaleFactor")
        && (f.size.is_some() || carry)
        && let Some(s) = f.size.or(now.as_ref().map(|n| n.size)).or(START.size)
    {
        edits.put(doc, sheet, direct("ShapeShdwScaleFactor"), &New::number(rounded(s / 100.0, 6)));
    }
    if !themed("ShapeShdwBlur")
        && let Some(b) = f.blur.or_else(|| whole.then_some(START.blur).flatten())
    {
        edits.put(doc, sheet, direct("ShapeShdwBlur"), &New::number(rounded(b / 72.0, 9)));
    }
    if f.angle.is_some() || f.distance.is_some() || carry {
        let d = f.distance.or(now.as_ref().map(|n| n.distance)).or(START.distance);
        let a = f.angle.or(now.as_ref().map(|n| n.angle)).or(START.angle);
        let (x, y) = offset_of(start(d), start(a));
        if !themed("ShapeShdwOffsetX") {
            edits.put(doc, sheet, direct("ShapeShdwOffsetX"), &New::number(x));
        }
        if !themed("ShapeShdwOffsetY") {
            edits.put(doc, sheet, direct("ShapeShdwOffsetY"), &New::number(y));
        }
    }
    if let Some(link) = &f.theme {
        plan_theme_link(doc, r, sheet, link, edits);
    }
}

/// The offset a distance (points) and an angle (degrees, clockwise from the right) are, in paper inches, y up.
pub(crate) fn offset_of(distance: f64, angle: f64) -> (f64, f64) {
    let a = angle.to_radians();
    (rounded(distance * a.cos() / 72.0, 9), rounded(-distance * a.sin() / 72.0, 9))
}

/// The distance (points) and the angle (degrees, `0` up to but not including `360`) of an offset in paper inches, y up.
pub(crate) fn polar_of(x: f64, y: f64) -> (f64, f64) {
    let distance = (x * x + y * y).sqrt() * 72.0;
    if distance < 1.0e-9 {
        return (0.0, 0.0);
    }
    let degrees = (-y).atan2(x).to_degrees();
    (rounded(distance, 4), rounded(if degrees < 0.0 { degrees + 360.0 } else { degrees }, 2))
}

/// The shadow a shape shows, if it shows one: `ShdwPattern` is not 0. A shape whose own `ShapeShdwType` is 0 takes the type, offsets and scale of the page
/// (a scale of 0 reads 1).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "shadow types are whole cells; the kind is checked from 1 to 3")]
pub(super) fn shadow_of(r: &Reader<'_, '_>, sheet: &SheetRef, page: u32) -> Option<ShadowLook> {
    let direct = CellAddr::direct;
    if r.num(sheet, &direct("ShdwPattern"), 0.0) == 0.0 {
        return None;
    }
    let own = r.num(sheet, &direct("ShapeShdwType"), 0.0).round() as i64;
    let (kind, x, y, scale) = if own == 0 {
        let page_sheet = SheetRef::Page(page);
        let scale = r.num(&page_sheet, &direct("ShdwScaleFactor"), 1.0);
        (
            r.num(&page_sheet, &direct("ShdwType"), 0.0).round() as i64,
            r.num(&page_sheet, &direct("ShdwOffsetX"), 0.0),
            r.num(&page_sheet, &direct("ShdwOffsetY"), 0.0),
            if scale == 0.0 { 1.0 } else { scale },
        )
    } else {
        (
            own,
            r.num(sheet, &direct("ShapeShdwOffsetX"), 0.0),
            r.num(sheet, &direct("ShapeShdwOffsetY"), 0.0),
            r.num(sheet, &direct("ShapeShdwScaleFactor"), 1.0),
        )
    };
    let (distance, angle) = polar_of(x, y);
    Some(ShadowLook {
        colour: r.colour(sheet, &direct("ShdwForegnd")).unwrap_or(Rgb(0, 0, 0)),
        transparency: rounded(r.num(sheet, &direct("ShdwForegndTrans"), 0.0) * 100.0, 2),
        size: rounded(scale * 100.0, 4),
        blur: rounded(r.num(sheet, &direct("ShapeShdwBlur"), 0.0).max(0.0) * 72.0, 4),
        angle,
        distance,
        kind: if (1..=3).contains(&kind) { kind as u8 } else { 1 },
    })
}

/// The stops of a gradient section as the renderer reads them: merged along the chain, at most ten, in position order, a row whose colour reads as nothing left out.
fn stops_of(r: &Reader<'_, '_>, sheet: &SheetRef, section: &str) -> Vec<StopLook> {
    let Some(rows) = effective_stop_rows(&r.res, sheet, section) else { return Vec::new() };
    let mut out = Vec::new();
    for row in rows.iter().take(MAX_STOP_ROWS) {
        let RowKey::Ix(ix) = row.key else { continue };
        let Some(colour) = r.colour(sheet, &row_addr(section, ix, "GradientStopColor")) else { continue };
        out.push(StopLook {
            position: rounded(r.num(sheet, &row_addr(section, ix, "GradientStopPosition"), 0.0).clamp(0.0, 1.0), 4),
            colour,
            transparency: rounded(r.num(sheet, &row_addr(section, ix, "GradientStopColorTrans"), 0.0) * 100.0, 2),
        });
    }
    out.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
    out
}

/// The gradient of a shape's fill or line, if it paints one: the flag is on (and, for a fill, the pattern is not 0).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the pattern is whole; the direction is clamped to 0 to 13")]
fn gradient_of(r: &Reader<'_, '_>, sheet: &SheetRef, target: GradientTarget) -> Option<GradientLook> {
    let direct = CellAddr::direct;
    let pattern = r.num(sheet, &direct("FillPattern"), 0.0).round() as i64;
    if r.num(sheet, &direct(&target.cell("GradientEnabled")), 0.0) == 0.0 {
        // A fill the old way: the numbers 25 to 40 are gradients of the two fill colours, which the picture draws and the controls show as such.
        return (target == GradientTarget::Fill && (25..=40).contains(&pattern)).then(|| legacy_gradient(r, sheet, pattern));
    }
    if target == GradientTarget::Fill && pattern == 0 {
        return None;
    }
    let mut stops = stops_of(r, sheet, target.section());
    if stops.is_empty() {
        // As the renderer: no rows are the two colours of the fill in order.
        let (fore, back) = match target {
            GradientTarget::Fill => ("FillForegnd", "FillBkgnd"),
            GradientTarget::Line => ("LineColor", "LineColor"),
        };
        let a = r.colour(sheet, &direct(fore)).unwrap_or(Rgb(255, 255, 255));
        let b = r.colour(sheet, &direct(back)).unwrap_or(Rgb(0, 0, 0));
        stops = vec![StopLook { position: 0.0, colour: a, transparency: 0.0 }, StopLook { position: 1.0, colour: b, transparency: 0.0 }];
    }
    let degrees = r.num(sheet, &direct(&target.cell("GradientAngle")), std::f64::consts::FRAC_PI_2).to_degrees();
    let angle = rounded(degrees.rem_euclid(360.0), 2);
    Some(GradientLook {
        dir: r.num(sheet, &direct(&target.cell("GradientDir")), 0.0).round().clamp(0.0, 13.0) as u8,
        angle,
        rotate_with_shape: r.num(sheet, &direct("RotateGradientWithShape"), 1.0) != 0.0,
        stops,
    })
}

/// The gradient a `FillPattern` of 25 to 40 stands for: the layout and angle of its row of the table, and the two
/// fill colours, or ground, foreground, ground for 26 and 29.
fn legacy_gradient(r: &Reader<'_, '_>, sheet: &SheetRef, pattern: i64) -> GradientLook {
    let direct = CellAddr::direct;
    let (dir, angle) = match pattern {
        25 => (0, 0.0),
        26 | 27 => (0, 180.0),
        28 | 29 => (0, 90.0),
        30 => (0, 270.0),
        31 => (12, 0.0),
        32 => (11, 0.0),
        33 => (9, 0.0),
        34 => (8, 0.0),
        35 => (10, 0.0),
        36 => (7, 0.0),
        37 => (6, 0.0),
        38 => (2, 0.0),
        39 => (1, 0.0),
        _ => (3, 0.0),
    };
    let fore = StopLook {
        position: 0.0,
        colour: r.colour(sheet, &direct("FillForegnd")).unwrap_or(Rgb(255, 255, 255)),
        transparency: rounded(r.num(sheet, &direct("FillForegndTrans"), 0.0) * 100.0, 2),
    };
    let back = StopLook {
        position: 1.0,
        colour: r.colour(sheet, &direct("FillBkgnd")).unwrap_or(Rgb(0, 0, 0)),
        transparency: rounded(r.num(sheet, &direct("FillBkgndTrans"), 0.0) * 100.0, 2),
    };
    let stops = if matches!(pattern, 26 | 29) {
        vec![back, StopLook { position: 0.5, ..fore }, StopLook { position: 1.0, ..back }]
    } else {
        vec![fore, back]
    };
    GradientLook { dir, angle, rotate_with_shape: true, stops }
}

/// What the controls of fill and line transparency, patterns, gradients and shadows show of a shape.
///
/// **What is not painted is not shown**: a shape that paints no fill reads no transparency, ground or gradient of its fill, one that draws no line none of
/// its line's, and one that paints neither has no shadow (a shadow takes the shape's fill and strokes). So the look of a shape does not change with a theme variant
/// for what the picture does not draw: a text box has no fill and no line, and the same look in every variant.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "patterns are whole; pattern, cap and compound clamp to 254, 2, 4")]
pub(super) fn fx_look(r: &Reader<'_, '_>, sheet: &SheetRef, page: u32) -> super::look::FxLook {
    let direct = CellAddr::direct;
    let percent = |name: &str| rounded(r.num(sheet, &direct(name), 0.0) * 100.0, 2);
    let pattern = pattern_shown(r.num(sheet, &direct("FillPattern"), 0.0)).round().clamp(0.0, 254.0) as u32;
    let filled = pattern != 0;
    let stroked = pattern_shown(r.num(sheet, &direct("LinePattern"), 0.0)).round() as i64 != 0;
    let shadow = if filled || stroked { shadow_of(r, sheet, page) } else { None };
    // What follows the theme is said of a shadow that is drawn, and of one the theme decides is not (its pattern is the theme's call): a shape painted from it asks the theme
    // too.
    let shadow_theme = (shadow.is_some() || calls_theme(r, sheet, "ShdwPattern")).then(|| link_of(r, sheet, ThemedEffect::Shadow)).flatten();
    super::look::FxLook {
        fill_pattern: pattern,
        fill_transparency: if filled { percent("FillForegndTrans") } else { 0.0 },
        fill_background: (2..=24).contains(&pattern).then(|| r.colour(sheet, &direct("FillBkgnd")).unwrap_or(Rgb(255, 255, 255))),
        line_transparency: if stroked { percent("LineColorTrans") } else { 0.0 },
        line_cap: if stroked { r.num(sheet, &direct("LineCap"), 0.0).round().clamp(0.0, 2.0) as u8 } else { 0 },
        compound: if stroked { r.num(sheet, &direct("CompoundType"), 0.0).round().clamp(0.0, 4.0) as u8 } else { 0 },
        gradient: gradient_of(r, sheet, GradientTarget::Fill),
        line_gradient: if stroked { gradient_of(r, sheet, GradientTarget::Line) } else { None },
        shadow,
        shadow_theme,
        sketch: super::sketch::sketch_of(r, sheet),
        sketch_held: super::sketch::held_of(r, sheet),
        fill_pattern_master: if pattern == 254 { pattern_master(r, sheet, "FillPattern") } else { None },
        line_pattern_master: if stroked { pattern_master(r, sheet, "LinePattern") } else { None },
        // The other effects are the shape's own, a group's included: `look.rs` reads them where the shape named is known.
        effects: super::fx_read::EffectLooks::default(),
        effect_themes: Vec::new(),
    }
}

/// The `NameU` of the master a pattern cell (`FillPattern`, `LinePattern`) names by `USE` while it reads 254, found as the renderer finds it (by `NameU` or `UniqueID`);
/// `None` for any other cell, and for a master the drawing does not hold.
fn pattern_master(r: &Reader<'_, '_>, sheet: &SheetRef, cell: &str) -> Option<String> {
    let found = r.res.resolve(sheet, &CellAddr::direct(cell))?;
    if found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number) != Some(254.0) {
        return None;
    }
    let diacraft_doc::FormulaSlot::Local(formula) = &found.formula.cell?.formula else { return None };
    let diacraft_formula::Expr::Call(call) = formula.ast.as_ref().ok()? else { return None };
    if !call.is("USE") {
        return None;
    }
    let Some(Some(diacraft_formula::Expr::Str(name) | diacraft_formula::Expr::Guid(name))) = call.args.first() else { return None };
    let master = r.doc().masters.iter().find(|m| m.name_u.as_deref() == Some(&**name) || m.unique_id.as_deref() == Some(&**name))?;
    master.name_u.as_deref().map(str::to_owned)
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/engine/src/formatting/effects/kani_proofs.rs"]
mod kani_proofs;
