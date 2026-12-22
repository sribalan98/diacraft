//! Custom shapes: a `draw:custom-shape`'s
//! `draw:enhanced-geometry` read into `Geometry` sections, `User` rows for its modifiers and equations, `Control` rows for its handles, `Connection`
//! rows for its glue points, and the text block's cells.
//!
//! Every quantity is a [`Q`]: its value, worked out, and the ShapeSheet expression for it when it is not a plain number (a coordinate that names a
//! modifier or an equation reads the `User` row, R11: `Width*User.ODFEq0/21600`). An arc's points are worked out with `ATAN2`, `SIN` and `COS` by
//! arithmetic on [`Q`]s when any parameter is a formula. **Cost**: every row and cell is charged to the item cap as it is made (a formula cell by the
//! nodes of its parse, `cells::Forms`), every command group to the page's path budget, and a path that makes more subpaths or rows than a section
//! holds is `xml_too_complex`. Past [`MOST_FORMULA`] characters, or nested past the formula crate's limit, an expression is let go of and the cell
//! holds the value alone, and equations are bounded and evaluated once each ([`super::equations`]).

mod builder;
mod ctx;
mod frame;
mod path_fault;
pub(crate) mod preset;
mod q;
mod space;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Cell, CellName, Row, Section};

use super::equations::{self, ByName, Compiled, Eval};
use super::geometry::{Budget, ViewBox};
use super::shapes::{Units, row};
use crate::error::OdgError;
use crate::read::values::cells::{self, round9};
use crate::read::values::names::{Attrs, Names, Ns};
use crate::read::values::units;
use crate::read::{Reader, cost};
use builder::Builder;
use ctx::Ctx;
use path_fault::PathFault;
use q::Q;
use space::Space;

/// The longest expression a [`Q`] keeps; past it the quantity is its value alone.
const MOST_FORMULA: usize = 500;

/// Which axis a coordinate is on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    X,
    Y,
}

/// A token of a path: a command or a parameter.
enum Tok<'p> {
    Cmd(char),
    Param(&'p str),
}

/// Reads the whole of a custom shape's geometry.
pub(crate) struct Custom {
    /// The `Geometry` sections (IX from 0), or none when the shape is drawn as its box by the caller.
    pub sections: Vec<Arc<Section>>,
    /// The `User` section: `ODFMod<n>` and `ODFEq<i>` rows.
    pub user: Option<Section>,
    /// The `Control` section: a row for each editable handle.
    pub controls: Option<Section>,
    /// Rows `IX` 4 on of the `Connection` section: a custom shape's listed glue points.
    pub glue: Vec<Arc<Row>>,
    /// Whether the standard rows 0 to 3 are made.
    pub standard_glue: bool,
    /// The text block's cells, but its turn.
    pub text_block: Vec<(&'static str, Cell)>,
    /// `draw:text-rotate-angle`, degrees, as the file says it (0 when it says none or a turn that is no number): the caller makes `TxtAngle` of it beside the shape's
    /// flips (`read::shapes::text_turn`).
    pub text_turn: f64,
    pub mirror_x: bool,
    pub mirror_y: bool,
    /// The geometry draws as the frame's box: the caller gives it the rectangle.
    pub as_box: bool,
    /// What the shape is, when it is an object DiaCraft cannot draw: `fontwork`.
    pub object: Option<&'static str>,
}

/// The `draw:enhanced-geometry` of a custom shape and what reading its path takes.
pub(crate) struct Geometry<'a, 't> {
    pub(crate) names: &'a mut Names<'t>,
    pub(crate) eg: &'t El,
    pub(crate) space_of: (f64, f64, Units),
    pub(crate) budget: &'a mut Budget,
    pub(crate) has: (bool, bool),
    pub(crate) object_first: bool,
}
/// What a handle's position component is.
enum Comp {
    /// `$n`: driven by the modifier.
    Modifier(u32),
    /// A number or a view-box keyword.
    Constant(f64),
    /// Anything else: not editable.
    Formula,
}

/// A path's row being made: its type and cells.
type RowOut = (&'static str, Vec<(&'static str, Cell)>);

/// The subpaths of a geometry: each one's rows, and whether it is not filled and not stroked.
type Parts = Vec<(Vec<RowOut>, bool, bool)>;

/// A modifier a handle drives: the formula its `User` row gets.
type Driven = BTreeMap<u32, String>;

impl Default for Custom {
    fn default() -> Custom {
        Custom {
            sections: Vec::new(),
            user: None,
            controls: None,
            glue: Vec::new(),
            standard_glue: true,
            text_block: Vec::new(),
            text_turn: 0.0,
            mirror_x: false,
            mirror_y: false,
            as_box: true,
            object: None,
        }
    }
}

