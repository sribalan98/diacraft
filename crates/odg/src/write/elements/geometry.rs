//! A shape's outline written back: the `Geometry` sections of the model as the attribute that holds the outline in the file.
//!
//! `draw:points` of a polygon or a polyline ([`points_text`]), `svg:d` of a path ([`path_text`]), `draw:enhanced-path` of a custom shape of the file
//! ([`enhanced_path`], [`file_outline`]) and of a new one ([`new_outline`]: the sets of R30, the polylines, arcs and ellipses of R33, splines, and a
//! line with no end as what of it is on the page), and `draw:modifiers`, the values a handle drag changed, in their places. Every function gives the
//! text or the words of why not; none guesses.
mod glue_frame;
mod page_window;
mod run;
mod sec;
mod size;

use std::sync::Arc;

use diacraft_doc::{Cell, FormulaSlot, Row, Section, Sheet};
use diacraft_formula::Expr;
use diacraft_geom::kurbo::{Point, Rect, Size as CurveSize};
use diacraft_geom::{Bound, DrawStep, GeomRow, InfiniteLine, Nurbs, Polyline, build_row_draws, elliptical_arc};
use diacraft_sort::SharedSort as _;

use crate::read::elements::geometry::ViewBox;
use crate::read::values::names::Ns;
pub(crate) use glue_frame::GlueFrame;
pub(crate) use page_window::PageWindow;
use run::Run;
use sec::Sec;
use size::Size;

/// The most a coordinate or a modifier may be when it is written: the bound `points_text` always had (a row of `Width*1e300`
/// was written as `inf`).
const MOST: f64 = 1e15;

const WORDS_RANGE: &str = "a coordinate or a modifier too large to write (past 1e15, or not a number)";

const WORDS_FORM: &str = "an outline whose rows are not the plain lines and curves the reader reads from a file (a later version writes tier 2)";

// ---- the outline of a new custom shape: sets and arcs ------------------------------------------------------------------------------------

/// The view box a new custom shape's path is written in.
const VIEW: f64 = 21_600.0;

/// The most subpaths one outline writes: the reader makes a section of each and refuses a sheet at `MAX_SECTIONS_PER_SHEET - 4`, so a file with more is one it cannot read.
const MOST_SUBPATHS: usize = diacraft_doc::MAX_SECTIONS_PER_SHEET - 8;

/// The most rows an outline is written from (the second form of R30 writes each twice, and the reader spends a command on each).
const MOST_ROWS: usize = 100_000;

/// The multiplications the splines of an outline may spend for each row it may hold, and what is counted as a row of them.
const CURVE_WORK_A_ROW: u64 = 64;

const WORDS_TOO_MANY: &str = "an outline of more subpaths or rows than a file's reader reads in one shape";

const WORDS_POLYLINE: &str = "a polyline row whose A cell holds no POLYLINE of two types and finite pairs, of at most 50000 points";

/// The pieces of an ellipse written as curves: four a quarter turn (the table).
const ELLIPSE_PIECES: u32 = 16;

/// The most rows of a `Connection` section a save writes as glue points of the file (the engine's doubling stops at 256, a snap reads 256): a longer section is carried in DiaCraft's data
/// alone.
pub(crate) const MOST_GLUE_POINTS: usize = 4096;

/// The words of the refusal of a `draw:modifiers` that holds a modifier the reader reads as 0 (it is not a number) beside one the save writes.
const WORDS_MODIFIER_TEXT: &str = "a modifier of the file that is not a number is kept as it is written only when no other modifier is written (it reads as 0, and the text would not read back)";

/// What [`new_outline`] makes of the `Geometry` sections of a new custom shape.
#[derive(Debug)]
pub(crate) struct NewOutline {
    /// The text of `draw:enhanced-path`.
    pub path: String,
    /// The subpaths written, which the reader makes a section each of: what a program that rebuilds the shape from the path alone has.
    pub subpaths: usize,
    /// Whether the reader gives the model's own sections back from the path (the same rows, formulas, flags and numbers), so that none of them is tier 2.
    pub reader_form: bool,
    /// The rows looked at, for the work count of the save.
    pub rows: usize,
    /// Whether the sections a read makes of the path stand one for each of the model's, in order and by the model's numbers: a section a save does not carry is then read from the path as the
    /// model has it. Not so for a section written as more subpaths than one, or none, or for sets that change the sections' order.
    pub aligned: bool,
}

/// What a run draws after its start.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Line(Pt),
    /// A cubic Bézier curve, by its two control points and its end (`C`).
    Cubic {
        c1: Pt,
        c2: Pt,
        to: Pt,
    },
    /// A quadratic Bézier curve, by its control point and its end (`Q`).
    Quad {
        c: Pt,
        to: Pt,
    },
    /// `A` (counterclockwise as seen) or `W` (clockwise): the ellipse in the box `bx` (left, top, right, bottom), from the ray through `from` to the ray through `to`.
    Arc {
        ccw: bool,
        bx: [f64; 4],
        from: Pt,
        to: Pt,
    },
}

#[derive(Debug)]
enum Body {
    Runs(Vec<Run>),
    /// A whole ellipse: its centre and half-axes in the view box.
    Ellipse([f64; 4]),
}

/// What a section draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    /// Fills and strokes.
    Both,
    /// Fills and has no line.
    FillOnly,
    /// Strokes and does not fill.
    StrokeOnly,
    /// Draws nothing: `NoShow`, or neither fill nor line.
    Hidden,
}

/// A connection point as a glue point says it: its place as a share of the frame (`x` from the left, `y` from the bottom) and the way out its `DirX` and `DirY` give, `None` for none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GluePoint {
    pub x: f64,
    pub y: f64,
    pub way: Option<(f64, f64)>,
}

/// A point of the path in the view box, y down.
type Pt = (f64, f64);

/// A set of subpaths and the flags it ends with before `N`.
type Set = (Vec<String>, &'static str);

/// Whether the kept standard markup draws the flipped shape's own outline. The save check uses this when the reader's plain rectangle or ellipse
/// element record comes back as a custom shape. Read the actual path even when carried rows would give DiaCraft the original outline on reopening.
pub fn matches_flipped_outline(sheet: &Sheet, children: &diacraft_doc::Passthrough) -> bool {
    let Some((x, y)) = super::own::flips_of(sheet) else { return false };
    let (horizontal, vertical) = (x < 0.0, y < 0.0);
    if !horizontal && !vertical {
        return false;
    }
    let mut geometries = children.iter().filter_map(|p| match &p.node {
        diacraft_doc::RawNode::Element(el) if el.name.as_ref() == "draw:enhanced-geometry" => Some(el),
        _ => None,
    });
    let Some(el) = geometries.next() else { return false };
    let attrs = &el.attrs;
    // Only the writer's ordinary mirrored path. An additional effect or child could change what it draws.
    let only_path_attrs = attrs.len() <= 6
        && attrs.iter().all(|(name, _)| {
            matches!(
                name,
                "svg:viewBox" | "draw:type" | "draw:enhanced-path" | "draw:mirror-horizontal" | "draw:mirror-vertical" | "draw:text-rotate-angle"
            )
        });
    if geometries.next().is_some()
        || !el.children.is_empty()
        || !only_path_attrs
        || attrs.get("svg:viewBox") != Some("0 0 21600 21600")
        || attrs.get("draw:type") != Some("non-primitive")
        || attrs.get("draw:mirror-horizontal") != horizontal.then_some("true")
        || attrs.get("draw:mirror-vertical") != vertical.then_some("true")
        || attrs.get("draw:text-rotate-angle") != vertical.then_some("180")
    {
        return false;
    }
    // The plain shapes in question have one section of at most five rows. Bound the path reconstruction to that case.
    let mut sections = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    if sections.next().is_none_or(|s| s.rows.len() > 5) || sections.next().is_some() {
        return false;
    }
    new_outline(sheet).is_ok_and(|shape| attrs.get("draw:enhanced-path") == Some(shape.path.as_str()))
}

/// The `Geometry` sections of a sheet in the order of their `IX`.
fn geometry_sections(sheet: &Sheet) -> Vec<&Section> {
    let mut sections: Vec<&Section> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| &**s).collect();
    sections.shared_sort_by_key(|s| s.ix);
    sections
}

fn number(row: &Row, name: &str) -> Option<f64> {
    row.cells.get(name).and_then(|c| c.value.as_ref()?.number()).filter(|n| n.is_finite())
}

/// A number as the shortest decimal of at most six places, with no exponent and no `-0`.
pub(crate) fn num(v: f64) -> String {
    let r = (v * 1e6).round() / 1e6;
    if r == 0.0 { "0".to_owned() } else { format!("{r}") }
}

/// A point of a `Rel` row, as a share of the frame.
fn share_point(row: &Row) -> Option<(f64, f64)> {
    Some((number(row, "X")?, number(row, "Y")?))
}

fn view_point(vb: &ViewBox, (x, y): (f64, f64)) -> (f64, f64) {
    (vb.left + x * vb.width, vb.top + (1.0 - y) * vb.height)
}

/// Whether `v` is a number the writer writes: finite and within [`MOST`].
fn within(v: f64) -> bool {
    v.is_finite() && v.abs() <= MOST
}

/// The points of the one section of a polygon or polyline, in the view box `vb`, as the text of `draw:points`: integers in the element's own view
/// box, from the section's `RelMoveTo` and `RelLineTo` rows (a polygon's closing row left out). A point that does not fall on the integer grid of the
/// view box within 1E-6 of its width is refused in words; scaling the view box by a power of ten, which the table allows, is not written.
pub(crate) fn points_text(sheet: &Sheet, vb: &ViewBox, closed: bool) -> Result<String, &'static str> {
    let sections = geometry_sections(sheet);
    let [section] = sections.as_slice() else { return Err("a polygon or polyline whose outline is not one section") };
    let mut points: Vec<(f64, f64)> = Vec::new();
    for (i, row) in section.rows.iter().enumerate() {
        let wanted = if i == 0 { "RelMoveTo" } else { "RelLineTo" };
        if row.row_type.as_deref() != Some(wanted) {
            return Err(WORDS_FORM);
        }
        points.push(share_point(row).ok_or("an outline row that holds no number")?);
    }
    // A polygon's last row goes back to its first point, which `draw:points` leaves implicit.
    if closed && points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    let mut text = String::new();
    for p in points {
        let (x, y) = view_point(vb, p);
        let (rx, ry) = (x.round(), y.round());
        let tolerance = 1e-6 * vb.width.max(vb.height);
        if (x - rx).abs() > tolerance || (y - ry).abs() > tolerance || rx.abs() > MOST || ry.abs() > MOST {
            return Err("a point that does not fall on the integer grid of the view box (the view box is not scaled by a save yet)");
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&format!("{},{}", num(rx), num(ry)));
    }
    Ok(text)
}

