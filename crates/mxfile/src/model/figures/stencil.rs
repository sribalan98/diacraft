//! Inline stencils, `shape=stencil(<text>)` (M-STENCIL; S-R14 to S-R16): the shape's drawing is in the style itself.
//!
//! * **Decoded** (S-R14) by the steps of a compressed page ([`crate::decode`]), then parsed by the container's bounded XML, whose document type ends the open.
//! * **The budget** (S-R16): [`max_stencil_bytes`](crate::Limits::max_stencil_bytes) of XML and [`max_stencil_elements`](crate::Limits::max_stencil_elements)
//!   elements, the inflate stopped at three times the XML's cap (URI encoding makes a byte at most three). Past them it is the stand-in (`drawio_stencil_too_large`).
//! * **A failing step** is the stand-in of S-R13, counted by the name `stencil`, with no `User` row (its text is no shape name to write back). **Once a page**
//!   for each distinct text (S-R16), up to [`MOST_KEPT`]: past it a stencil is decoded again, each decode charged to the read's work.
//! * **Built** (M-STENCIL) as [`Path`]s of [`Free`] rows, formulas of `Width` and `Height` so that a resize stretches
//!   it, turned by `direction` and mirrored by a group's flips; its own style is dropped and counted (`drawio_stencil_style_dropped`), and a stencil past what a
//!   sheet holds is the stand-in too. Where the specification is silent, the choices are [`Machine`]'s, [`MOST_OUT`]'s and [`MOST_RATIO`]'s.

mod arc_of;
mod figure;
mod machine;
mod space;

use arc_of::ArcOf;
pub(crate) use figure::ARC_ROWS;
use figure::Figure;
use machine::Machine;
pub(crate) use machine::{MAX_FIGURES, MAX_STENCIL_ROWS};
use space::Space;
use std::collections::HashMap;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, TAU};
use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::inflate::{self, InflateError};
use diacraft_container::xml::{El, ParseOptions, XmlError, XmlLimits, parse_with_options};

use super::outlines::{Ctx, Family, Free, FreeRow, Path, Pnt, Ratio, Scale};
use crate::error::DrawioError;
use crate::model::Builder;
use crate::model::connectors::points::{Base, Cp, MOST_POINTS};
use crate::model::passes::cost;
use crate::read::cells::Cell;
use crate::read::decode::{self, Fail, base64_forgiving, trim_js, xml_refusal};
use crate::report::{Reading, Unit, page_case, warn};
use crate::style::keys::{def_ref, parse_decimal, stencil_payload};
use crate::style::{Key, Style};

/// What a command of a drawing holds, in bytes, near enough: the unit of [`MOST_KEPT`].
const COMMAND_BYTES: usize = 60;

/// The most that is kept of a page's stencils, in units of a command ([`COMMAND_BYTES`]): the commands and connection points of the drawings, one for each entry and the text each is
/// looked up by. Past it a stencil is decoded again.
const MOST_KEPT: usize = 2_000_000;

/// The most a point of a stencil lies outside its own size, in sizes: a drawing a thousand times its box is no drawing.
const MOST_OUT: f64 = 1_000.0;

/// The smallest and largest size of a stencil's `w` or `h`, in its own units.
pub(crate) const SIZE_RANGE: std::ops::RangeInclusive<f64> = 1.0e-6..=1.0e7;

/// The items of the XML tree of a stencil, for each element of its budget: elements, attributes and text.
const ITEMS_PER_ELEMENT: usize = 16;

/// The furthest the axes of an arc may be from one another (a `D` past 1,000 is unreliable).
const MOST_RATIO: f64 = 1_000.0;

/// The most the two directions of the box may lean together in an arc's ellipse for its axes to be the box's own.
const ALIGNED_CROSS: f64 = 1.0e-9;

/// The stand-in's name in `drawio_shape_approximated`.
const STAND_NAME: &str = "stencil";

/// One command of a `path`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Command {
    Move(P),
    Line(P),
    Quad(P, P),
    Curve(P, P, P),
    Arc { rx: f64, ry: f64, rotation: f64, large: bool, sweep: bool, to: P },
    Close,
}

/// A figure and how it is painted.
#[derive(Debug, Clone, PartialEq)]
struct Painted {
    fill: bool,
    line: bool,
    figure: Figure,
}