/// A token that is one number written plainly, as a path writes them.
fn plain_number(token: &str) -> Option<f64> {
    let first = token.bytes().next()?;
    if !(first.is_ascii_digit() || first == b'-' || first == b'+' || first == b'.') {
        return None;
    }
    token.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Whether an expression's text is one term, which needs no brackets round it.
fn single_term(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'!'))
}

fn paren(text: &str) -> String {
    if single_term(text) || whole_bracket(text) { text.to_owned() } else { format!("({text})") }
}

/// Whether the text is one bracket from end to end: its first `(` is closed by its last character.
fn whole_bracket(text: &str) -> bool {
    if !(text.starts_with('(') && text.ends_with(')')) {
        return false;
    }
    let mut depth = 0usize;
    for (at, b) in text.bytes().enumerate() {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return at + 1 == text.len();
                }
            }
            _ => {}
        }
    }
    false
}

/// A formula cell for `text`, or a cell that holds `value` alone when the text would nest deeper than the formula crate reads (the quantities
/// are composed into larger expressions, which add brackets to the ones they hold: a parameter that nests to the limit does not fit in its
/// cell), so that no cell holds a formula that does not parse for its nesting.
fn formula_cell(forms: &mut cells::Forms, text: &str, value: f64, unit: Option<&str>) -> Cell {
    if equations::nesting(text) > equations::MOST_NESTING { cells::length(value, unit) } else { forms.cell(text, value, unit) }
}

/// An error cell: the value 0 and the error's name.
fn error_cell(code: &'static str, unit: Option<&str>) -> Cell {
    let mut cell = cells::length(0.0, unit);
    cell.error = Some(Arc::from(code));
    cell
}

/// The commands, and how many parameters one group of each takes.
fn arity(command: char) -> Option<usize> {
    Some(match command {
        'M' | 'L' | 'X' | 'Y' => 2,
        'Q' | 'G' => 4,
        'C' | 'T' | 'U' => 6,
        'A' | 'B' | 'V' | 'W' => 8,
        'Z' | 'N' | 'F' | 'S' => 0,
        _ => return None,
    })
}

/// A path's tokens: parameters are separated by white space or commas, and a command letter may stand against the parameter after it.
fn tokens(path: &str) -> Vec<Tok<'_>> {
    let mut out = Vec::new();
    for word in path.split(|c: char| c.is_ascii_whitespace() || c == ',').filter(|w| !w.is_empty()) {
        let mut rest = word;
        while let Some(first) = rest.chars().next() {
            if first.is_ascii_uppercase() {
                out.push(Tok::Cmd(first));
                rest = rest.get(1..).unwrap_or("");
            } else {
                out.push(Tok::Param(rest));
                break;
            }
        }
    }
    out
}

/// The subpaths of an `draw:enhanced-path`, or the fault that makes it a path drawn as its box.
fn path_sections(r: &mut Reader, ctx: &mut Ctx<'_>, budget: &mut Budget, space: Space, path: &str) -> Result<Parts, PathFault> {
    let toks = tokens(path);
    let mut b = Builder {
        r,
        ctx,
        budget,
        space,
        done: Vec::new(),
        cur: None,
        set_from: 0,
        set_no_fill: false,
        set_no_line: false,
        pen: (Q::num(0.0), Q::num(0.0)),
    };
    let mut at = 0usize;
    while let Some(tok) = toks.get(at) {
        at += 1;
        let Tok::Cmd(mut command) = *tok else { return Err(PathFault::Malformed) };
        let Some(n) = arity(command) else { return Err(PathFault::Malformed) };
        if n == 0 {
            b.budget.take(1)?;
            match command {
                'Z' => {
                    if let Some(start) = b.cur.as_ref().map(|s| s.start.clone()) {
                        if !b.at(&start) {
                            b.line_to(&start)?;
                        }
                        b.pen = start;
                    }
                }
                'N' => b.end_set()?,
                'F' => b.set_no_fill = true,
                _ => b.set_no_line = true,
            }
            continue;
        }
        // One or more groups of parameters: after the first, the command repeats; pairs after an `M` are lines, and `X` and `Y` alternate.
        let mut groups = 0usize;
        while let Some(group) = toks.get(at..at + n) {
            if !group.iter().all(|t| matches!(t, Tok::Param(_))) {
                break;
            }
            b.budget.take(1)?;
            let mut args: Vec<Q> = Vec::with_capacity(n);
            for t in group {
                if let Tok::Param(text) = t {
                    args.push(b.ctx.param_strict(text).ok_or(PathFault::Malformed)?);
                }
            }
            // What the group's expressions cost to read, before the group is made into rows (it may make none).
            b.ctx.charge(b.r)?;
            at += n;
            b.group(command, &args)?;
            groups += 1;
            command = match command {
                'M' => 'L',
                'X' => 'Y',
                'Y' => 'X',
                other => other,
            };
        }
        // The command ended before its first group was whole, or its parameters were not parameters.
        if groups == 0 {
            return Err(PathFault::Malformed);
        }
    }
    b.end_set()?;
    Ok(b.done.into_iter().map(|s| (s.rows, s.no_fill, s.no_line)).collect())
}