/// The sections of a path as the text of `svg:d`, in the view box `vb`: `M`, `L`, `C`, `Q` and `Z`, in the element's own view box, which stays. A
/// section that ends where it began closes with `Z`, so that the reader finds it closed again.
pub(crate) fn path_text(sheet: &Sheet, vb: &ViewBox) -> Result<String, &'static str> {
    let mut d = String::new();
    for section in geometry_sections(sheet) {
        let rows: Vec<&Row> = section.rows.iter().map(|r| &**r).collect();
        let start = rows.first().and_then(|r| share_point(r));
        let mut last = start;
        for (i, row) in rows.iter().enumerate() {
            let kind = row.row_type.as_deref().unwrap_or_default();
            let point = |a: &str, b: &str| -> Result<(f64, f64), &'static str> {
                let p = (number(row, a).ok_or("an outline row that holds no number")?, number(row, b).ok_or("an outline row that holds no number")?);
                let (x, y) = view_point(vb, p);
                if !within(x) || !within(y) {
                    return Err(WORDS_RANGE);
                }
                Ok((x, y))
            };
            let at = |p: (f64, f64)| format!("{} {}", num(p.0), num(p.1));
            let end = share_point(row).ok_or("an outline row that holds no number")?;
            // A section begins with its move: a path that began with a line would read with no first point.
            if i == 0 && kind != "RelMoveTo" {
                return Err(WORDS_FORM);
            }
            let closes = kind == "RelLineTo" && Some(end) == start && i + 1 == rows.len();
            match (i, kind) {
                (0, "RelMoveTo") => d.push_str(&format!("{}M {}", if d.is_empty() { "" } else { " " }, at(point("X", "Y")?))),
                (_, "RelLineTo") if closes => d.push_str(" Z"),
                (_, "RelLineTo") => d.push_str(&format!(" L {}", at(point("X", "Y")?))),
                (_, "RelCubBezTo") => {
                    d.push_str(&format!(" C {} {} {}", at(point("A", "B")?), at(point("C", "D")?), at(point("X", "Y")?)));
                }
                (_, "RelQuadBezTo") => d.push_str(&format!(" Q {} {}", at(point("A", "B")?), at(point("X", "Y")?))),
                _ => return Err(WORDS_FORM),
            }
            last = Some(end);
        }
        // The reader makes an open subpath of a path unfilled, and a closed one filled: the flag must be what it would read.
        let open = last != start;
        let no_fill = section.cells.get("NoFill").and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0) == 1.0;
        if open != no_fill && !rows.is_empty() {
            return Err("a section whose fill flag is not what its form, open or closed, gives when it is read");
        }
        if ["NoLine", "NoShow"].iter().any(|f| section.cells.get(*f).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0) == 1.0) {
            return Err("a section that has no line or is not shown (its form is tier 2, which a later version writes)");
        }
    }
    if d.is_empty() { Err("an outline with no row") } else { Ok(d) }
}

/// What a cell's formula and value say as a share of the frame along one axis (`size` is the shape's `Width` or `Height`, `axis` the name `Width` or
/// `Height`): the constant 0, the bare name, or the name times a number: the forms DiaCraft's basic shapes use. `None` for any other.
fn share_of(cell: Option<&Cell>, axis: &str) -> Option<f64> {
    let cell = cell?;
    match cell.formula.text() {
        None => cell.value.as_ref()?.number().filter(|n| *n == 0.0).map(|_| 0.0),
        Some(f) if f == axis => Some(1.0),
        Some(f) => f.strip_prefix(axis)?.strip_prefix('*')?.parse::<f64>().ok().filter(|k| k.is_finite()),
    }
}

/// The text of `draw:enhanced-path` of a shape whose rows are the plain outline of DiaCraft's basic shapes, or the words of why it is not: a
/// `MoveTo` and `LineTo` outline in the forms the basic shapes use, or a lone `Ellipse` in the form of V50, as `M`, `L`, `Z` and `U` in the 21600
/// view box. Any other row is refused in words: its form is tier 2. It writes only what the reader gives back as the same rows.
pub(crate) fn enhanced_path(sheet: &Sheet) -> Result<String, &'static str> {
    let sections = geometry_sections(sheet);
    if sections.is_empty() {
        return Err("a custom shape with no geometry");
    }
    let mut out = String::new();
    for section in &sections {
        if ["NoFill", "NoLine", "NoShow"].iter().any(|f| section.cells.get(*f).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0) == 1.0) {
            return Err("a section that is not filled, not stroked or not shown (a later version writes its sets)");
        }
        let rows: Vec<&Row> = section.rows.iter().map(|r| &**r).collect();
        // An ellipse: one row in the form of V50.
        if let [row] = rows.as_slice()
            && row.row_type.as_deref() == Some("Ellipse")
        {
            let forms = [("X", "Width*0.5"), ("Y", "Height*0.5"), ("A", "Width"), ("B", "Height*0.5"), ("C", "Width*0.5"), ("D", "Height")];
            if forms.iter().all(|(name, f)| row.cells.get(*name).and_then(|c| c.formula.text()) == Some(*f)) {
                out.push_str("U 10800 10800 10800 10800 0 360 ");
                continue;
            }
            return Err(WORDS_FORM);
        }
        let mut points: Vec<(f64, f64)> = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let wanted = if i == 0 { "MoveTo" } else { "LineTo" };
            if row.row_type.as_deref() != Some(wanted) {
                return Err(WORDS_FORM);
            }
            let x = share_of(row.cells.get("X"), "Width").ok_or(WORDS_FORM)?;
            let y = share_of(row.cells.get("Y"), "Height").ok_or(WORDS_FORM)?;
            let (px, py) = (x * 21600.0, (1.0 - y) * 21600.0);
            if !within(px) || !within(py) {
                return Err(WORDS_RANGE);
            }
            points.push((px, py));
        }
        let Some(first) = points.first().copied() else { return Err("a section with no row") };
        out.push_str(&format!("M {} {}", num(first.0), num(first.1)));
        if points.len() > 1 {
            out.push_str(" L");
            for p in &points[1..] {
                out.push_str(&format!(" {} {}", num(p.0), num(p.1)));
            }
        }
        if points.len() > 1 && points.last() == Some(&first) {
            out.push_str(" Z");
        }
        out.push(' ');
    }
    out.push('N');
    Ok(out)
}

/// Whether a cell's formula names a cell other than the shape's own size along `axis` (or calls a function): a formula that is neither a share of the size nor one of the
/// equation forms (a length beside the size), which a later version writes as an equation.
fn names_another(cell: &Cell, axis: &str) -> bool {
    let FormulaSlot::Local(formula) = &cell.formula else { return false };
    let Ok(ast) = &formula.ast else { return false };
    let mut stack: Vec<&Expr> = vec![ast];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => {
                let own = matches!(r.path.as_slice(), [s] if s.name.eq_ignore_ascii_case(axis) && s.index.is_none());
                if !r.qualifiers.is_empty() || !own {
                    return true;
                }
            }
            Expr::Call(_) => return true,
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            _ => {}
        }
    }
    false
}

/// A coordinate as a share of the frame, and whether the reader reproduces its formula.
/// Zero, the axis and the axis times a numeric factor give their shares directly. A reference to another cell
/// or a function uses the cached value at the written size. A length offset needs an equation and is refused.
fn coordinate(cell: Option<&Cell>, axis: &str, size: &Size) -> Result<(f64, bool), &'static str> {
    if let Some(k) = share_of(cell, axis) {
        let plain = cell.and_then(|c| c.formula.text()) == crate::read::values::cells::share_text(axis, k).as_deref();
        return Ok((k, plain));
    }
    let cell = cell.ok_or(WORDS_FORM)?;
    // These spell the same shares, but the reader rebuilds different formula text.
    // Keep the original rows beside the displayed path.
    let formula = cell.formula.text().unwrap_or_default();
    if formula == "0" {
        return Ok((0.0, false));
    }
    if let Some(factor) = formula.strip_prefix(axis).and_then(|f| f.strip_prefix("*(")).and_then(|f| f.strip_suffix(')'))
        && let Ok(k) = factor.parse::<f64>()
    {
        return k.is_finite().then_some((k, false)).ok_or(WORDS_RANGE);
    }
    if !size.by_value && !names_another(cell, axis) {
        return Err(WORDS_FORM);
    }
    let extent = size.along(axis).ok_or(WORDS_FORM)?;
    let value = cell.value.as_ref().and_then(|v| v.number()).filter(|v| v.is_finite()).ok_or(WORDS_FORM)?;
    Ok((value / extent, false))
}

/// A point at the shares (`x`, `y`) of the frame in the view box, refused past what is written.
fn view((x, y): (f64, f64)) -> Result<Pt, &'static str> {
    let p = (x * VIEW, (1.0 - y) * VIEW);
    if within(p.0) && within(p.1) { Ok(p) } else { Err(WORDS_RANGE) }
}

/// The first `draw:text-areas` rectangle (odg-shapes R32, reader-defaults R12) of a new shape with an explicitly sized,
/// turned text block. Its coordinates describe the block *before* the text turn. Horizontal lines may therefore extend
/// beyond the view box. The shape's mirrors also mirror its text area, so these coordinates stay in the shape's axes.
/// The original cells and formulas travel beside this rectangle at the saved size.
pub(crate) fn rotated_text_area(sheet: &Sheet) -> Option<String> {
    let length = |name: &str| sheet.cell(name)?.value.as_ref()?.number().filter(|v| v.is_finite());
    if length("TxtAngle")? == 0.0 {
        return None;
    }
    text_area(sheet)
}

/// **The text block of a group's face as its `draw:text-areas`**: [`text_area`]'s rectangle, for a block of a size and a place of its own, and none for one
/// that is the whole frame (the block of a sheet that holds none of the four cells, or whose cells give the frame), which a custom shape has with no attribute. A face holds no DiaCraft data of
/// its block: the group's entry and its master carry the cells, and the attribute is how another program sets the words where DiaCraft does.
pub(crate) fn face_text_area(sheet: &Sheet) -> Option<String> {
    let length = |name: &str| sheet.cell(name)?.value.as_ref()?.number().filter(|v| v.is_finite());
    let (w, h) = (length("Width")?, length("Height")?);
    let whole = [("TxtWidth", w), ("TxtHeight", h), ("TxtPinX", w * 0.5), ("TxtPinY", h * 0.5)];
    if whole.iter().all(|(name, at)| length(name).is_none_or(|v| (v - at).abs() <= 1e-9)) {
        return None;
    }
    text_area(sheet)
}