/// A stencil as it was read.
#[derive(Debug, PartialEq)]
struct Drawing {
    w: f64,
    h: f64,
    /// `aspect="fixed"`.
    fixed: bool,
    figures: Vec<Painted>,
    /// The `constraint`s of `connections`, as shares of the box from its top-left corner.
    connections: Vec<Cp>,
    /// Something of the stencil's own style, or a `text`, `image` or `include-shape`, was left out.
    dropped: bool,
    /// What building the drawing for a cell walks: its commands and the rows they can make, charged to the read's work for each cell that draws it.
    cost: u64,
}

/// What a stencil's text gave.
#[derive(Debug)]
enum Decoded {
    Read(Drawing),
    /// A step failed: draw.io draws the default shape.
    Broken,
    /// Past the budget.
    TooLarge,
}

/// The stencils of the page being built.
#[derive(Default)]
pub(in crate::model) struct Stencils {
    /// The `def`s of the page that are stencils, by their number, as their text between `stencil(` and the end.
    defs: HashMap<usize, Arc<str>>,
    /// What each inline text gave.
    texts: HashMap<Box<str>, Arc<Decoded>>,
    /// What each `def` gave.
    by_def: HashMap<usize, Arc<Decoded>>,
    /// What the entries above hold, in the units of [`MOST_KEPT`].
    kept: usize,
}