/// The mirrors a custom shape's `draw:enhanced-geometry` (its attributes `attrs`) gives the model as `FlipX` and `FlipY`, an object the reader does not
/// draw (a fontwork) among them (the bullet on flips, item 1). What [`read`] and the shape's caller do, for the first pass of a page to ask first.
pub(crate) fn mirrors(attrs: &Attrs<'_>) -> (bool, bool) {
    let flag = |local: &str| attrs.peek(Ns::Draw, local).and_then(units::boolean).unwrap_or(false);
    (flag("mirror-horizontal"), flag("mirror-vertical"))
}

/// Whether the geometry whose attributes `draw:text-path` and `svg:viewBox` have these values makes [`read`] stop **before it reads a glue point**: an object the reader does not
/// draw (a fontwork) returns at once, and so does a view box with no width or height (the shape is drawn as its frame). An extrusion is read whole. A custom shape that lists glue points and
/// is one of these has the four standard rows and none of the listed ones, so what its geometry lists says nothing of the rows it has: the writer asks this to count the points of the
/// geometry element a file held that are rows of the model. Each value is as the file spells it, `None` for no such attribute.
pub(crate) fn reads_no_glue_points(text_path: Option<&str>, view_box: Option<&str>) -> bool {
    let on = |value: Option<&str>| value.and_then(units::boolean).unwrap_or(false);
    on(text_path) || matches!(view_box.map(super::geometry::view_box), Some(Some(Err(_))))
}

/// How the geometry's type reads: a preset (`ooxml-*`), or another name.
pub(crate) fn preset_name(ty: &str) -> Option<&str> {
    ty.strip_prefix("ooxml-").filter(|n| !n.is_empty())
}