/// **The path a save writes for a custom shape of the file whose outline changed, and whether the reader gives the model's sections back from it**: the plain path of DiaCraft's
/// basic shapes ([`enhanced_path`]) while the rows are its forms; else the path with the sets of R30 and the arcs of R33 ([`new_outline`]: a section not filled, not stroked or not shown, as an org
/// chart family hides a member's outline); else the path drawn by the rows' values ([`drawn_outline`]: a coordinate or a flag a formula gives). A path the reader does not give the rows back from
/// leaves them to DiaCraft's data on the shape's style (`compare.rs`, the shape's tier 2). The words of the plain path's refusal when none can be made.
pub(crate) fn file_outline(sheet: &Sheet) -> Result<(String, bool), &'static str> {
    file_outline_on(sheet, None)
}

/// [`file_outline`] of a shape that stands as `window` says, so that a line with no end is written as what of it is on the page.
pub(crate) fn file_outline_on(sheet: &Sheet, window: Option<PageWindow>) -> Result<(String, bool), &'static str> {
    written_outline(sheet, window).map(|outline| (outline.path, outline.reader_form))
}

/// [`file_outline_on`] with what is known of the path: its subpaths and whether they stand for the model's sections. (The plain path's do, and are not counted.)
pub(crate) fn written_outline(sheet: &Sheet, window: Option<PageWindow>) -> Result<NewOutline, &'static str> {
    match enhanced_path(sheet) {
        Ok(path) => Ok(NewOutline { path, subpaths: 0, reader_form: true, rows: 0, aligned: true }),
        Err(plain) => outline_on(sheet, window).map_err(|_| plain),
    }
}

/// **A path of the 21600 box as the same path in the view box `vb`** (an outline edited in a custom shape whose element keeps its own `svg:viewBox`): each point of `M`, `L`, `C`,
/// `Q`, `A` and `W` is mapped, and of `U` its centre (a point) and its radii (lengths); its two angles stay. `Z`, `N`, `F` and `S` hold no numbers. `None` for a path of any other command or of numbers
/// that do not fit one, which the writer makes none of.
pub(crate) fn in_view_box(path: &str, vb: &ViewBox) -> Option<String> {
    let (kx, ky) = (vb.width / VIEW, vb.height / VIEW);
    let mut out = String::with_capacity(path.len());
    let mut command = "";
    // The place of the number in the command's group: x and y alternate for points, and `U` has six numbers a group.
    let mut at = 0usize;
    for token in path.split_ascii_whitespace() {
        let text = match token {
            "M" | "L" | "C" | "Q" | "A" | "W" | "U" | "Z" | "N" | "F" | "S" => {
                command = token;
                at = 0;
                token.to_owned()
            }
            _ => {
                let v: f64 = token.parse().ok().filter(|v: &f64| v.is_finite())?;
                let mapped = match command {
                    "M" | "L" | "C" | "Q" | "A" | "W" => {
                        if at.is_multiple_of(2) {
                            vb.left + v * kx
                        } else {
                            vb.top + v * ky
                        }
                    }
                    "U" => match at % 6 {
                        0 => vb.left + v * kx,
                        1 => vb.top + v * ky,
                        2 => v * kx,
                        3 => v * ky,
                        _ => v,
                    },
                    _ => return None,
                };
                at = at.checked_add(1)?;
                num(mapped)
            }
        };
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&text);
    }
    Some(out)
}

/// The rectangle of a sheet's text block in its view box (`0 0 21600 21600`), as `draw:text-areas` holds it: the block's size and pin, its local pin at its middle. `None` for a
/// block whose cells are not numbers above 0, whose local pin is elsewhere, or that falls outside what view coordinates hold.
fn text_area(sheet: &Sheet) -> Option<String> {
    let length = |name: &str| sheet.cell(name)?.value.as_ref()?.number().filter(|v| v.is_finite());
    let (w, h) = (length("Width")?, length("Height")?);
    let (tw, th) = (length("TxtWidth")?, length("TxtHeight")?);
    let (cx, cy) = (length("TxtPinX")?, length("TxtPinY")?);
    if w <= 0.0 || h <= 0.0 || tw <= 0.0 || th <= 0.0 {
        return None;
    }
    // ODF rotates the rectangle about its centre. Other local pins keep their existing extension representation.
    // Defaults each missing local pin to half its extent. Cached lengths may be rounded to nine decimal places.
    for (name, centre) in [("TxtLocPinX", tw * 0.5), ("TxtLocPinY", th * 0.5)] {
        if sheet.cell(name).is_some() && (length(name)? - centre).abs() > 1e-9 {
            return None;
        }
    }
    // Leave a block outside the view-coordinate budget in its original cells, as for an unrepresentable glue point.
    let (left, top) = view(((cx - tw * 0.5) / w, (cy + th * 0.5) / h)).ok()?;
    let (right, bottom) = view(((cx + tw * 0.5) / w, (cy - th * 0.5) / h)).ok()?;
    if right - left < 1e-6 || bottom - top < 1e-6 {
        return None;
    }
    Some(format!("{} {} {} {}", num(left), num(top), num(right), num(bottom)))
}

/// `NoFill`, `NoLine` and `NoShow` of a section, and whether the reader gives the section's cells back as they are: no cell beside the flags and the two the reader never makes
/// (`NoSnap` and `NoQuickDrag`, which the constant 0 stands for), each a plain 0 or 1 with no formula, and at most one of the three set (a path says "not filled and not stroked" as
/// `NoShow`).
fn flags_of(section: &Section) -> ([bool; 3], bool) {
    let mut set = [false; 3];
    let mut exact = true;
    for (name, cell) in section.cells.iter() {
        let value = cell.value.as_ref().and_then(|v| v.number()).filter(|v| v.is_finite());
        let plain = matches!(cell.formula, FormulaSlot::Absent) && cell.extra.is_none() && cell.raw.is_empty();
        let at = match name.as_str() {
            "NoFill" => 0,
            "NoLine" => 1,
            "NoShow" => 2,
            "NoSnap" | "NoQuickDrag" => {
                exact &= plain && value == Some(0.0);
                continue;
            }
            _ => {
                exact = false;
                continue;
            }
        };
        if let Some(slot) = set.get_mut(at) {
            *slot = value.is_some_and(|v| v != 0.0);
        }
        exact &= plain && matches!(value, Some(v) if v == 0.0 || v == 1.0);
    }
    (set, exact && set.iter().filter(|s| **s).count() <= 1)
}

/// The circle through the pen `p0` and `p1` that a bow `bow` bends the chord to (`ArcTo`: the bow is how far the arc's middle stands from the chord's, to the right of the
/// way when it is above 0 in the sign gives, counterclockwise as seen), in the units of the points. `None` when the arc is its chord.
fn sagitta_circle(p0: Pt, p1: Pt, bow: f64) -> Option<(Pt, Pt, bool)> {
    let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
    let chord = dx.hypot(dy);
    if !bow.is_finite() || !chord.is_finite() || chord <= 0.0 || bow.abs() <= 1e-9 * chord {
        return None;
    }
    // The unit normal to the right of the way, and how far along it the centre is from the chord's middle.
    let (nx, ny) = (dy / chord, -dx / chord);
    let along = (bow * bow - chord * chord / 4.0) / (2.0 * bow);
    let radius = (chord * chord / 4.0 + bow * bow) / (2.0 * bow.abs());
    let centre = (p0.0 + dx / 2.0 + nx * along, p0.1 + dy / 2.0 + ny * along);
    (centre.0.is_finite() && centre.1.is_finite() && radius.is_finite()).then_some((centre, (radius, radius), bow > 0.0))
}

/// The ellipse with its axes along the frame's, `d` the length of the one along x over the one along y, through `p0`, `p1` and `p2` (`EllipticalArcTo` with `C` 0): the three
/// points with each x divided by `d` are on a circle, and the ellipse is that circle stretched by `d` along x. Its centre, its half-axes, and whether `p0` to `p2` through `p1` goes
/// counterclockwise as seen. `None` when the points are on a line (the row then draws its chord).
fn ellipse_through(p0: Pt, p1: Pt, p2: Pt, d: f64) -> Option<(Pt, Pt, bool)> {
    let (b, c) = ((p1.0 / d - p0.0 / d, p1.1 - p0.1), (p2.0 / d - p0.0 / d, p2.1 - p0.1));
    let det = 2.0 * (b.0 * c.1 - b.1 * c.0);
    if !det.is_finite() || det.abs() <= 1e-9 * b.0.hypot(b.1) * c.0.hypot(c.1) {
        return None;
    }
    let (b2, c2) = (b.0 * b.0 + b.1 * b.1, c.0 * c.0 + c.1 * c.1);
    let (ux, uy) = ((c.1 * b2 - b.1 * c2) / det, (b.0 * c2 - c.0 * b2) / det);
    let radius = ux.hypot(uy);
    let centre = ((p0.0 / d + ux) * d, p0.1 + uy);
    (centre.0.is_finite() && centre.1.is_finite() && radius.is_finite() && radius > 0.0).then_some((centre, (radius * d, radius), det > 0.0))
}