/// What a stencil is known by.
enum Known<'a> {
    Text(&'a str),
    Def(usize),
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------------ building

/// A place in the box the stencil is built in (swapped for a quarter turn), as shares of it and multiples of the section's scale from its top-left corner, y down.
#[derive(Debug, Clone, Copy)]
struct At {
    ku: f64,
    uu: f64,
    kv: f64,
    uv: f64,
}

/// What an `arc` command is.
enum ArcForm {
    /// The ends are the same place: nothing is drawn (SVG).
    Nothing,
    /// A radius of 0, or numbers that make none: a line (SVG).
    Line,
    Ellipse(ArcOf),
}

/// A point in the stencil's own space, y down.
type P = (f64, f64);

impl Stencils {
    /// Begins a page: nothing of the page before is kept.
    pub(in crate::model) fn new_page(&mut self, defs: &[String]) {
        *self = Stencils::default();
        for (n, def) in defs.iter().enumerate() {
            if let Some(payload) = stencil_payload(def) {
                self.defs.insert(n, Arc::from(payload));
            }
        }
    }

    fn keep(&mut self, key: Known<'_>, made: &Arc<Decoded>) {
        let drawn = match made.as_ref() {
            Decoded::Read(d) => d.figures.iter().fold(d.connections.len(), |n, f| n.saturating_add(f.figure.held())),
            Decoded::Broken | Decoded::TooLarge => 0,
        };
        // An entry holds a place of its own, and a text it is looked up by is copied.
        let key_bytes = match key {
            Known::Text(text) => text.len(),
            Known::Def(_) => 0,
        };
        let size = drawn.saturating_add(1).saturating_add(key_bytes.div_ceil(COMMAND_BYTES));
        if self.kept.saturating_add(size) > MOST_KEPT {
            return;
        }
        self.kept = self.kept.saturating_add(size);
        match key {
            Known::Text(text) => {
                self.texts.insert(Box::from(text), made.clone());
            }
            Known::Def(n) => {
                self.by_def.insert(n, made.clone());
            }
        }
    }
}

/// The `n` of a `shape=def(n)` that names a stencil of the page.
fn def_stencil(b: &Builder, style: &Style) -> Option<usize> {
    def_ref(style.text(Key::Shape)?).filter(|n| b.stencils.defs.contains_key(n))
}

/// The family of the shape of `style`: the table's, and the stencil of a `shape=def(n)` that names one (S-R3).
pub(in crate::model) fn family(b: &Builder, style: &Style) -> Family {
    let family = Family::of(style.text(Key::Shape));
    if family == Family::Stand && def_stencil(b, style).is_some() { Family::Stencil } else { family }
}

/// What the stencil of `style` gave, decoding it if the page has not; `None` for a style that is no stencil.
fn find(b: &mut Builder, reading: &mut Reading<'_>, style: &Style) -> Result<Option<Arc<Decoded>>, DrawioError> {
    let Some(shape) = style.text(Key::Shape) else { return Ok(None) };
    if let Some(payload) = stencil_payload(shape) {
        // The text is hashed to be looked up.
        reading.charge(Unit::StyleBytes, u64::try_from(payload.len()).unwrap_or(u64::MAX))?;
        if let Some(found) = b.stencils.texts.get(payload) {
            return Ok(Some(found.clone()));
        }
        let made = Arc::new(read(reading, payload)?);
        b.stencils.keep(Known::Text(payload), &made);
        return Ok(Some(made));
    }
    let Some(n) = def_stencil(b, style) else { return Ok(None) };
    if let Some(found) = b.stencils.by_def.get(&n) {
        return Ok(Some(found.clone()));
    }
    let Some(payload) = b.stencils.defs.get(&n).cloned() else { return Ok(None) };
    let made = Arc::new(read(reading, &payload)?);
    b.stencils.keep(Known::Def(n), &made);
    Ok(Some(made))
}

/// The paths the stencil of a cell draws, or `None` when it is the stand-in; either way what it lost is counted, once for the shape.
pub(in crate::model) fn outline(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    cell: &Cell,
    ctx: &Ctx<'_>,
    flip: (bool, bool),
) -> Result<Option<Vec<Path>>, DrawioError> {
    let Some(found) = find(b, reading, ctx.style)? else { return Ok(None) };
    let label = &b.label;
    match found.as_ref() {
        Decoded::Read(drawing) => {
            reading.charge(Unit::ModelItems, drawing.cost)?;
            // The model's budget is checked before the rows are made, not after the shape holds them.
            let rows = drawing.figures.iter().fold(0usize, |n, f| n.saturating_add(f.figure.least_rows()));
            if !b.tally.fits(rows.saturating_mul(cost::OUTLINE_ROW_BYTES)) {
                return Err(DrawioError::too_much_memory(b.tally.max()));
            }
            if drawing.dropped {
                reading.note_lazy(warn::STENCIL_STYLE_DROPPED, || page_case(label, &cell.id));
            }
            Ok(Some(paths(drawing, ctx, flip)))
        }
        Decoded::Broken => {
            b.approx.add(STAND_NAME);
            Ok(None)
        }
        Decoded::TooLarge => {
            reading.note_lazy(warn::STENCIL_TOO_LARGE, || page_case(label, &cell.id));
            Ok(None)
        }
    }
}

/// The connection points of the shape of `style`: its own rows ([`Base::of`]), and when those are the standard four, the stencil's `connections` in their place.
pub(in crate::model) fn base(b: &mut Builder, reading: &mut Reading<'_>, style: &Style, connectable: Option<bool>) -> Result<Base, DrawioError> {
    let base = Base::of(style, connectable);
    if base != Base::Standard || family(b, style) != Family::Stencil {
        return Ok(base);
    }
    match find(b, reading, style)?.as_deref() {
        Some(Decoded::Read(drawing)) if !drawing.connections.is_empty() => Ok(Base::List(drawing.connections.clone())),
        _ => Ok(base),
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------------ decoding

/// The text of a stencil decoded and parsed (S-R14 to S-R16).
fn read(reading: &mut Reading<'_>, payload: &str) -> Result<Decoded, DrawioError> {
    let trimmed = trim_js(payload);
    reading.charge(Unit::Base64Chars, trimmed.len() as u64)?;
    let bytes = match base64_forgiving(trimmed) {
        Ok(bytes) => bytes,
        Err(decode::StepError::Invalid) => return Ok(Decoded::Broken),
        Err(decode::StepError::OutOfMemory) => return Err(DrawioError::out_of_memory()),
    };
    let cap = u64::try_from(reading.limits.max_stencil_bytes).unwrap_or(u64::MAX).saturating_mul(3);
    // No ratio: the cap is small, and every byte made is charged to the read's work.
    let held = inflate::Limits { max_out: cap, ratio: None };
    let mut work = Work::default();
    let first = inflate::raw(&bytes, &held, &mut work);
    let zlib = matches!(first, Err(InflateError::Damaged)) && bytes.first().zip(bytes.get(1)).is_some_and(|(a, c)| inflate::zlib_header(*a, *c));
    let result = if zlib { inflate::zlib(&bytes, &held, &mut work) } else { first };
    drop(bytes);
    reading.charge(Unit::Inflated, work.inflated)?;
    let inflated = match result {
        Ok(inflated) => inflated,
        Err(InflateError::TooLarge { .. } | InflateError::Ratio) => return Ok(Decoded::TooLarge),
        Err(InflateError::Damaged) => return Ok(Decoded::Broken),
        Err(InflateError::OutOfMemory) => return Err(DrawioError::out_of_memory()),
    };
    let text = match decode::decode_inflated(&inflated, reading) {
        Ok(stage) => stage.text,
        Err(Fail::Refused(e)) => return Err(e),
        Err(Fail::Undecodable { .. }) => return Ok(Decoded::Broken),
    };
    drop(inflated);
    if text.len() > reading.limits.max_stencil_bytes {
        return Ok(Decoded::TooLarge);
    }
    parse(reading, &text)
}

/// The XML of a stencil read.
fn parse(reading: &mut Reading<'_>, text: &str) -> Result<Decoded, DrawioError> {
    let limits = reading.limits;
    reading.charge(Unit::XmlBytes, text.len() as u64)?;
    let xml = XmlLimits {
        max_depth: limits.max_xml_depth,
        max_nodes: limits.max_stencil_elements.saturating_mul(ITEMS_PER_ELEMENT),
        max_attr_bytes: limits.max_stencil_bytes,
    };
    let mut work = Work::default();
    let parsed = parse_with_options(text.as_bytes(), &xml, ParseOptions::default(), &mut work);
    reading.charge(Unit::XmlEvents, work.xml_events)?;
    let root = match parsed {
        Ok(root) => root,
        Err(e @ XmlError::EntityRefused { .. }) => return Err(xml_refusal(&e)),
        Err(XmlError::TooManyNodes { .. } | XmlError::AttributeTooLarge { .. }) => return Ok(Decoded::TooLarge),
        Err(XmlError::Malformed { .. } | XmlError::TooDeep { .. }) => return Ok(Decoded::Broken),
    };
    if root.name != "shape" {
        return Ok(Decoded::Broken);
    }
    // The elements of the tree, one pass.
    let mut elements = 0usize;
    let mut stack: Vec<&El> = vec![&root];
    while let Some(el) = stack.pop() {
        elements = elements.saturating_add(1);
        if elements > limits.max_stencil_elements {
            return Ok(Decoded::TooLarge);
        }
        stack.extend(el.elements());
    }
    reading.charge(Unit::TreeNodes, u64::try_from(elements).unwrap_or(u64::MAX))?;
    Ok(read_shape(&root))
}

/// The number of an attribute, or `None` when it is missing or no finite decimal.
fn number(el: &El, name: &str) -> Option<f64> {
    el.attr(name).and_then(parse_decimal).filter(|n| n.is_finite())
}

/// A size of the root: `default` when missing, `None` when it is no size.
fn size(el: &El, name: &str) -> Option<f64> {
    let n = match el.attr(name) {
        None => 100.0,
        Some(text) => parse_decimal(text)?,
    };
    SIZE_RANGE.contains(&n).then_some(n)
}

/// The drawing of a `shape` element; `Broken` with no size, `TooLarge` when it would pass what a sheet holds.
fn read_shape(root: &El) -> Decoded {
    let (Some(w), Some(h)) = (size(root, "w"), size(root, "h")) else { return Decoded::Broken };
    let mut machine = Machine { w, h, ..Machine::default() };
    // A `strokewidth` of the root that is not the cell's own width, nor once it, is dropped too.
    if let Some(width) = root.attr("strokewidth")
        && width != "inherit"
        && parse_decimal(width) != Some(1.0)
    {
        machine.dropped = true;
    }
    for (name, background) in [("background", true), ("foreground", false)] {
        for part in root.elements().filter(|e| e.name == name) {
            for el in part.elements() {
                machine.element(el, background);
                if machine.too_large {
                    return Decoded::TooLarge;
                }
            }
        }
    }
    if let Some((figure, true)) = machine.waiting.take() {
        machine.push(figure, true, true);
    }
    if machine.too_large {
        return Decoded::TooLarge;
    }
    let mut connections = Vec::new();
    for constraint in root.elements().filter(|e| e.name == "connections").flat_map(El::elements).filter(|e| e.name == "constraint") {
        if connections.len() >= MOST_POINTS {
            break;
        }
        let (x, y) = (number(constraint, "x").unwrap_or(0.0), number(constraint, "y").unwrap_or(0.0));
        if x.abs() <= MOST_OUT && y.abs() <= MOST_OUT {
            connections.push(Cp { x, y, dx: 0.0, dy: 0.0 });
        }
    }
    let cost = machine.figures.iter().fold(0usize, |n, f| n.saturating_add(f.figure.held()).saturating_add(f.figure.rows()));
    Decoded::Read(Drawing {
        w,
        h,
        fixed: root.attr("aspect") == Some("fixed"),
        figures: machine.figures,
        connections,
        dropped: machine.dropped,
        cost: u64::try_from(cost).unwrap_or(u64::MAX),
    })
}

/// SVG's endpoint form of an arc as a centre and angles (SVG 2, the implementation notes of arcs), the radii scaled up when too small to reach. No division is by zero: the radii are
/// above 0 and the ends differ before any is made.
fn arc_form(from: P, rx: f64, ry: f64, rotation: f64, large: bool, sweep: bool, to: P) -> ArcForm {
    if from == to {
        return ArcForm::Nothing;
    }
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    // A radius that is 0 or no number.
    if rx.is_nan() || ry.is_nan() || rx <= 0.0 || ry <= 0.0 {
        return ArcForm::Line;
    }
    let phi = rotation.to_radians();
    let (cos, sin) = (phi.cos(), phi.sin());
    let (dx, dy) = ((from.0 - to.0) / 2.0, (from.1 - to.1) / 2.0);
    let (x1, y1) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let reach = (x1 / rx).powi(2) + (y1 / ry).powi(2);
    if reach > 1.0 {
        let grow = reach.sqrt();
        rx *= grow;
        ry *= grow;
    }
    let below = (rx * y1).powi(2) + (ry * x1).powi(2);
    if below.is_nan() || below <= 0.0 {
        return ArcForm::Line;
    }
    let above = (rx * ry).powi(2) - below;
    let mut factor = (above / below).max(0.0).sqrt();
    if large == sweep {
        factor = -factor;
    }
    let (cx1, cy1) = (factor * rx * y1 / ry, -factor * ry * x1 / rx);
    let centre = (cos * cx1 - sin * cy1 + (from.0 + to.0) / 2.0, sin * cx1 + cos * cy1 + (from.1 + to.1) / 2.0);
    let angle = |x: f64, y: f64| y.atan2(x);
    let start = angle((x1 - cx1) / rx, (y1 - cy1) / ry);
    let end = angle((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let mut turn = end - start;
    if sweep && turn < 0.0 {
        turn += TAU;
    } else if !sweep && turn > 0.0 {
        turn -= TAU;
    }
    let arc = ArcOf { centre, rx, ry, phi, start, sweep: turn };
    let finite = [centre.0, centre.1, rx, ry, start, turn].iter().all(|v| v.is_finite());
    if finite { ArcForm::Ellipse(arc) } else { ArcForm::Line }
}

/// The angle (`C`) and the ratio (`D`) of the ellipse that the arc is after the box has stretched and turned it: the principal axes of the image of its two half-axes (conjugate
/// diameters), the one nearest to x the first; and how the ratio, and the angle too, follow the box. `None` when it is too flat to be an arc.
fn axes(space: &Space, arc: &ArcOf) -> Option<(f64, Ratio)> {
    let (cos, sin) = (arc.phi.cos(), arc.phi.sin());
    let f = space.vector((arc.rx * cos, arc.rx * sin));
    let g = space.vector((-arc.ry * sin, arc.ry * cos));
    let dot = f.0 * g.0 + f.1 * g.1;
    let diff = (f.0 * f.0 + f.1 * f.1) - (g.0 * g.0 + g.1 * g.1);
    let t = 0.5 * (2.0 * dot).atan2(diff);
    let (c, s) = (t.cos(), t.sin());
    let mut first = (f.0 * c + g.0 * s, f.1 * c + g.1 * s);
    let mut second = (-f.0 * s + g.0 * c, -f.1 * s + g.1 * c);
    // An axis is the same turned a half: keep its angle in (-90, 90] degrees, then take the one nearer x as the first.
    let mut angle = first.1.atan2(first.0);
    if angle > FRAC_PI_2 {
        angle -= PI;
    } else if angle <= -FRAC_PI_2 {
        angle += PI;
    }
    if angle.abs() > FRAC_PI_4 {
        angle -= FRAC_PI_2.copysign(angle);
        std::mem::swap(&mut first, &mut second);
    }
    let (a, b) = (first.0.hypot(first.1), second.0.hypot(second.1));
    let d = a / b;
    if !(1.0 / MOST_RATIO..=MOST_RATIO).contains(&d) || !angle.is_finite() {
        return None;
    }
    let angle = if angle.abs() < 1.0e-9 { 0.0 } else { angle };
    let (width, height) = space.box_size();
    // A stencil that keeps its ratio is scaled alike both ways: its ellipses keep their angle and ratio.
    if space.fixed || width <= 0.0 || height <= 0.0 {
        return Some((angle, Ratio::Constant(d)));
    }
    // One that stretches: the ellipse as shares of the box, whose matrix is [[xx, xy], [xy, yy]], which a resize scales by the width and the height.
    let (fx, fy, gx, gy) = (f.0 / width, f.1 / height, g.0 / width, g.1 / height);
    let (xx, xy, yy) = (fx * fx + gx * gx, fx * fy + gx * gy, fy * fy + gy * gy);
    let (cross, aspect) = (xy / (xx * yy).sqrt(), (xx / yy).sqrt());
    if !cross.is_finite() || !aspect.is_finite() {
        return Some((angle, Ratio::Constant(d)));
    }
    if cross.abs() <= ALIGNED_CROSS {
        // Its axes are the box's at every size: the half-axes stretch with the sides.
        let (xs, ys) = (xx.sqrt(), yy.sqrt());
        return Some((0.0, Ratio::Sides(xs, ys, xs * width / (ys * height))));
    }
    Some((angle, Ratio::Tilted { aspect, cross, major: d >= 1.0, ratio: d }))
}

/// The rows of an arc from the pen `from`, as one row or two, or the lines it is when it is no arc.
fn arc_rows(space: &Space, rows: &mut Vec<FreeRow>, from: P, command: (f64, f64, f64, bool, bool), to: P) {
    let (rx, ry, rotation, large, sweep) = command;
    let arc = match arc_form(from, rx, ry, rotation, large, sweep, to) {
        ArcForm::Nothing => return,
        ArcForm::Line => return rows.push(FreeRow::Line(space.map(to))),
        ArcForm::Ellipse(arc) => arc,
    };
    // More than three quarters of the way, the ends come near one another: two rows keep the three points of each apart.
    let pieces: u32 = if arc.sweep.abs() > 1.5 * PI { 2 } else { 1 };
    let step = arc.sweep / f64::from(pieces);
    let limit = |p: P| (p.0.clamp(-MOST_OUT * space.w, MOST_OUT * space.w), p.1.clamp(-MOST_OUT * space.h, MOST_OUT * space.h));
    let flat = axes(space, &arc);
    for n in 1..=pieces {
        let begin = arc.start + step * f64::from(n - 1);
        let end = if n == pieces { to } else { limit(arc.at(arc.start + step * f64::from(n))) };
        let via = limit(arc.at(begin + step / 2.0));
        match flat {
            Some((angle, ratio)) => rows.push(FreeRow::Arc { to: space.map(end), via: space.map(via), angle, ratio }),
            None => {
                rows.push(FreeRow::Line(space.map(via)));
                rows.push(FreeRow::Line(space.map(end)));
            }
        }
    }
}

/// The rows of a `path`.
fn path_rows(space: &Space, commands: &[Command]) -> Vec<FreeRow> {
    let mut rows = Vec::new();
    // The pen and the start of the subpath; `None` until a `move`, before which nothing draws.
    let mut pen: Option<(P, P)> = None;
    for command in commands {
        if let Command::Move(p) = *command {
            rows.push(FreeRow::Move(space.map(p)));
            pen = Some((p, p));
            continue;
        }
        let Some((at, start)) = pen else { continue };
        let to = match *command {
            Command::Move(p) => p,
            Command::Line(p) => {
                rows.push(FreeRow::Line(space.map(p)));
                p
            }
            Command::Quad(c, p) => {
                rows.push(FreeRow::Quad { c: space.map(c), to: space.map(p) });
                p
            }
            Command::Curve(c1, c2, p) => {
                rows.push(FreeRow::Cubic { c1: space.map(c1), c2: space.map(c2), to: space.map(p) });
                p
            }
            Command::Arc { rx, ry, rotation, large, sweep, to } => {
                arc_rows(space, &mut rows, at, (rx, ry, rotation, large, sweep), to);
                to
            }
            Command::Close => {
                rows.push(FreeRow::Line(space.map(start)));
                start
            }
        };
        pen = Some((to, start));
    }
    rows
}

/// The rows of a rectangle, from its top-left corner and clockwise on the page.
fn rect_rows(space: &Space, x: f64, y: f64, w: f64, h: f64) -> Vec<FreeRow> {
    let corners = [(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)];
    corners.iter().enumerate().map(|(i, p)| if i == 0 { FreeRow::Move(space.map(*p)) } else { FreeRow::Line(space.map(*p)) }).collect()
}

/// The rows of a rounded rectangle, with the section's scale: four sides and four arcs of a circle in px, whose radius is `share` of the shorter side of the rectangle as the box
/// stretches it.
fn round_rows(space: &Space, x: f64, y: f64, w: f64, h: f64, share: f64) -> (Vec<FreeRow>, Scale) {
    let (w, h) = (w.abs(), h.abs());
    // The unit the radius is counted in: for a stencil that stretches, the shorter side of the rectangle in the box; for a fixed one, the stencil's own scale.
    let (scale, radius) = if space.fixed { (space.fixed_scale(), share * w.min(h)) } else { (space.scale(w / space.w, h / space.h), share) };
    let at = |p: P, du: f64, dv: f64| {
        let a = space.at(p);
        space.point(At { uu: a.uu + du * radius, uv: a.uv + dv * radius, ..a })
    };
    let k = FRAC_1_SQRT_2;
    let (right, bottom) = (x + w, y + h);
    let arc = |to: Pnt, via: Pnt| FreeRow::Arc { to, via, angle: 0.0, ratio: Ratio::Constant(1.0) };
    let rows = vec![
        FreeRow::Move(at((x, y), 1.0, 0.0)),
        FreeRow::Line(at((right, y), -1.0, 0.0)),
        arc(at((right, y), 0.0, 1.0), at((right, y), k - 1.0, 1.0 - k)),
        FreeRow::Line(at((right, bottom), 0.0, -1.0)),
        arc(at((right, bottom), -1.0, 0.0), at((right, bottom), k - 1.0, k - 1.0)),
        FreeRow::Line(at((x, bottom), 1.0, 0.0)),
        arc(at((x, bottom), 0.0, -1.0), at((x, bottom), 1.0 - k, k - 1.0)),
        FreeRow::Line(at((x, y), 0.0, 1.0)),
        arc(at((x, y), 1.0, 0.0), at((x, y), 1.0 - k, 1.0 - k)),
    ];
    (rows, scale)
}

/// The sections of a drawing in the box of a shape.
fn paths(drawing: &Drawing, ctx: &Ctx<'_>, flip: (bool, bool)) -> Vec<Path> {
    let space = Space::new(drawing, ctx, flip);
    let mut out = Vec::with_capacity(drawing.figures.len());
    for painted in &drawing.figures {
        let (rows, scale) = match &painted.figure {
            Figure::Path(commands) => (path_rows(&space, commands), space.fixed_scale()),
            Figure::Rect { x, y, w, h } => (rect_rows(&space, *x, *y, *w, *h), space.fixed_scale()),
            Figure::Round { x, y, w, h, share } => round_rows(&space, *x, *y, *w, *h, *share),
            Figure::Ellipse { x, y, w, h } => {
                let (cx, cy) = (x + w / 2.0, y + h / 2.0);
                let row = FreeRow::Ellipse { centre: space.map((cx, cy)), a: space.map((x + w, cy)), b: space.map((cx, *y)) };
                (vec![row], space.fixed_scale())
            }
        };
        if !rows.is_empty() {
            out.push(Path::free(painted.fill, painted.line, Free { scale, rows }));
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/figures/stencil/tests.rs"]
mod tests;