/// The `Geometry` sections of the preset `name` at the frame's size: one section for each of its
/// paths, as `Rel` rows of values (a share of the frame, y flipped), each row and cell charged as it is made. `None` for a name the gallery
/// does not hold.
fn preset_sections(r: &mut Reader, name: &str, space: Space, mods: &[f64]) -> Result<Option<Parts>, OdgError> {
    use kurbo::PathEl;
    let Some((geometry, dw, dh)) = self::preset::geometry_of(name, space.w, space.h, mods) else { return Ok(None) };
    if geometry.paths.len() > diacraft_doc::MAX_SECTIONS_PER_SHEET.saturating_sub(4) {
        return Err(OdgError::TooComplex { what: "subpaths in one shape", max: diacraft_doc::MAX_SECTIONS_PER_SHEET as u64 });
    }
    let share = |p: kurbo::Point| (round9(p.x / dw), round9(1.0 - p.y / dh));
    let mut out = Vec::with_capacity(geometry.paths.len());
    for sub in &geometry.paths {
        let mut rows: Vec<RowOut> = Vec::new();
        let mut start: Option<(f64, f64)> = None;
        let mut pen = (0.0, 0.0);
        for el in sub.path.elements() {
            let made: Option<RowOut> = match *el {
                PathEl::MoveTo(p) => {
                    let (x, y) = share(p);
                    start = Some((x, y));
                    pen = (x, y);
                    Some(("RelMoveTo", vec![("X", cells::plain(x)), ("Y", cells::plain(y))]))
                }
                PathEl::LineTo(p) => {
                    let (x, y) = share(p);
                    pen = (x, y);
                    Some(("RelLineTo", vec![("X", cells::plain(x)), ("Y", cells::plain(y))]))
                }
                PathEl::QuadTo(q, p) => {
                    let ((a, b), (x, y)) = (share(q), share(p));
                    pen = (x, y);
                    Some(("RelQuadBezTo", vec![("X", cells::plain(x)), ("Y", cells::plain(y)), ("A", cells::plain(a)), ("B", cells::plain(b))]))
                }
                PathEl::CurveTo(c1, c2, p) => {
                    let ((a, b), (c, d), (x, y)) = (share(c1), share(c2), share(p));
                    pen = (x, y);
                    Some((
                        "RelCubBezTo",
                        vec![
                            ("X", cells::plain(x)),
                            ("Y", cells::plain(y)),
                            ("A", cells::plain(a)),
                            ("B", cells::plain(b)),
                            ("C", cells::plain(c)),
                            ("D", cells::plain(d)),
                        ],
                    ))
                }
                // A close is a line back to the subpath's first point, left out when the pen is there already.
                PathEl::ClosePath => start.filter(|s| *s != pen).map(|(x, y)| {
                    pen = (x, y);
                    ("RelLineTo", vec![("X", cells::plain(x)), ("Y", cells::plain(y))])
                }),
            };
            if let Some((ty, cells_out)) = made {
                if rows.len() >= diacraft_doc::MAX_ROWS_PER_SECTION {
                    return Err(OdgError::TooComplex { what: "rows in one subpath", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
                }
                r.take_items(cost::ROW)?;
                r.take_cells(cells_out.len())?;
                rows.push((ty, cells_out));
            }
        }
        r.take_items(cost::SECTION)?;
        out.push((rows, sub.fill == self::preset::FillMode::None, !sub.stroke));
    }
    Ok(Some(out))
}

/// Reads `eg`, the `draw:enhanced-geometry` of a custom shape of `w` by `h` inches. `has_fill` and `has_stroke` are what
/// `hasfill` and `hasstroke` read. The element's own namespace declarations are in force: the caller entered it.
pub(crate) fn read<'t>(r: &mut Reader, Geometry { names, eg, space_of, budget, has, object_first }: Geometry<'_, 't>) -> Result<Custom, OdgError> {
    let mut attrs = names.attrs(eg);
    r.saw_attrs(attrs.len());
    let mut out = Custom::default();
    let Some(frame::Frame { ty, vb, space }) = frame::custom_frame(r, &mut attrs, space_of, object_first, &mut out) else {
        return Ok(out);
    };
    let mods = modifiers(r, attrs.peek(Ns::Draw, "modifiers"))?;
    let equations_in = frame::child_equations(names, eg)?;
    let (w, h, _u) = space_of;
    let mut ctx = Ctx {
        by_name: ByName::new(),
        vb,
        stretch: (
            attrs.peek(Ns::Draw, "path-stretchpoint-x").and_then(units::number_any).unwrap_or(0.0),
            attrs.peek(Ns::Draw, "path-stretchpoint-y").and_then(units::number_any).unwrap_or(0.0),
        ),
        log: (w * 2540.0, h * 2540.0),
        has_fill: has.0,
        has_stroke: has.1,
        mods,
        values: Vec::new(),
        work: equations::Work::default(),
        named_mods: BTreeSet::new(),
        unpaid: 0,
    };
    let user_rows = equation_rows(r, names, &equations_in, &mut ctx)?;
    out.as_box = false;
    let path = attrs.peek(Ns::Draw, "enhanced-path");
    frame::custom_path(r, &mut ctx, budget, space, path, ty, &mut out)?;
    text_block(r, &mut ctx, space, attrs.peek(Ns::Draw, "text-areas"), attrs.peek(Ns::Draw, "text-rotate-angle"), &mut out)?;
    out.standard_glue =
        !(attrs.peek(Ns::Draw, "glue-point-type") == Some("none") && attrs.peek(Ns::Draw, "glue-points").is_none_or(|g| g.trim().is_empty()));
    out.glue = listed_glue(r, &mut ctx, space, attrs.peek(Ns::Draw, "glue-points"), attrs.peek(Ns::Draw, "glue-point-leaving-directions"))?;
    let handles = handles(r, names, eg, &mut ctx, space)?;
    out.controls = handles.0;
    out.user = user_section(r, &mut ctx, user_rows, handles.1)?;
    r.report.work.equations = r.report.work.equations.saturating_add(ctx.work.equations);
    r.report.work.equation_ops = r.report.work.equation_ops.saturating_add(ctx.work.ops);
    r.report.work.equation_steps = r.report.work.equation_steps.saturating_add(ctx.work.steps);
    r.report.work.expression_bytes = r.report.work.expression_bytes.saturating_add(ctx.work.compiled);
    Ok(out)
}

/// The values of `draw:modifiers`: numbers separated by white space; one that is not a number reads as 0, with a warning.
fn modifiers(r: &mut Reader, text: Option<&str>) -> Result<Vec<f64>, OdgError> {
    let Some(text) = text else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for item in text.split_ascii_whitespace() {
        if out.len() >= diacraft_doc::MAX_ROWS_PER_SECTION {
            return Err(OdgError::TooComplex { what: "modifiers in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
        }
        out.push(units::number_any(item).unwrap_or_else(|| {
            r.warn("modifier_unreadable", || "a modifier is not a number; it reads as 0".to_owned());
            0.0
        }));
    }
    r.path_units(out.len());
    Ok(out)
}

/// The equations' `User` rows: compiled, evaluated once each in dependency order, and made into cells charged as they go.
fn equation_rows<'t>(r: &mut Reader, names: &mut Names<'t>, elements: &[&'t El], ctx: &mut Ctx<'t>) -> Result<Vec<Arc<Row>>, OdgError> {
    let mut sources: Vec<(&'t str, &'t str)> = Vec::with_capacity(elements.len());
    for el in elements {
        let mark = names.enter(el);
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        sources.push((attrs.peek(Ns::Draw, "name").unwrap_or(""), attrs.peek(Ns::Draw, "formula").unwrap_or("")));
        names.leave(mark);
    }
    for (i, (name, _)) in sources.iter().enumerate() {
        if !name.is_empty() {
            ctx.by_name.entry(name).or_insert(u32::try_from(i).unwrap_or(u32::MAX));
        }
    }
    let mut compiled: Vec<Compiled> = Vec::with_capacity(sources.len());
    for (_, formula) in &sources {
        r.path_units(1);
        ctx.work.compiled = ctx.work.compiled.saturating_add(formula.len() as u64);
        let c = equations::compile(formula, &ctx.by_name, &ctx.env());
        // What the compiled formula holds (its operations, names and translation) is held with the others of the shape until they are
        // evaluated: charged before the next is read. The cell's tree is charged by its nodes when the cell is made.
        r.take_model_bytes(c.bytes())?;
        for n in &c.mods {
            ctx.named_mods.insert(*n);
        }
        compiled.push(c);
    }
    ctx.evaluate(&compiled);
    let mut rows = Vec::with_capacity(compiled.len());
    for (i, c) in compiled.iter().enumerate() {
        let value = ctx.values.get(i).copied().unwrap_or(Eval { value: 0.0, error: None });
        let mut cell = match (&c.error, c.text.is_empty()) {
            (None, false) => r.forms.cell(&c.text, value.value, None),
            _ => cells::plain(0.0),
        };
        if let Some(code) = value.error {
            cell.error = Some(Arc::from(code));
            if c.error.is_some() {
                r.warn("equation_unreadable", || "an equation cannot be read; its cell is an error".to_owned());
            }
        }
        r.take_items(cost::ROW)?;
        r.take_cells(1)?;
        rows.push(named_row(&format!("ODFEq{i}"), vec![("Value", cell)]));
    }
    Ok(rows)
}

/// A row keyed by its name.
fn named_row(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    for (n, cell) in cells {
        row.cells.insert(CellName::new(n), cell);
    }
    Arc::new(row)
}

/// The `Geometry` sections of what the builder made, charged already.
fn sections_of(r: &mut Reader, parts: Parts) -> Result<Vec<Arc<Section>>, OdgError> {
    let mut out = Vec::with_capacity(parts.len());
    for (n, (rows, no_fill, no_line)) in parts.into_iter().enumerate() {
        let mut section = Section::new("Geometry", Some(u32::try_from(n).unwrap_or(u32::MAX)));
        let flags: &[(&str, bool)] = match (no_fill, no_line) {
            (true, true) => &[("NoShow", true)],
            (true, false) => &[("NoFill", true)],
            (false, true) => &[("NoLine", true)],
            (false, false) => &[],
        };
        for (name, on) in flags {
            if *on {
                r.take_items(cost::SECTION_CELLS)?;
                r.take_cells(1)?;
                section.cells.insert(CellName::new(name), cells::plain(1.0));
            }
        }
        for (i, (ty, cells)) in rows.into_iter().enumerate() {
            section.rows.push(row(u32::try_from(i + 1).unwrap_or(u32::MAX), Some(ty), cells));
        }
        out.push(Arc::new(section));
    }
    Ok(out)
}

/// `draw:text-areas`' first rectangle and `draw:text-rotate-angle`.
fn text_block(r: &mut Reader, ctx: &mut Ctx<'_>, space: Space, areas: Option<&str>, angle: Option<&str>, out: &mut Custom) -> Result<(), OdgError> {
    if let Some(areas) = areas {
        let tokens: Vec<&str> = areas.split_ascii_whitespace().collect();
        if let [l, t, rr, b, ..] = tokens.as_slice() {
            let (l, t, rr, b) = (ctx.param(l), ctx.param(t), ctx.param(rr), ctx.param(b));
            ctx.charge(r)?;
            if let Some(code) = [&l, &t, &rr, &b].iter().find_map(|q| q.err) {
                r.warn("text_areas_unreadable", || format!("a custom shape's text area is the error {code}; the text block is left to the frame"));
            } else {
                let vb = space.vb;
                let n = |v: f64| cells::number(v).text().to_owned();
                let (vw, vh, left, top) = (n(vb.width), n(vb.height), n(vb.left), n(vb.top));
                let text = |q: &Q| q.text();
                let width = format!("Width*(({})-({}))/{vw}", text(&rr), text(&l));
                let height = format!("Height*(({})-({}))/{vh}", text(&b), text(&t));
                let pin_x = format!("Width*((({})+({}))/2-{left})/{vw}", text(&l), text(&rr));
                let pin_y = format!("Height*(1-((({})+({}))/2-{top})/{vh})", text(&t), text(&b));
                let value = |a: &Q, z: &Q, size: f64, extent: f64| size * (z.v - a.v) / extent;
                let cells_out = [
                    ("TxtWidth", width, value(&l, &rr, space.w, vb.width), space.u.width),
                    ("TxtHeight", height, value(&t, &b, space.h, vb.height), space.u.height),
                    ("TxtPinX", pin_x, space.w * ((l.v + rr.v) / 2.0 - vb.left) / vb.width, space.u.width),
                    ("TxtPinY", pin_y, space.h * (1.0 - ((t.v + b.v) / 2.0 - vb.top) / vb.height), space.u.height),
                ];
                r.take_cells(cells_out.len())?;
                for (name, formula, v, unit) in cells_out {
                    out.text_block.push((name, formula_cell(&mut r.forms, &formula, v, unit)));
                }
            }
        }
    }
    if let Some(deg) = angle.and_then(units::angle_degrees).filter(|d| d.is_finite()) {
        out.text_turn = deg;
    }
    Ok(())
}

/// A custom shape's listed glue points, `draw:glue-points`: rows `IX` 4 on, `X` and `Y` by the mapping, the way out from
/// `draw:glue-point-leaving-directions` when it gives one.
fn listed_glue(r: &mut Reader, ctx: &mut Ctx<'_>, space: Space, points: Option<&str>, directions: Option<&str>) -> Result<Vec<Arc<Row>>, OdgError> {
    let Some(points) = points else { return Ok(Vec::new()) };
    // Counted before they are collected: a list longer than a section holds rows is refused first.
    if points.split_ascii_whitespace().count() / 2 > diacraft_doc::MAX_ROWS_PER_SECTION.saturating_sub(4) {
        return Err(OdgError::TooComplex { what: "glue points in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
    }
    let tokens: Vec<&str> = points.split_ascii_whitespace().collect();
    let angles: Vec<f64> = directions
        .map(|d| {
            d.split(|c: char| c == ';' || c == ',' || c.is_ascii_whitespace())
                .filter(|s| !s.is_empty())
                .map(|s| units::angle_degrees(s).unwrap_or(f64::NAN))
                .collect()
        })
        .unwrap_or_default();
    let mut rows = Vec::new();
    for (j, pair) in tokens.as_chunks::<2>().0.iter().enumerate() {
        let [px, py] = *pair;
        let (x, y) = (ctx.param(px), ctx.param(py));
        ctx.charge(r)?;
        let ix = u32::try_from(j + 4).unwrap_or(u32::MAX);
        let mut cells_out: Vec<(&'static str, Cell)> = vec![("X", glue_cell(r, space, Axis::X, &x)), ("Y", glue_cell(r, space, Axis::Y, &y))];
        if let Some(a) = angles.get(j).copied().filter(|a| a.is_finite()) {
            let (dx, dy) = (round15(a.to_radians().cos()), round15(-a.to_radians().sin()));
            cells_out.push(("DirX", cells::plain(dx)));
            cells_out.push(("DirY", cells::plain(dy)));
        }
        r.take_items(cost::ROW)?;
        r.take_cells(cells_out.len())?;
        rows.push(row(ix, None, cells_out));
    }
    Ok(rows)
}

/// An angle in degrees as radians' cosine or sine rounded to 15 places, as R16 says; `a` is read in degrees here.
fn round15(n: f64) -> f64 {
    let r = (n * 1.0e15).round() / 1.0e15;
    if r.is_finite() { r } else { 0.0 }
}

/// The cell of a glue point's coordinate: `Width*k` or the formula of R11.
fn glue_cell(r: &mut Reader, space: Space, axis: Axis, q: &Q) -> Cell {
    let (size, unit) = (space.size(axis), space.unit(axis));
    if let Some(code) = q.err {
        return error_cell(code, unit);
    }
    let share = space.share(axis, q.v);
    match &q.e {
        None => cells::share(&mut r.forms, Space::word(axis), share, size, unit),
        Some(e) => {
            let word = Space::word(axis);
            let part = space.share_text(axis, e);
            let text = if axis == Axis::X { format!("{word}*{part}") } else { format!("{word}*({part})") };
            formula_cell(&mut r.forms, &text, share * size, unit)
        }
    }
}

fn component(text: &str, vb: &ViewBox) -> Comp {
    let text = text.trim();
    if let Some(n) = text.strip_prefix('$') {
        return n.parse::<u32>().map_or(Comp::Formula, Comp::Modifier);
    }
    match text {
        "left" => Comp::Constant(vb.left),
        "top" => Comp::Constant(vb.top),
        "right" => Comp::Constant(vb.left + vb.width),
        "bottom" => Comp::Constant(vb.top + vb.height),
        "width" => Comp::Constant(vb.width),
        "height" => Comp::Constant(vb.height),
        _ => plain_number(text).map_or(Comp::Formula, Comp::Constant),
    }
}

/// The rows of the `Control` section (a formula spells it `Controls.`) of the editable handles, and the formulas of the modifiers they drive.
fn handles<'t>(r: &mut Reader, names: &mut Names<'t>, eg: &'t El, ctx: &mut Ctx<'_>, space: Space) -> Result<(Option<Section>, Driven), OdgError> {
    let mut section = Section::new(crate::sections::CONTROL, None);
    let mut driven = Driven::new();
    // `Row_<k>` names the handle by its place among the shape's handles, from 1 (so a row's name does not change with which handles before
    // it are editable).
    let mut k = 0usize;
    for child in eg.elements() {
        let mark = names.enter(child);
        if names.is(child, Ns::Draw, "handle") {
            let attrs = names.attrs(child);
            r.saw_attrs(attrs.len());
            k += 1;
            if section.rows.len() >= diacraft_doc::MAX_ROWS_PER_SECTION {
                names.leave(mark);
                return Err(OdgError::TooComplex { what: "handles in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
            }
            let editable = read_handle(r, &attrs, ctx, space, k, &mut driven)?;
            match editable {
                Some(handle_row) => section.rows.push(handle_row),
                None => r.keep("handle"),
            }
        }
        names.leave(mark);
    }
    Ok(((!section.rows.is_empty()).then_some(section), driven))
}

/// The cell of a handle's position on `axis` when the view-box value is `v`: `Width*<share>` or `Height*<share>`, every digit of the share (the formula of the modifier it
/// drives, `X/Width*<VW>` or `(1-Y/Height)*<VH>`, gives `v` back from it, and the y share is measured as that formula measures it: from the bottom of the frame). A share
/// that is not a finite number, or a value that is not, leaves the cell the number it was.
fn handle_cell(r: &mut Reader, space: Space, axis: Axis, v: f64) -> Cell {
    let (size, unit) = (space.size(axis), space.unit(axis));
    let k = space.share(axis, v);
    if k.is_finite() && (k * size).is_finite() {
        cells::share_exact(&mut r.forms, Space::word(axis), k, size, unit)
    } else {
        cells::length(k * size, unit)
    }
}

/// One handle: its `Control` row when it is Cartesian with a position of `$n`s, numbers and keywords, and has no range, mirror or switch.
fn read_handle(
    r: &mut Reader,
    attrs: &Attrs<'_>,
    ctx: &mut Ctx<'_>,
    space: Space,
    k: usize,
    driven: &mut Driven,
) -> Result<Option<Arc<Row>>, OdgError> {
    let polar = attrs.peek(Ns::Draw, "handle-polar").is_some();
    let switched = attrs.peek(Ns::Draw, "handle-switched").and_then(units::boolean).unwrap_or(false)
        || attrs.peek(Ns::Draw, "handle-mirror-horizontal").and_then(units::boolean).unwrap_or(false)
        || attrs.peek(Ns::Draw, "handle-mirror-vertical").and_then(units::boolean).unwrap_or(false);
    let pair = attrs.peek(Ns::Draw, "handle-position");
    let (px, py) = match (attrs.peek(Ns::Draw, "handle-position-x"), attrs.peek(Ns::Draw, "handle-position-y"), pair) {
        (Some(x), Some(y), _) => (x, y),
        (_, _, Some(both)) => {
            let mut it = both.split_ascii_whitespace();
            match (it.next(), it.next()) {
                (Some(x), Some(y)) => (x, y),
                _ => return Ok(None),
            }
        }
        _ => return Ok(None),
    };
    // Polar, ranged, mirrored and switched handles are kept and not editable. A range is any `draw:handle-range-*` or
    // `draw:handle-radius-range-*` attribute.
    let ranged = attrs.iter().any(|a| a.ns == Ns::Draw && (a.local.starts_with("handle-range-") || a.local.starts_with("handle-radius-range-")));
    if polar || switched || ranged {
        return Ok(None);
    }
    let (cx, cy) = (component(px, &space.vb), component(py, &space.vb));
    let value = |ctx: &Ctx<'_>, c: &Comp| match c {
        Comp::Modifier(n) => Some(ctx.mods.get(*n as usize).copied().unwrap_or(0.0)),
        Comp::Constant(v) => Some(*v),
        Comp::Formula => None,
    };
    let (Some(vx), Some(vy)) = (value(ctx, &cx), value(ctx, &cy)) else { return Ok(None) };
    let name = format!("Row_{k}");
    let (x, y) = (space.w * space.share(Axis::X, vx), space.h * space.share(Axis::Y, vy));
    // The position is a share of the frame, so that a resize of the shape moves the handle with it and the modifier it drives, which reads the share back, stays what the
    // file says (`$n` is a value of the view box, which the frame maps).
    let (x_cell, y_cell) = (handle_cell(r, space, Axis::X, vx), handle_cell(r, space, Axis::Y, vy));
    let n = |v: f64| cells::number(v).text().to_owned();
    if let Comp::Modifier(m) = cx {
        let origin = if space.vb.left == 0.0 { String::new() } else { format!("+{}", n(space.vb.left)) };
        driven.entry(m).or_insert_with(|| format!("Controls.{name}.X/Width*{}{origin}", n(space.vb.width)));
        ctx.named_mods.insert(m);
    }
    if let Comp::Modifier(m) = cy {
        let origin = if space.vb.top == 0.0 { String::new() } else { format!("+{}", n(space.vb.top)) };
        driven.entry(m).or_insert_with(|| format!("(1-Controls.{name}.Y/Height)*{}{origin}", n(space.vb.height)));
        ctx.named_mods.insert(m);
    }
    let cells_out = vec![
        ("X", x_cell),
        ("Y", y_cell),
        ("XDyn", r.forms.cell(&format!("Controls.{name}.X"), x, space.u.width)),
        ("YDyn", r.forms.cell(&format!("Controls.{name}.Y"), y, space.u.height)),
    ];
    r.take_items(cost::ROW)?;
    r.take_cells(cells_out.len())?;
    let mut handle_row = Row { name: Some(Arc::from(name.as_str())), ..Row::default() };
    for (cell_name, cell) in cells_out {
        handle_row.cells.insert(CellName::new(cell_name), cell);
    }
    Ok(Some(Arc::new(handle_row)))
}

/// The `User` section: `ODFMod<n>` for each modifier, as the number or, when a handle drives it, the formula of R13, and a row of 0 for
/// each modifier past the list that a formula names, then the equations' rows.
fn user_section(r: &mut Reader, ctx: &mut Ctx<'_>, equations: Vec<Arc<Row>>, driven: Driven) -> Result<Option<Section>, OdgError> {
    let past: Vec<u32> = ctx.named_mods.iter().copied().filter(|n| *n as usize >= ctx.mods.len()).collect();
    let rows = ctx.mods.len() + past.len() + equations.len();
    if rows == 0 {
        return Ok(None);
    }
    if rows > diacraft_doc::MAX_ROWS_PER_SECTION {
        return Err(OdgError::TooComplex { what: "modifiers and equations in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
    }
    r.take_items(cost::SECTION)?;
    let mut section = Section::new(crate::sections::USER, None);
    for (n, v) in ctx.mods.clone().into_iter().enumerate() {
        let n = u32::try_from(n).unwrap_or(u32::MAX);
        let cell = match driven.get(&n) {
            Some(formula) => r.forms.cell(formula, v, None),
            None => cells::plain(v),
        };
        r.take_items(cost::ROW)?;
        r.take_cells(1)?;
        section.rows.push(named_row(&format!("ODFMod{n}"), vec![("Value", cell)]));
    }
    for n in past {
        r.warn("modifier_missing", || "a formula names a modifier past the end of draw:modifiers; it reads as 0".to_owned());
        r.take_items(cost::ROW)?;
        r.take_cells(1)?;
        let cell = match driven.get(&n) {
            Some(formula) => r.forms.cell(formula, 0.0, None),
            None => cells::plain(0.0),
        };
        section.rows.push(named_row(&format!("ODFMod{n}"), vec![("Value", cell)]));
    }
    section.rows.extend(equations);
    Ok(Some(section))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/elements/custom/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/read/elements/custom/kani_proofs.rs"]
mod kani_proofs;