/// An arc row as the piece the path draws, and the shares its end is at: `A` or `W` on the ellipse's box with the pen and the end as the two rays (the table; drawn exactly at the size
/// written), or the chord when the three points are on a line. `ArcTo` is a circle by its bow and `EllipticalArcTo` an ellipse by its middle point and its ratio; an
/// `EllipticalArcTo` whose `C` is not 0, or whose `D` is not above 0, is refused (a later version writes it as curves).
fn arc_piece(row: &Row, by_bow: bool, pen: (f64, f64), size: &Size) -> Result<(Piece, (f64, f64)), &'static str> {
    let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
    let end = (coordinate(row.cells.get("X"), "Width", size)?.0, coordinate(row.cells.get("Y"), "Height", size)?.0);
    let (from_v, to_v) = (view(pen)?, view(end)?);
    let inches = |p: (f64, f64)| (p.0 * w, p.1 * h);
    let found = if by_bow {
        sagitta_circle(inches(pen), inches(end), number(row, "A").ok_or(WORDS_FORM)?)
    } else {
        let via = (coordinate(row.cells.get("A"), "Width", size)?.0, coordinate(row.cells.get("B"), "Height", size)?.0);
        let (c, d) = (number(row, "C").ok_or(WORDS_FORM)?, number(row, "D").ok_or(WORDS_FORM)?);
        if c.abs() > 1e-9 || !d.is_finite() || d <= 0.0 {
            return Err(WORDS_FORM);
        }
        ellipse_through(inches(pen), inches(via), inches(end), d)
    };
    let Some((centre, (rx, ry), ccw)) = found else { return Ok((Piece::Line(to_v), end)) };
    let bx = [(centre.0 - rx) / w * VIEW, (1.0 - (centre.1 + ry) / h) * VIEW, (centre.0 + rx) / w * VIEW, (1.0 - (centre.1 - ry) / h) * VIEW];
    if !bx.iter().all(|v| within(*v)) {
        return Err(WORDS_RANGE);
    }
    Ok((Piece::Arc { ccw, bx, from: from_v, to: to_v }, end))
}

/// An `Ellipse` row as the whole ellipse in the view box: `U` where its axes are along the frame's, whichever of its two points is on the level one, and else the cubic curves of the
/// table ([`ellipse_run`]); a row of no size along an axis is written as the curves too (the formula of is followed). Whether it is DiaCraft's own form,
/// which the reader gives back as the same row.
fn ellipse_body(row: &Row, size: &Size) -> Result<(Body, bool), &'static str> {
    let forms = [("X", "Width*0.5"), ("Y", "Height*0.5"), ("A", "Width"), ("B", "Height*0.5"), ("C", "Width*0.5"), ("D", "Height")];
    let own = forms.iter().all(|(name, f)| row.cells.get(*name).and_then(|c| c.formula.text()) == Some(*f));
    let get = |name: &str, axis: &str| coordinate(row.cells.get(name), axis, size).map(|(k, _)| k);
    let (x, y) = (get("X", "Width")?, get("Y", "Height")?);
    let (a, b, c, d) = (get("A", "Width")?, get("B", "Height")?, get("C", "Width")?, get("D", "Height")?);
    let same = |p: f64, q: f64| (p - q).abs() <= 1e-9;
    // The first point on the level axis and the second on the upright one, or the other way round.
    let along = if same(b, y) && same(c, x) {
        Some(((a - x).abs(), (d - y).abs()))
    } else if same(a, x) && same(d, y) {
        Some(((c - x).abs(), (b - y).abs()))
    } else {
        None
    };
    let centre = view((x, y))?;
    let Some((rx, ry)) = along.filter(|(rx, ry)| *rx > 1e-9 && *ry > 1e-9) else {
        return Ok((Body::Runs(vec![ellipse_run(centre, view((a, b))?, view((c, d))?)?]), false));
    };
    let radii = (rx * VIEW, ry * VIEW);
    if !within(radii.0) || !within(radii.1) {
        return Err(WORDS_RANGE);
    }
    Ok((Body::Ellipse([centre.0, centre.1, radii.0, radii.1]), own))
}

/// The ellipse of centre `centre` through `first` and `second`, the ends of two conjugate half-diameters (a map of the frame keeps them so), all points of the view box:
/// cubic curves from `first` towards `second` and back to it, with arms of 4/3 tan(step/4) of the ellipse's own derivative.
fn ellipse_run(centre: Pt, first: Pt, second: Pt) -> Result<Run, &'static str> {
    let (u, v) = ((first.0 - centre.0, first.1 - centre.1), (second.0 - centre.0, second.1 - centre.1));
    let step = std::f64::consts::TAU / f64::from(ELLIPSE_PIECES);
    let arm = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |t: f64| (centre.0 + u.0 * t.cos() + v.0 * t.sin(), centre.1 + u.1 * t.cos() + v.1 * t.sin());
    let way = |t: f64| (v.0 * t.cos() - u.0 * t.sin(), v.1 * t.cos() - u.1 * t.sin());
    let held = |p: Pt| if within(p.0) && within(p.1) { Ok(p) } else { Err(WORDS_RANGE) };
    let mut pieces = Vec::new();
    let mut from = first;
    for k in 1..=ELLIPSE_PIECES {
        let (t0, t1) = (step * (f64::from(k) - 1.0), step * f64::from(k));
        let to = if k == ELLIPSE_PIECES { first } else { held(at(t1))? };
        let (d0, d1) = (way(t0), way(t1));
        pieces.push(Piece::Cubic { c1: held((from.0 + arm * d0.0, from.1 + arm * d0.1))?, c2: held((to.0 - arm * d1.0, to.1 - arm * d1.1))?, to });
        from = to;
    }
    Ok(Run { start: first, pieces })
}

/// The share of the frame an end cell (`X`, `Y`) of a `PolylineTo` row is at: its formula as [`coordinate`] reads it, and a cell with no formula of its own as the length in the shape's frame it
/// holds, over the shape's size (a vertex of a constructor that says lengths is written the same way, so that a row of lengths is written whole).
fn polyline_end(cell: Option<&Cell>, axis: &str, size: &Size) -> Result<f64, &'static str> {
    coordinate(cell, axis, size).map(|(share, _)| share).or_else(|words| {
        let length = cell.filter(|c| !matches!(c.formula, FormulaSlot::Local(_))).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite());
        length.zip(size.along(axis)).map(|(v, extent)| v / extent).ok_or(words)
    })
}

/// The lines of a `PolylineTo` row, added to `run`: one to each vertex of the `POLYLINE` of its `A` cell in turn, a share of the frame along an axis whose type is 0
/// and else a length in the shape's frame, and one to the row's end (`X`, `Y`). Gives the shares the end is at. Each vertex counts as a row of the outline (`rows_seen`).
fn polyline_to(row: &Row, size: &Size, rows_seen: &mut usize, run: &mut Run) -> Result<(f64, f64), &'static str> {
    let text = row.cells.get("A").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
    let polyline = Polyline::from_text(text).map_err(|_| WORDS_POLYLINE)?;
    *rows_seen = rows_seen.saturating_add(polyline.points.len());
    if *rows_seen > MOST_ROWS {
        return Err(WORDS_TOO_MANY);
    }
    let share = |v: f64, is_share: bool, axis: &str| if is_share { Some(v) } else { size.along(axis).map(|extent| v / extent) };
    run.pieces.reserve(polyline.points.len().saturating_add(1));
    for &(x, y) in &polyline.points {
        let (x, y) = (share(x, polyline.x_is_share, "Width"), share(y, polyline.y_is_share, "Height"));
        let (Some(x), Some(y)) = (x, y) else { return Err(WORDS_FORM) };
        run.pieces.push(Piece::Line(view((x, y))?));
    }
    let end = (polyline_end(row.cells.get("X"), "Width", size)?, polyline_end(row.cells.get("Y"), "Height", size)?);
    let at = view(end)?;
    // An end that goes back to where the run began closes it: the share of a length is a rounding away from the share the run starts at, which `Z` would not be written for.
    let at = if (at.0 - run.start.0).abs() <= 1e-6 && (at.1 - run.start.1).abs() <= 1e-6 { run.start } else { at };
    run.pieces.push(Piece::Line(at));
    Ok(end)
}

/// A curve row in shares of the frame added to `run` from the pen at the shares `pen`, and the shares its end is at: `RelCubBezTo` (`X`, `Y` the end, `A`, `B` and `C`, `D` the control points) and
/// `RelQuadBezTo` (`A`, `B` the control point) as they are, and `RelEllipticalArcTo` (`A`, `B` a point on the arc, `C` the turn of its axes, `D` their ratio) as an `A` or `W` arc where `C`
/// is 0 and else as cubic curves, four for each quarter turn (the table).
fn rel_curve(row: &Row, kind: &str, pen: (f64, f64), size: &Size, rows_seen: &mut usize, run: &mut Run) -> Result<(f64, f64), &'static str> {
    let get = |name: &str| number(row, name).ok_or(WORDS_FORM);
    let end = (get("X")?, get("Y")?);
    let to = view(end)?;
    match kind {
        "RelCubBezTo" => {
            run.pieces.push(Piece::Cubic { c1: view((get("A")?, get("B")?))?, c2: view((get("C")?, get("D")?))?, to });
        }
        "RelQuadBezTo" => run.pieces.push(Piece::Quad { c: view((get("A")?, get("B")?))?, to }),
        _ => {
            let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
            let via = (get("A")?, get("B")?);
            let (turn, ratio) = (get("C")?, get("D")?);
            if ratio <= 0.0 {
                return Err(WORDS_FORM);
            }
            let inches = |p: (f64, f64)| (p.0 * w, p.1 * h);
            if turn.abs() <= 1e-9 {
                let piece = ellipse_piece(inches(pen), inches(via), inches(end), ratio, (w, h), (view(pen)?, to))?;
                run.pieces.push(piece);
            } else {
                let at = |p: (f64, f64)| Point::new(p.0, p.1);
                match elliptical_arc(at(inches(pen)), at(inches(via)), at(inches(end)), turn, ratio) {
                    Ok(arc) => {
                        let pieces = turned_arc_pieces(&arc, (w, h), to)?;
                        *rows_seen = rows_seen.saturating_add(pieces.len());
                        if *rows_seen > MOST_ROWS {
                            return Err(WORDS_TOO_MANY);
                        }
                        run.pieces.extend(pieces);
                    }
                    // The renderer draws such an arc as its chord.
                    Err(_) => run.pieces.push(Piece::Line(to)),
                }
            }
        }
    }
    Ok(end)
}
/// The cubic curves of an arc of a turned ellipse (frame inches, y up) in the view box, ending at `end`: pieces of at most an eighth of a turn, each with arms of 4/3 tan(step/4) of the
/// ellipse's own derivative.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, reason = "count clamped to 1 to 64, k below, exact")]
fn turned_arc_pieces(arc: &diacraft_geom::EllipseArc, (w, h): (f64, f64), end: Pt) -> Result<Vec<Piece>, &'static str> {
    use std::f64::consts::FRAC_PI_4;
    let (sin, cos) = arc.rotation.sin_cos();
    let (rx, ry) = (arc.radii.x, arc.radii.y);
    let turned = |x: f64, y: f64| (cos * x - sin * y, sin * x + cos * y);
    let point = |t: f64| {
        let (dx, dy) = turned(rx * t.cos(), ry * t.sin());
        (arc.center.x + dx, arc.center.y + dy)
    };
    let derivative = |t: f64| turned(-rx * t.sin(), ry * t.cos());
    let count = (arc.sweep.abs() / (FRAC_PI_4 / 2.0) - 1e-9).ceil().clamp(1.0, 64.0) as usize;
    let step = arc.sweep / count as f64;
    let arm = 4.0 / 3.0 * (step / 4.0).tan();
    let mut out = Vec::with_capacity(count);
    for k in 0..count {
        let (t0, t1) = (arc.start_angle + step * k as f64, arc.start_angle + step * (k + 1) as f64);
        let (p0, p1, d0, d1) = (point(t0), point(t1), derivative(t0), derivative(t1));
        let share = |p: (f64, f64)| view((p.0 / w, p.1 / h));
        let c1 = share((p0.0 + arm * d0.0, p0.1 + arm * d0.1))?;
        let c2 = share((p1.0 - arm * d1.0, p1.1 - arm * d1.1))?;
        let to = if k + 1 == count { end } else { share(p1)? };
        out.push(Piece::Cubic { c1, c2, to });
    }
    Ok(out)
}

/// The upright ellipse (its x axis `ratio` times its y axis) through three points of the frame in inches, as an `A` or `W` arc in the view box from `from` to `to`; the chord for points on a line.
fn ellipse_piece(p0: Pt, p1: Pt, p2: Pt, ratio: f64, (w, h): (f64, f64), (from, to): (Pt, Pt)) -> Result<Piece, &'static str> {
    let Some((centre, (rx, ry), ccw)) = ellipse_through(p0, p1, p2, ratio) else { return Ok(Piece::Line(to)) };
    let bx = [(centre.0 - rx) / w * VIEW, (1.0 - (centre.1 + ry) / h) * VIEW, (centre.0 + rx) / w * VIEW, (1.0 - (centre.1 - ry) / h) * VIEW];
    if !bx.iter().all(|v| within(*v)) {
        return Err(WORDS_RANGE);
    }
    Ok(Piece::Arc { ccw, bx, from, to })
}

/// **A corner of straight lines rounded** (the bullet on flips, item 2): the quarter ellipse tangent to the two sides at `radius` (inches, held to half the shorter side) from the corner,
/// as an `A` or `W` arc where the sides are the frame's own axes and else a cubic curve, with the point it starts at. `None` for a corner with no turn. The points are in the view box
/// (y down), `(w, h)` the frame's size in inches.
fn rounded_corner(before: Pt, corner: Pt, after: Pt, radius: f64, (w, h): (f64, f64)) -> Option<(Pt, Piece)> {
    let inches = |p: Pt| (p.0 * w / VIEW, p.1 * h / VIEW);
    let (a, b, c) = (inches(before), inches(corner), inches(after));
    let (into, out) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
    let (l1, l2) = (into.0.hypot(into.1), out.0.hypot(out.1));
    let (u1, u2) = ((into.0 / l1, into.1 / l1), (out.0 / l2, out.1 / l2));
    let turn = u1.0 * u2.1 - u1.1 * u2.0;
    let r = radius.min(l1 / 2.0).min(l2 / 2.0);
    if r.is_nan() || r <= 0.0 || !turn.is_finite() || turn.abs() <= 1e-9 {
        return None;
    }
    let to_view = |p: (f64, f64)| (p.0 / w * VIEW, p.1 / h * VIEW);
    let from = to_view((b.0 - u1.0 * r, b.1 - u1.1 * r));
    let to = to_view((b.0 + u2.0 * r, b.1 + u2.1 * r));
    let axis = |u: (f64, f64)| u.0.abs() <= 1e-9 || u.1.abs() <= 1e-9;
    let piece = if axis(u1) && axis(u2) {
        let centre = (from.0 + to.0 - corner.0, from.1 + to.1 - corner.1);
        let (rx, ry) = (r / w * VIEW, r / h * VIEW);
        // With y down the page, a turn of positive cross product is clockwise as seen.
        Piece::Arc { ccw: turn < 0.0, bx: [centre.0 - rx, centre.1 - ry, centre.0 + rx, centre.1 + ry], from, to }
    } else {
        // The quarter of a circle by its usual cubic, carried by the affine map of the two sides.
        const ARM: f64 = 0.552_284_749_830_793_4;
        let toward = |p: Pt| (p.0 + (corner.0 - p.0) * ARM, p.1 + (corner.1 - p.1) * ARM);
        Piece::Cubic { c1: toward(from), c2: toward(to), to }
    };
    Some((from, piece))
}

/// The run of straight lines `run` with each corner rounded by `radius` (inches), or `None` for a run with no corner to round, or with a curve or an arc.
fn rounded_run(run: &Run, radius: f64, size: (f64, f64)) -> Option<Run> {
    let mut points = vec![run.start];
    for piece in &run.pieces {
        let Piece::Line(to) = piece else { return None };
        // A side of no length is no side.
        if points.last().is_none_or(|last| (last.0 - to.0).abs() > 1e-9 || (last.1 - to.1).abs() > 1e-9) {
            points.push(*to);
        }
    }
    let closed = run.closed() && points.len() > 3;
    if closed {
        points.pop();
    }
    let n = points.len();
    let corner = |i: usize| -> Option<(Pt, Piece)> {
        if !closed && (i == 0 || i + 1 >= n) {
            return None;
        }
        rounded_corner(*points.get((i + n - 1) % n)?, *points.get(i)?, *points.get((i + 1) % n)?, radius, size)
    };
    let corners: Vec<Option<(Pt, Piece)>> = (0..n).map(corner).collect();
    if corners.iter().all(Option::is_none) {
        return None;
    }
    // The run starts where the first point's own corner ends (a closed run) or at the first point.
    let after = |piece: &Piece| match piece {
        Piece::Line(p) | Piece::Arc { to: p, .. } | Piece::Cubic { to: p, .. } | Piece::Quad { to: p, .. } => *p,
    };
    let first = corners.first().and_then(Option::as_ref);
    let start = first.map_or(*points.first()?, |(_, piece)| after(piece));
    let mut pieces: Vec<Piece> = Vec::new();
    let mut pen = start;
    let line_to = |pieces: &mut Vec<Piece>, pen: &mut Pt, to: Pt| {
        if (pen.0 - to.0).abs() > 1e-9 || (pen.1 - to.1).abs() > 1e-9 {
            pieces.push(Piece::Line(to));
            *pen = to;
        }
    };
    let round = |pieces: &mut Vec<Piece>, pen: &mut Pt, i: usize| match corners.get(i).and_then(Option::as_ref) {
        Some((from, piece)) => {
            line_to(pieces, pen, *from);
            pieces.push(*piece);
            *pen = after(piece);
        }
        None => {
            if let Some(p) = points.get(i) {
                line_to(pieces, pen, *p);
            }
        }
    };
    for i in 1..n {
        round(&mut pieces, &mut pen, i);
    }
    if closed {
        round(&mut pieces, &mut pen, 0);
    }
    Some(Run { start, pieces })
}

/// The runs of `sec` with the corners of its straight lines rounded by `radius` (inches), when it has only straight lines.
fn round_section(sec: &mut Sec, radius: f64, size: (f64, f64)) {
    let Body::Runs(runs) = &mut sec.body else { return };
    if runs.iter().any(|r| r.pieces.iter().any(|p| !matches!(p, Piece::Line(_)))) {
        return;
    }
    for run in runs {
        if let Some(rounded) = rounded_run(run, radius, size) {
            *run = rounded;
            sec.reproduced = false;
        }
    }
}

/// **The curve of a `NURBSTo` row, or of a `SplineStart` row and its `SplineKnot` rows**, from the pen at the shares `pen`, as the renderer draws it (the table):
/// a spline of degree 1 to 3 with equal weights cut into its Bézier pieces by knot insertion (a straight line, a quadratic or a cubic), any other as the
/// cubics the renderer fits to it. A new run starts where the curve does not start on the pen. Gives the shares the pen is at after it.
fn curve_rows(rows: &[Arc<Row>], pen: (f64, f64), size: &Size, rows_seen: &mut usize, runs: &mut Vec<Run>) -> Result<(f64, f64), &'static str> {
    let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
    let mut list = Vec::with_capacity(rows.len() + 1);
    list.push(GeomRow::MoveTo { x: pen.0 * w, y: pen.1 * h });
    // A quadratic spline, which the renderer gives as the cubics that draw it: written as the quadratics it is.
    let mut quadratic = false;
    for row in rows {
        if row.del {
            return Err(WORDS_FORM);
        }
        let get = |name: &str| number(row, name).unwrap_or(0.0);
        let (x, y) = (number(row, "X").ok_or(WORDS_FORM)?, number(row, "Y").ok_or(WORDS_FORM)?);
        list.push(match row.row_type.as_deref() {
            Some("NURBSTo") => {
                let text = row.cells.get("E").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
                let nurbs = Nurbs::from_text(text).map_err(|_| WORDS_FORM)?;
                let (last, first) = (get("B"), get("D"));
                quadratic = nurbs.degree == 2.0 && nurbs.points.iter().all(|p| p.weight == first) && last == first;
                GeomRow::NurbsTo {
                    x,
                    y,
                    second_last_knot: get("A"),
                    last_weight: last,
                    first_knot: get("C"),
                    first_weight: first,
                    nurbs: Some(nurbs),
                }
            }
            Some("SplineStart") => {
                quadratic = get("D") == 2.0;
                GeomRow::SplineStart { x, y, second_knot: get("A"), first_knot: get("B"), last_knot: get("C"), degree: get("D") }
            }
            _ => GeomRow::SplineKnot { x, y, knot: get("A") },
        });
    }
    let bound = Bound { curve_work: CURVE_WORK_A_ROW * MOST_ROWS as u64, path_elements: MOST_ROWS };
    let drawn = build_row_draws(&list, CurveSize::new(w, h), bound).map_err(|_| WORDS_TOO_MANY)?;
    *rows_seen = rows_seen.saturating_add(usize::try_from(drawn.curve_work / CURVE_WORK_A_ROW).unwrap_or(usize::MAX));
    let share = |p: Point| (p.x / w, p.y / h);
    let mut at = Point::new(pen.0 * w, pen.1 * h);
    for step in drawn.rows.iter().filter(|r| r.first > 0).flat_map(|r| r.steps.iter()) {
        *rows_seen = rows_seen.saturating_add(1);
        if *rows_seen > MOST_ROWS {
            return Err(WORDS_TOO_MANY);
        }
        let piece = match *step {
            DrawStep::Jump(to) => {
                runs.push(Run { start: view(share(to))?, pieces: Vec::new() });
                at = to;
                continue;
            }
            DrawStep::Line(to) => (Piece::Line(view(share(to))?), to),
            DrawStep::Quad(c, to) => (Piece::Quad { c: view(share(c))?, to: view(share(to))? }, to),
            // The cubic that draws a quadratic has its first control two thirds of the way to the quadratic's own.
            DrawStep::Cubic(c1, _, to) if quadratic => (Piece::Quad { c: view(share(at + (c1 - at) * 1.5))?, to: view(share(to))? }, to),
            DrawStep::Cubic(c1, c2, to) => (Piece::Cubic { c1: view(share(c1))?, c2: view(share(c2))?, to: view(share(to))? }, to),
        };
        runs.last_mut().ok_or(WORDS_FORM)?.pieces.push(piece.0);
        at = piece.1;
    }
    Ok(share(at))
}

/// An `EllipticalArcTo` row whose ellipse is turned (`C` is not 0), as cubic curves, or the straight line of one whose ratio `D` is no length above 0, added to `run`. Gives the shares its end is at.
fn turned_arc_to(row: &Row, pen: (f64, f64), size: &Size, rows_seen: &mut usize, run: &mut Run) -> Result<(f64, f64), &'static str> {
    let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
    let end = (coordinate(row.cells.get("X"), "Width", size)?.0, coordinate(row.cells.get("Y"), "Height", size)?.0);
    let via = (coordinate(row.cells.get("A"), "Width", size)?.0, coordinate(row.cells.get("B"), "Height", size)?.0);
    let (turn, ratio) = (number(row, "C").ok_or(WORDS_FORM)?, number(row, "D").ok_or(WORDS_FORM)?);
    let to = view(end)?;
    let inches = |p: (f64, f64)| Point::new(p.0 * w, p.1 * h);
    match elliptical_arc(inches(pen), inches(via), inches(end), turn, ratio) {
        Ok(arc) if ratio > 0.0 => {
            let pieces = turned_arc_pieces(&arc, (w, h), to)?;
            *rows_seen = rows_seen.saturating_add(pieces.len());
            if *rows_seen > MOST_ROWS {
                return Err(WORDS_TOO_MANY);
            }
            run.pieces.extend(pieces);
        }
        // The renderer draws such an arc as its chord.
        _ => run.pieces.push(Piece::Line(to)),
    }
    Ok(end)
}

/// The part of the line of an `InfiniteLine` row that is on the page, as a run: none when the line misses the page, and an error where the page is not known.
fn infinite_run(row: &Row, size: &Size) -> Result<Option<Run>, &'static str> {
    let window = size.page.ok_or(WORDS_FORM)?;
    let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
    let get = |name: &str| number(row, name).ok_or(WORDS_FORM);
    let on_page = |(x, y): (f64, f64)| {
        let (x, y) = window.to_page.apply(x, y);
        Point::new(x, y)
    };
    let line = InfiniteLine { p0: on_page((get("X")?, get("Y")?)), p1: on_page((get("A")?, get("B")?)) };
    let Some(part) = line.clip(Rect::new(0.0, 0.0, window.size.0, window.size.1)) else { return Ok(None) };
    let m = window.to_page;
    let det = m.a * m.d - m.b * m.c;
    if !det.is_finite() || det.abs() <= 1e-12 {
        return Err(WORDS_FORM);
    }
    let in_view = |p: Point| {
        let (x, y) = (p.x - m.e, p.y - m.f);
        view(((m.d * x - m.c * y) / det / w, (m.a * y - m.b * x) / det / h))
    };
    Ok(Some(Run { start: in_view(part.p0)?, pieces: vec![Piece::Line(in_view(part.p1)?)] }))
}

/// The runs of the rows `rows` (a move starts one, a line, an arc go on), and whether every row is in the plain form the reader gives back as it is.
fn runs_of(rows: &[Arc<Row>], size: &Size, rows_seen: &mut usize) -> Result<(Vec<Run>, bool), &'static str> {
    let mut runs: Vec<Run> = Vec::new();
    let mut plain = true;
    let mut pen: Option<(f64, f64)> = None;
    // The `SplineKnot` rows a `SplineStart` before them took.
    let mut taken = 0usize;
    for (i, row) in rows.iter().enumerate() {
        *rows_seen = rows_seen.saturating_add(1);
        if *rows_seen > MOST_ROWS {
            return Err(WORDS_TOO_MANY);
        }
        let kind = row.row_type.as_deref().unwrap_or_default();
        if row.del || (i == 0 && !matches!(kind, "MoveTo" | "RelMoveTo")) {
            return Err(WORDS_FORM);
        }
        if taken > 0 {
            taken -= 1;
            continue;
        }
        match kind {
            "NURBSTo" => {
                plain = false;
                pen = Some(curve_rows(std::slice::from_ref(row), pen.ok_or(WORDS_FORM)?, size, rows_seen, &mut runs)?);
            }
            "SplineStart" => {
                plain = false;
                let rest = rows.get(i..).unwrap_or_default();
                let knots = rest.iter().skip(1).take_while(|r| r.row_type.as_deref() == Some("SplineKnot")).count();
                let run = rest.get(..=knots).ok_or(WORDS_FORM)?;
                pen = Some(curve_rows(run, pen.ok_or(WORDS_FORM)?, size, rows_seen, &mut runs)?);
                taken = knots;
            }
            "EllipticalArcTo" if number(row, "C").is_some_and(|c| c.abs() > 1e-9) || number(row, "D").is_some_and(|d| d <= 0.0) => {
                plain = false;
                let run = runs.last_mut().ok_or(WORDS_FORM)?;
                pen = Some(turned_arc_to(row, pen.ok_or(WORDS_FORM)?, size, rows_seen, run)?);
            }
            "MoveTo" | "LineTo" | "RelMoveTo" | "RelLineTo" => {
                // A row of shares (what the reader makes of a polygon's or a rectangle's outline) is its values. The path is read back as `MoveTo` and `LineTo`, so it is not the reader's form.
                let (x, y) = if kind.starts_with("Rel") {
                    plain = false;
                    share_point(row).ok_or(WORDS_FORM)?
                } else {
                    let ((x, px), (y, py)) = (coordinate(row.cells.get("X"), "Width", size)?, coordinate(row.cells.get("Y"), "Height", size)?);
                    plain &= px && py;
                    (x, y)
                };
                let at = view((x, y))?;
                if kind.ends_with("MoveTo") {
                    runs.push(Run { start: at, pieces: Vec::new() });
                } else {
                    runs.last_mut().ok_or(WORDS_FORM)?.pieces.push(Piece::Line(at));
                }
                pen = Some((x, y));
            }
            "PolylineTo" => {
                // The reader gives the row back as `LineTo` rows, so it is not the reader's form.
                plain = false;
                let run = runs.last_mut().ok_or(WORDS_FORM)?;
                pen = Some(polyline_to(row, size, rows_seen, run)?);
            }
            "ArcTo" | "EllipticalArcTo" => {
                plain = false;
                let (piece, end) = arc_piece(row, kind == "ArcTo", pen.ok_or(WORDS_FORM)?, size)?;
                runs.last_mut().ok_or(WORDS_FORM)?.pieces.push(piece);
                pen = Some(end);
            }
            // Curves in shares (what the reader makes of a path's, an arc's and a section's outline): drawn as they are, and carried beside the path.
            "RelCubBezTo" | "RelQuadBezTo" | "RelEllipticalArcTo" => {
                plain = false;
                let run = runs.last_mut().ok_or(WORDS_FORM)?;
                pen = Some(rel_curve(row, kind, pen.ok_or(WORDS_FORM)?, size, rows_seen, run)?);
            }
            _ => return Err(WORDS_FORM),
        }
    }
    Ok((runs, plain))
}

/// One `Geometry` section, the `at`th by `IX`, added to `secs` as what it draws: one part, but for a section that holds a line with no end ([`lined_section`]).
fn parse_section(section: &Section, at: usize, size: &Size, rows_seen: &mut usize, secs: &mut Vec<Sec>) -> Result<(), &'static str> {
    if section.del || section.rows.is_empty() {
        return Err(if section.del { WORDS_FORM } else { "a section with no row" });
    }
    let (flags, flags_exact) = flags_of(section);
    if section.rows.iter().any(is_endless) {
        return lined_section(section, flags, size, rows_seen, secs);
    }
    let numbered = section.ix.is_some_and(|ix| usize::try_from(ix).ok() == Some(at));
    let ellipse = match section.rows.as_slice() {
        [row] if row.row_type.as_deref() == Some("Ellipse") => Some(row),
        _ => None,
    };
    let (body, plain, single) = match ellipse {
        Some(row) => {
            let (body, own) = ellipse_body(row, size)?;
            let written = match &body {
                Body::Runs(runs) => runs.iter().map(|r| r.pieces.len()).sum(),
                Body::Ellipse(_) => 1,
            };
            *rows_seen = rows_seen.saturating_add(written);
            if *rows_seen > MOST_ROWS {
                return Err(WORDS_TOO_MANY);
            }
            (body, own, true)
        }
        None => {
            let (runs, plain) = runs_of(&section.rows, size, rows_seen)?;
            let single = runs.len() == 1;
            (Body::Runs(runs), plain, single)
        }
    };
    secs.push(Sec { body, no_fill: flags[0], no_line: flags[1], no_show: flags[2], reproduced: numbered && flags_exact && plain && single });
    Ok(())
}

fn is_endless(row: &Arc<Row>) -> bool {
    row.row_type.as_deref() == Some("InfiniteLine")
}

/// Whether the canvas draws nothing for the row where there is no pen: it draws from the pen.
fn draws_from_pen(row: &Arc<Row>) -> bool {
    matches!(
        row.row_type.as_deref().unwrap_or_default(),
        "LineTo"
            | "RelLineTo"
            | "PolylineTo"
            | "ArcTo"
            | "EllipticalArcTo"
            | "RelEllipticalArcTo"
            | "RelCubBezTo"
            | "RelQuadBezTo"
            | "NURBSTo"
            | "SplineStart"
            | "SplineKnot"
    )
}

/// **A section that holds a line with no end**, alone or beside other rows: each such line is what of it is on the page, stroked and not filled (the table), and the rows between two of
/// them are a part of their own with the section's flags. Such a line leaves no pen, so the rows after it that draw from the pen, up to the next move, draw nothing, as on the canvas.
fn lined_section(section: &Section, flags: [bool; 3], size: &Size, rows_seen: &mut usize, secs: &mut Vec<Sec>) -> Result<(), &'static str> {
    let mut rest: &[Arc<Row>] = &section.rows;
    let mut after_line = false;
    loop {
        let (between, tail) = rest.split_at(rest.iter().position(is_endless).unwrap_or(rest.len()));
        let lost = if after_line { between.iter().position(|row| !draws_from_pen(row)).unwrap_or(between.len()) } else { 0 };
        let (lost, drawn) = between.split_at(lost);
        if lost.iter().any(|row| row.del) {
            return Err(WORDS_FORM);
        }
        *rows_seen = rows_seen.saturating_add(lost.len());
        if !drawn.is_empty() {
            let (runs, _) = runs_of(drawn, size, rows_seen)?;
            secs.push(Sec { body: Body::Runs(runs), no_fill: flags[0], no_line: flags[1], no_show: flags[2], reproduced: false });
        }
        let Some((line, tail)) = tail.split_first() else { return Ok(()) };
        *rows_seen = rows_seen.saturating_add(1);
        if *rows_seen > MOST_ROWS {
            return Err(WORDS_TOO_MANY);
        }
        if line.del {
            return Err(WORDS_FORM);
        }
        let runs = infinite_run(line, size)?.into_iter().collect();
        secs.push(Sec { body: Body::Runs(runs), no_fill: true, no_line: flags[1], no_show: flags[2], reproduced: false });
        (rest, after_line) = (tail, true);
    }
}

/// A run as the text of a subpath: its move, its lines and arcs, and `Z` when it ends where it began and `close` says so.
fn run_text(run: &Run, close: bool) -> String {
    let mut text = format!("M {} {}", num(run.start.0), num(run.start.1));
    put_pieces(&mut text, &run.pieces);
    if close && run.closed() {
        text.push_str(" Z");
    }
    text
}

/// The commands of the pieces of a run, consecutive lines under one `L`.
fn put_pieces(text: &mut String, pieces: &[Piece]) {
    let mut lines = false;
    for piece in pieces {
        match piece {
            Piece::Line((x, y)) => {
                if !lines {
                    text.push_str(" L");
                    lines = true;
                }
                text.push_str(&format!(" {} {}", num(*x), num(*y)));
            }
            Piece::Cubic { c1, c2, to } => {
                lines = false;
                text.push_str(&format!(" C {} {} {} {} {} {}", num(c1.0), num(c1.1), num(c2.0), num(c2.1), num(to.0), num(to.1)));
            }
            Piece::Quad { c, to } => {
                lines = false;
                text.push_str(&format!(" Q {} {} {} {}", num(c.0), num(c.1), num(to.0), num(to.1)));
            }
            Piece::Arc { ccw, bx, from, to } => {
                lines = false;
                text.push_str(if *ccw { " A" } else { " W" });
                for v in [bx[0], bx[1], bx[2], bx[3], from.0, from.1, to.0, to.1] {
                    text.push(' ');
                    text.push_str(&num(v));
                }
            }
        }
    }
}

/// The runs of a section joined into one ring as the VSDX application fills them: each inner move a line, the whole closed with `Z`.
fn ring_text(runs: &[Run]) -> String {
    let mut text = String::new();
    for (i, run) in runs.iter().enumerate() {
        if i == 0 {
            text = format!("M {} {}", num(run.start.0), num(run.start.1));
        } else {
            text.push_str(&format!(" L {} {}", num(run.start.0), num(run.start.1)));
        }
        put_pieces(&mut text, &run.pieces);
    }
    text.push_str(" Z");
    text
}

/// A whole ellipse as a subpath: `U` from 0 to 360 degrees.
fn ellipse_text([cx, cy, rx, ry]: [f64; 4]) -> String {
    format!("U {} {} {} {} 0 360", num(cx), num(cy), num(rx), num(ry))
}

/// The subpaths of a section that stroke or fill it as it is: a subpath for each run (closed with `Z` where it is), or its ellipse.
fn subpaths_of(sec: &Sec) -> Vec<String> {
    match &sec.body {
        Body::Runs(runs) => runs.iter().map(|r| run_text(r, true)).collect(),
        Body::Ellipse(e) => vec![ellipse_text(*e)],
    }
}

/// The subpath of a section that fills as one ring.
fn ring_of(sec: &Sec) -> String {
    match &sec.body {
        Body::Runs(runs) => ring_text(runs),
        Body::Ellipse(e) => ellipse_text(*e),
    }
}

/// The sets where one set holds every filling section as subpaths: the sections that fill (with neither flag, or with `S` when none strokes), those that only stroke (`F`) and
/// those that are not shown (`F` and `S`).
fn plain_sets(secs: &[Sec]) -> Vec<Set> {
    let filled: Vec<&Sec> = secs.iter().filter(|s| s.fills()).collect();
    let fill_flag = if filled.iter().all(|s| s.class() == Class::FillOnly) { " S" } else { "" };
    vec![
        (filled.iter().flat_map(|s| subpaths_of(s)).collect(), fill_flag),
        (secs.iter().filter(|s| s.class() == Class::StrokeOnly).flat_map(subpaths_of).collect(), " F"),
        (secs.iter().filter(|s| s.class() == Class::Hidden).flat_map(subpaths_of).collect(), " F S"),
    ]
}

/// The second form, where a fill-only and a fill-and-stroke section are both there or a fillable section is several runs not all closed: one set holds every filling section as one
/// ring (`S`), another the runs of every section that strokes (`F`), and the sections that are not shown are the last (`F` and `S`).
fn ring_sets(secs: &[Sec]) -> Vec<Set> {
    vec![
        (secs.iter().filter(|s| s.fills()).map(ring_of).collect(), " S"),
        (secs.iter().filter(|s| s.strokes()).flat_map(subpaths_of).collect(), " F"),
        (secs.iter().filter(|s| s.class() == Class::Hidden).flat_map(subpaths_of).collect(), " F S"),
    ]
}

/// The sets an outline is written in, and whether they are the plain ones.
fn sets_of(secs: &[Sec]) -> (Vec<Set>, bool) {
    let mixed = secs.iter().any(|s| s.class() == Class::FillOnly) && secs.iter().any(|s| s.class() == Class::Both);
    let open_runs = secs.iter().any(|s| s.fills() && !s.fills_as_subpaths());
    if mixed || open_runs { (ring_sets(secs), false) } else { (plain_sets(secs), true) }
}

/// Whether the sections are in the order the plain sets put them in, the one the reader numbers them in: those that fill, then those that only stroke, then those not shown.
fn in_set_order(secs: &[Sec]) -> bool {
    let rank = |s: &Sec| match s.class() {
        Class::Both | Class::FillOnly => 0u8,
        Class::StrokeOnly => 1,
        Class::Hidden => 2,
    };
    secs.windows(2).all(|w| matches!(w, [a, b] if rank(a) <= rank(b)))
}

/// The outline of a new custom shape as the text of `draw:enhanced-path`, or the words of why it is not written (the shape then keeps a
/// rectangle for other programs and its rows as tier 2).
///
/// * **Sets.** A section with neither flag, a section with `NoLine` and one with `NoFill` or `NoShow` each go in a set of their own kind: the sections that fill in one set
///   (with `S` when none of them strokes), the ones that only stroke in a set with `F`, and the ones not shown in a set with `F` and `S`; a section of runs is a subpath for each run.
///   Where a fill-only and a fill-and-stroke section are both there, or a section that fills is several runs not all closed, the fill would no longer match with separate sets: one
///   set holds every section that fills as one ring (`S`) and the next the runs of every section that strokes (`F`).
/// * **Rows.** `MoveTo` and `LineTo`, as `Geometry` rows have been written, and `RelMoveTo` and `RelLineTo`, whose values are shares of the frame; `PolylineTo` as an `L` for each vertex of
///   its `A` cell's `POLYLINE` and one for its end, drawn exactly at the size written (a vertex is a share of the frame or a length by the constructor's two types, and each counts as a row;
///   a row whose `A` cell holds no such constructor is refused); `ArcTo` and `EllipticalArcTo` with `C` 0 as `A` or `W` on the ellipse's box, drawn exactly at the size written; a section of one
///   `Ellipse` row as `U` where its axes are along the frame's and else as curves; curves in shares, turned arcs and splines as curves; an `InfiniteLine`, alone or beside other rows, as what of
///   its line is on the page, where the page is known. Any other row is refused.
/// * **Coordinates.** A share of the frame (`Width*k`) as that share, and the value of a row of shares; a formula that names another cell or calls a function as its value at the
///   size written; any other cell is refused, as the equation is not written yet. The end (`X`, `Y`) of a `PolylineTo` row that holds a length with no formula of its own is that length at the
///   size written, as its vertices that are lengths are.
///
/// The reader makes a section of each subpath; whether it gives back the model's own sections is [`NewOutline::reader_form`].
pub(crate) fn new_outline(sheet: &Sheet) -> Result<NewOutline, &'static str> {
    outline_at(sheet, Size::of(sheet))
}

/// [`new_outline`] of a shape that stands as `window` says: an `InfiniteLine` row is written as what of its line is on the page (the table).
pub(crate) fn new_outline_on(sheet: &Sheet, window: Option<PageWindow>) -> Result<NewOutline, &'static str> {
    outline_at(sheet, Size { page: window, ..Size::of(sheet) })
}

/// **The path that draws what a sheet's `Geometry` rows draw now** (the figure a group draws itself, `groups::Face`): [`new_outline`]'s, but each coordinate the share of the frame
/// its value is, whatever its formula (a constant, or a formula of the size that is no share, as `Height-(Height)`): the element is drawn by other programs, and the rows themselves ride in the
/// group's entry of DiaCraft's document file, so nothing reads them back from this path. Its `reader_form` is false.
pub(crate) fn drawn_outline(sheet: &Sheet) -> Result<NewOutline, &'static str> {
    let mut outline = outline_at(sheet, Size { by_value: true, ..Size::of(sheet) })?;
    outline.reader_form = false;
    Ok(outline)
}

/// **The outline a plain element written anew as a custom shape takes** (the bullet on flips, item 2): [`new_outline`]'s, or [`drawn_outline`]'s where it has none, of a shape that stands as
/// `window` says, so that a line with no end is written as what of it is on the page (`None`: no such line is written).
pub(crate) fn outline_on(sheet: &Sheet, window: Option<PageWindow>) -> Result<NewOutline, &'static str> {
    let size = Size { page: window, ..Size::of(sheet) };
    outline_at(sheet, size)
        .or_else(|_| outline_at(sheet, Size { by_value: true, ..size }).map(|outline| NewOutline { reader_form: false, ..outline }))
}

/// [`new_outline`] at `size`.
fn outline_at(sheet: &Sheet, size: Size) -> Result<NewOutline, &'static str> {
    let sections = geometry_sections(sheet);
    if sections.is_empty() {
        return Err("a custom shape with no geometry");
    }
    let mut rows = 0usize;
    let mut secs: Vec<Sec> = Vec::new();
    for (at, section) in sections.iter().enumerate() {
        if at >= MOST_SUBPATHS {
            return Err(WORDS_TOO_MANY);
        }
        parse_section(section, at, &size, &mut rows, &mut secs)?;
    }
    // A rounded shape's corners are drawn in the path (the bullet on flips, item 2), by the radius its `Rounding` cell holds.
    let rounding = sheet.cell("Rounding").and_then(|c| c.value.as_ref()?.number()).filter(|r| r.is_finite() && *r > 0.0);
    if let (Some(radius), Some(w), Some(h)) = (rounding, size.w, size.h) {
        for sec in &mut secs {
            round_section(sec, radius, (w, h));
        }
    }
    let (sets, plain) = sets_of(&secs);
    let subpaths: usize = sets.iter().map(|(s, _)| s.len()).sum();
    if subpaths > MOST_SUBPATHS {
        return Err(WORDS_TOO_MANY);
    }
    let mut path = String::new();
    for (parts, flags) in &sets {
        if parts.is_empty() {
            continue;
        }
        if !path.is_empty() {
            path.push(' ');
        }
        path.push_str(&parts.join(" "));
        path.push_str(flags);
        path.push_str(" N");
    }
    if path.is_empty() {
        return Err("an outline with no row");
    }
    // A reader takes an attribute of at most this many bytes. A longer path of polylines is not written, and its shape keeps the rectangle; an outline of other rows is written as before.
    let polylines = || sections.iter().any(|s| s.rows.iter().any(|r| r.row_type.as_deref() == Some("PolylineTo")));
    if path.len() > diacraft_container::limits::MAX_XML_ATTR_BYTES && polylines() {
        return Err(WORDS_TOO_MANY);
    }
    let reader_form = plain && in_set_order(&secs) && secs.iter().all(|s| s.reproduced);
    let numbered = sections.iter().enumerate().all(|(at, s)| s.ix.is_some_and(|ix| usize::try_from(ix).ok() == Some(at)));
    // (As many subpaths as sections, none of a section more than one: each is one.)
    let aligned = plain
        && numbered
        && in_set_order(&secs)
        && secs.len() == sections.len()
        && subpaths == secs.len()
        && secs.iter().all(|s| s.runs().len() <= 1);
    Ok(NewOutline { path, subpaths, reader_form, rows, aligned })
}

/// A glue point's coordinate as a share of the frame: the share its formula says (`0`, `Width`, `Width*k`), or, for any other cell, **its value** over the shape's size along the axis
/// (a point a doubling put on a curve is `PNTX(POINTALONGPATH(...))`, a point on a straight edge of a shape whose corners are lengths is a length, and another program keeps such a point where
/// it stands, not by the formula; the formula rides in DiaCraft's data and the value is where the glue point is). `None` when the value is no number or the size no length.
fn glue_share(cell: Option<&Cell>, axis: &str, size: Option<f64>) -> Option<f64> {
    share_of(cell, axis).or_else(|| {
        let value = cell?.value.as_ref()?.number().filter(|n| n.is_finite())?;
        size.map(|s| value / s).filter(|share| share.is_finite())
    })
}

/// The connection points of a new custom shape as its geometry's own glue points (the case of rows that are not the four standard ones):
/// `draw:glue-points`, every row of the `Connection` section from row 0 in row order, in the view box `0 0 21600 21600` (a share *s* of the width is
/// 21600 *s*, of the height 21600 (1 − *s*)), and `draw:glue-point-leaving-directions` from `DirX` and `DirY` (degrees clockwise as seen from the x axis, as the reader reads
/// them) when every row has a way out. `None` when the rows are not `IX` 0, 1, 2, ... in order (the reader would not number them as the model does), or a coordinate is no
/// number. A coordinate in the forms DiaCraft's basic shapes use (the constant 0, `Width`, `Width*k`, and the same of `Height`) is written as that share, which LibreOffice keeps
/// when the frame is resized; any other is written from its value ([`glue_share`]), the share of the frame it stands at now, with its formula carried in DiaCraft's data.
pub(crate) fn glue_points_text(sheet: &Sheet) -> Option<(String, Option<String>)> {
    glue_points_listed(&glue_points_of(sheet)?)
}

/// The text of `draw:glue-points` and, when every point has a way out, of `draw:glue-point-leaving-directions` for `list` ([`glue_points_text`]); `None` when a place is out of range.
pub(crate) fn glue_points_listed(list: &[GluePoint]) -> Option<(String, Option<String>)> {
    let mut points = String::new();
    let mut angles = String::new();
    let mut every_way = true;
    for point in list {
        let (px, py) = (point.x * 21600.0, (1.0 - point.y) * 21600.0);
        if !within(px) || !within(py) {
            return None;
        }
        if !points.is_empty() {
            points.push(' ');
        }
        points.push_str(&format!("{} {}", num(px), num(py)));
        let Some((dx, dy)) = point.way else {
            every_way = false;
            continue;
        };
        // The angle the reader reads back as this way out: its unit vector with y flipped (`read::custom::listed_glue`).
        let degrees = (-dy).atan2(dx).to_degrees().rem_euclid(360.0);
        if !angles.is_empty() {
            angles.push(' ');
        }
        angles.push_str(&num(degrees));
    }
    Some((points, every_way.then_some(angles)))
}

/// The rows of the shape's `Connection` section as glue points, in row order: `None` when it has none, has more than [`MOST_GLUE_POINTS`], is not numbered `IX` 0, 1, 2, ... in order
/// with none deleted, or holds a coordinate that is no number (see [`glue_share`]).
pub(crate) fn glue_points_of(sheet: &Sheet) -> Option<Vec<GluePoint>> {
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Connection")?;
    if section.rows.is_empty() || section.rows.len() > MOST_GLUE_POINTS {
        return None;
    }
    let size = Size::of(sheet);
    let mut out = Vec::with_capacity(section.rows.len());
    for (k, row) in section.rows.iter().enumerate() {
        if row.ix != u32::try_from(k).ok() || row.del {
            return None;
        }
        let x = glue_share(row.cells.get("X"), "Width", size.w)?;
        // A line has a length and no height: a place on it is at the middle of its height, which has no length to say it in.
        let on_the_line = size.w.is_some() && size.h.is_none() && number(row, "Y") == Some(0.0);
        let y = if on_the_line { 0.5 } else { glue_share(row.cells.get("Y"), "Height", size.h)? };
        let (dx, dy) = (number(row, "DirX").unwrap_or(0.0), number(row, "DirY").unwrap_or(0.0));
        out.push(GluePoint { x, y, way: (dx != 0.0 || dy != 0.0).then_some((dx, dy)) });
    }
    Some(out)
}

/// `draw:escape-direction` for a way out: `left`, `right`, `up` or `down` along an axis, `auto` for none or any other way.
fn escape_direction(way: Option<(f64, f64)>) -> &'static str {
    match way {
        Some((dx, dy)) if dy == 0.0 && dx < 0.0 => "left",
        Some((dx, dy)) if dy == 0.0 && dx > 0.0 => "right",
        Some((dx, dy)) if dx == 0.0 && dy > 0.0 => "up",
        Some((dx, dy)) if dx == 0.0 && dy < 0.0 => "down",
        _ => "auto",
    }
}

/// The attributes of a `draw:glue-point` element for `point`, in LibreOffice's own form: `draw:id`, `svg:x` and `svg:y` as lengths in centimetres from the
/// centre of the box LibreOffice measures them in with no `draw:align` (a share *s* of the box from its centre is 10*s* cm; `y` runs down the page), and `draw:escape-direction`.
/// **For a shape turned or mirrored on the page the box and the axes are the page's**: the point is the one the reader's mapping takes back to the point's place in the
/// frame ([`crate::read::Place::page_share`]), and its way out is the page's own direction ([`crate::read::Place::page_direction`]). `None` when a length is not in range, or the frame
/// has no box to say a place in.
pub(crate) fn glue_point_attributes(id: usize, point: &GluePoint, frame: &GlueFrame) -> Option<[(&'static str, String); 4]> {
    let (x, y, way) = if frame.turned() {
        let (w, h) = frame.size;
        let (sx, sy) = frame.place.page_share((point.x * w, point.y * h), frame.size)?;
        (10.0 * sx, 10.0 * sy, point.way.map(|d| frame.place.page_direction(d)))
    } else {
        // The shape's own frame is the page's: a share of the frame from its centre, y down. A way out is the page's own too (the identity of the reader's mapping).
        (10.0 * (point.x - 0.5), 10.0 * (0.5 - point.y), point.way)
    };
    if !within(x) || !within(y) {
        return None;
    }
    Some([
        ("id", id.to_string()),
        ("x", format!("{}cm", num(x))),
        ("y", format!("{}cm", num(y))),
        ("escape-direction", escape_direction(way).to_owned()),
    ])
}

/// `draw:modifiers` with the values at `changes` (place and value) replaced, the others as they were written.
pub(crate) fn modifiers_text(old: &str, changes: &[(usize, f64)]) -> Result<String, &'static str> {
    let mut tokens: Vec<String> = old.split_ascii_whitespace().map(str::to_owned).collect();
    for &(at, value) in changes {
        let slot = tokens.get_mut(at).ok_or("a modifier the file does not list (a handle that names a modifier past the list)")?;
        if !within(value) {
            return Err(WORDS_RANGE);
        }
        *slot = num(value);
    }
    // What is kept as the file wrote it must be what the reader reads as a number, or the save is a text the reader refuses.
    if tokens.iter().any(|t| !crate::read::kept::readback::reads(Ns::Draw, "modifiers", t)) {
        return Err(WORDS_MODIFIER_TEXT);
    }
    Ok(tokens.join(" "))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/geometry/tests.rs"]
mod tests;
