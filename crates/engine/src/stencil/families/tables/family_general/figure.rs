//! The builder of the General batch's observed figures: the Basic, Blocks, Decorative, Graph and Math and Venn Diagram masters whose facts
//! `/` records.
//!
//! A family module holds its spec's facts (`facts.rs`: sizes by units, connection points, control handles, locks, menu rows and search words) and
//! drawing functions that are DiaCraft's own geometry, written from the spec's words about the look (M18). A drawing function writes into a [`Pen`],
//! and [`apply`] puts what the pen holds on a master's shape. Every coordinate that is no constant is a formula (`Width*0.5`, `Controls.Row_1`) with
//! no cached value, which the master's build works out, so a table never repeats a number a formula computes and a resize or a moved handle reshapes
//! the figure. The rules are a figure reads its handle held to its limits;
//! The rule for fixed lengths is on [`mm`].

mod bands;
mod e;
mod member;
mod path;
mod pen;

pub(in crate::stencil) use bands::{banded, enclosed, filled, grouped_over, inked, painted};
pub(in crate::stencil) use e::E;
pub(in crate::stencil) use member::Member;
pub(in crate::stencil) use path::{Path, Seg};
pub(in crate::stencil) use pen::{Pen, UserValue};

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Row, RowKey, Rows, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value};

use crate::stencil::group_master::{Factor, drop_factor};
use crate::stencil::maths::SameMaths;
use crate::stencil::meta::{Units, exact_length};
use crate::stencil::{MASTER_SHAPE_ID, number_text};

const MM_PER_INCH: f64 = 25.4;

/// The constant 0.
pub(in crate::stencil) const Z: E = E::N(0.0);

/// The row of a member's text handle.
const TEXT_HANDLE: &str = "Row_1";

/// What kind of shape a master is (spec M4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Kind {
    TwoD,
    /// A group of that many members.
    Group(u8),
    /// A shape with begin and end points, of that many members (0 for a shape of one piece).
    OneD(u8),
}

/// A connection point as the spec records it (M7): the place as shares of the box (in inches in the shape's own frame for a one-dimensional master), and the way a connector arrives, in
/// degrees anticlockwise from the x axis (`None` for no direction).
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Mark {
    pub x: f64,
    pub y: f64,
    pub arrival: Option<f64>,
    /// An inward and outward point (`Type` 2); the rest are inward (`Type` 0).
    pub both: bool,
    /// The name of the row, for a point the spec names.
    pub row: Option<&'static str>,
}

/// A control handle as the spec records it (M8): the place as shares of the box (inches for a one-dimensional master) and its two behaviour codes.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Handle {
    pub name: Option<&'static str>,
    pub hidden: bool,
    pub x: f64,
    pub y: f64,
    pub xcon: u8,
    pub ycon: u8,
    pub glue: bool,
}

/// A shortcut-menu row as the spec records it (M11): its label and how the menu shows it.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Act {
    pub label: &'static str,
    #[cfg_attr(not(test), expect(dead_code, reason = "the catalogue writes how a row shows; the tests read it"))]
    pub hidden: bool,
    pub flyout: bool,
    pub separator: bool,
}

/// What the spec records of a master. The drawing reads the points, handles, locks, rows and `User` values; the family's tests hold the catalogue's names, sizes and order to the rest.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the names, places and sizes are an independent transcription that the tests hold the catalogue's tables to")
)]
#[derive(Debug)]
pub(in crate::stencil) struct Facts {
    pub id: &'static str,
    /// The name a person reads (M1).
    pub name: &'static str,
    /// The universal name of the reference master, the key that maps a drawing's master to DiaCraft's.
    pub imported: &'static str,
    /// The place in DiaCraft's order, from 1.
    pub place: u16,
    /// The place in the reference stencil, from 1: its first ones are the stencil's Quick Shapes.
    pub reference_place: u16,
    pub kind: Kind,
    /// The width and height in millimetres (M5, the metric file); for a one-dimensional master, the frame it reads, whose height may be 0.
    pub metric_mm: (f64, f64),
    /// The size in inches of the US file with the number of repositories it rests on, where M5 gives one: `None` means unknown.
    pub us_in: Option<(f64, f64, u16)>,
    /// For a one-dimensional master, the way from its begin to its end in the metric file, in millimetres.
    pub vector_mm: Option<(f64, f64)>,
    pub points: &'static [Mark],
    pub handles: &'static [Handle],
    /// The protection cells that are on (M9).
    pub locks: &'static [&'static str],
    pub actions: &'static [Act],
    /// The `User` values the tester read (M12), as the spec writes them.
    pub user: &'static [(&'static str, &'static str)],
    pub search: &'static str,
}

impl Facts {
    /// The width and height of the metric file's drop, in inches.
    pub(in crate::stencil) fn metric_inches(&self) -> (f64, f64) {
        (self.metric_mm.0 / MM_PER_INCH, self.metric_mm.1 / MM_PER_INCH)
    }

    pub(in crate::stencil) fn one_d(&self) -> bool {
        matches!(self.kind, Kind::OneD(_))
    }
}

/// `Width*k`.
pub(in crate::stencil) fn w(k: f64) -> E {
    E::W(k)
}

/// `Height*k`.
pub(in crate::stencil) fn h(k: f64) -> E {
    E::H(k)
}

/// A formula.
pub(in crate::stencil) fn f(text: impl Into<String>) -> E {
    E::F(text.into())
}

/// The share of the side `of` (`Width` or `Height`) that `text` says (`0`, the side, the side times a number, either with a minus), if it says one.
fn share_of_side(text: &str, of: &str) -> Option<f64> {
    let mut rest = text;
    let mut negative = false;
    while let Some(after) = rest.strip_prefix('-') {
        negative = !negative;
        rest = after;
    }
    let share = match rest {
        "0" => 0.0,
        _ if rest == of => 1.0,
        _ => rest.strip_prefix(of)?.strip_prefix('*')?.parse().ok()?,
    };
    Some(if negative { -share } else { share })
}

/// The share `k` of the side `of`.
fn side(of: &str, k: f64) -> E {
    if of == "Width" { w(k) } else { h(k) }
}

/// The place `text` along `of`, seen from the other side of the box. A place that is a share of the side stays one, which a writer reads as the box's own point.
pub(in crate::stencil) fn mirrored_place(text: &str, of: &str) -> E {
    share_of_side(text, of).map_or_else(|| f(format!("{of}-({text})")), |k| side(of, 1.0 - k))
}

/// The place `offset` from the middle of the side `of`, a share of the side where the offset is one.
pub(in crate::stencil) fn from_middle(offset: &str, of: &str) -> E {
    share_of_side(offset, of).map_or_else(|| f(format!("{of}*0.5+{offset}")), |k| side(of, 0.5 + k))
}

fn constant_length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

/// A length of `n` inches that shows points, as line weights and text sizes do, on a metric page too.
fn points_cell(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("PT")
}

fn constant_number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// The text of a fixed length of `mm` millimetres on the master's paper, which follows the page's drop scale (ours: a fixed
/// length, a corner radius or a depth, is written times the factor that a drop beyond the range of eight of the page's drawing scale wrote).
pub(in crate::stencil) fn mm(mm: f64) -> String {
    format!("{}*{}", number_text(mm / MM_PER_INCH), drop_factor(Factor::Shape))
}

/// A place of a one-dimensional master, given in inches of its own frame, which follows the page's drop scale as a fixed length does.
pub(in crate::stencil) fn own_inches(inches: f64) -> E {
    if inches == 0.0 { E::N(0.0) } else { E::F(mm(inches * MM_PER_INCH)) }
}

/// The same inside a member of a group, whose factor is the group's.
pub(in crate::stencil) fn mm_member(mm: f64) -> String {
    format!("{}*{}", number_text(mm / MM_PER_INCH), drop_factor(Factor::Group))
}

fn section_of(name: &str, ix: Option<u32>, flags: Vec<(&str, Cell)>, rows: Vec<Arc<Row>>) -> Section {
    let cells = flags.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect();
    Section { cells, rows: Rows::from(rows), ..Section::new(name, ix) }
}

fn row_of(ix: Option<u32>, name: Option<&str>, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let cells = cells.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect();
    Arc::new(Row { ix, name: name.map(Arc::from), row_type: row_type.map(Arc::from), cells, ..Row::default() })
}

fn seg_row(ix: u32, seg: &Seg) -> Arc<Row> {
    match seg {
        Seg::Move(x, y) => row_of(Some(ix), None, Some("MoveTo"), vec![("X", x.cell()), ("Y", y.cell())]),
        Seg::Line(x, y) => row_of(Some(ix), None, Some("LineTo"), vec![("X", x.cell()), ("Y", y.cell())]),
        Seg::Arc { to, via, ratio } => row_of(
            Some(ix),
            None,
            Some("EllipticalArcTo"),
            vec![
                ("X", to.0.cell()),
                ("Y", to.1.cell()),
                ("A", via.0.cell()),
                ("B", via.1.cell()),
                ("C", constant_number(0.0)),
                ("D", ratio.number_cell()),
            ],
        ),
        Seg::Ellipse { centre, rx, ry } => {
            // The centre, a point to its right and a point above it.
            let right = centre.0.plus(rx);
            let above = centre.1.plus(ry);
            row_of(
                Some(ix),
                None,
                Some("Ellipse"),
                vec![
                    ("X", centre.0.cell()),
                    ("Y", centre.1.cell()),
                    ("A", right.cell()),
                    ("B", centre.1.cell()),
                    ("C", centre.0.cell()),
                    ("D", above.cell()),
                ],
            )
        }
    }
}

/// The `Geometry` sections of `paths`, `IX` 0 up.
pub(in crate::stencil) fn geometry(paths: &[Path]) -> Vec<Arc<Section>> {
    paths
        .iter()
        .enumerate()
        .map(|(n, path)| {
            let flag = |on: bool| constant_number(if on { 1.0 } else { 0.0 });
            let no_show = path.hidden.as_ref().map_or_else(|| constant_number(0.0), |formula| Cell::with_formula(formula, None));
            let flags = vec![
                ("NoFill", flag(!path.fill)),
                ("NoLine", flag(!path.stroke)),
                ("NoShow", no_show),
                ("NoSnap", flag(false)),
                ("NoQuickDrag", flag(false)),
            ];
            let rows = path.segs.iter().enumerate().map(|(i, seg)| seg_row(u32::try_from(i + 1).unwrap_or(u32::MAX), seg)).collect();
            Arc::new(section_of("Geometry", Some(u32::try_from(n).unwrap_or(u32::MAX)), flags, rows))
        })
        .collect()
}

/// The way a connector leaves a point that one arrives at going `arrival` degrees (`DirX`, `DirY`); no direction is 0, 0.
pub(in crate::stencil) fn leaving(arrival: Option<f64>) -> (f64, f64) {
    match arrival {
        None => (0.0, 0.0),
        Some(degrees) => {
            let turn = (degrees + 180.0).to_radians();
            // Six places keep an axis an axis: the cosine of 90 degrees is not left a hair from 0.
            let tidy = |v: f64| {
                let v = (v * 1.0e6).round() / 1.0e6;
                if v == 0.0 { 0.0 } else { v }
            };
            (tidy(turn.same_cos()), tidy(turn.same_sin()))
        }
    }
}

/// The `Connection` section: the points the spec records, at the formulas the pen set for the ones that follow a handle.
fn connections(pen: &Pen) -> Option<Arc<Section>> {
    if pen.facts.points.is_empty() {
        return None;
    }
    let one_d = pen.facts.one_d();
    let rows = pen
        .facts
        .points
        .iter()
        .enumerate()
        .map(|(i, mark)| {
            let ix = u32::try_from(i).unwrap_or(u32::MAX);
            let (x, y) = match pen.points.iter().rev().find(|(at, _, _)| *at == i) {
                Some((_, x, y)) => (x.cell(), y.cell()),
                None if one_d => (own_inches(mark.x).cell(), own_inches(mark.y).cell()),
                None => (w(mark.x).cell(), h(mark.y).cell()),
            };
            let (dx, dy) = leaving(mark.arrival);
            let kind = if mark.both { 2.0 } else { 0.0 };
            let cells = vec![("X", x), ("Y", y), ("DirX", constant_number(dx)), ("DirY", constant_number(dy)), ("Type", constant_number(kind))];
            match mark.row {
                Some(name) => row_of(None, Some(name), None, cells),
                None => row_of(Some(ix), None, None, cells),
            }
        })
        .collect();
    Some(Arc::new(section_of("Connection", None, Vec::new(), rows)))
}

/// The `Control` section (a formula spells it `Controls.`): a row for each handle the spec records.
fn controls(pen: &Pen) -> Option<Arc<Section>> {
    if pen.facts.handles.is_empty() {
        return None;
    }
    let one_d = pen.facts.one_d();
    let rows = pen
        .facts
        .handles
        .iter()
        .enumerate()
        .map(|(i, handle)| {
            let name = pen.row_of(i);
            let (x, y) = match pen.handles.iter().rev().find(|(at, _, _)| *at == i) {
                Some((_, x, y)) => (x.clone(), y.clone()),
                None => default_place(handle, one_d, pen.facts.metric_inches()),
            };
            let cells = vec![
                ("X", x.cell()),
                ("Y", y.cell()),
                ("XDyn", E::F(format!("Controls.{name}")).cell()),
                ("YDyn", E::F(format!("Controls.{name}.Y")).cell()),
                ("XCon", constant_number(f64::from(handle.xcon))),
                ("YCon", constant_number(f64::from(handle.ycon))),
                ("CanGlue", constant_number(if handle.glue { 1.0 } else { 0.0 }).with_unit("BOOL")),
            ];
            row_of(None, Some(&name), None, cells)
        })
        .collect();
    Some(Arc::new(section_of("Control", None, Vec::new(), rows)))
}

/// The formulas a handle starts with when the drawing sets none: shares of the box, and where the spec says it keeps a distance (codes 2 to 4), that distance.
fn default_place(handle: &Handle, one_d: bool, metric: (f64, f64)) -> (E, E) {
    if one_d {
        return (own_inches(handle.x), own_inches(handle.y));
    }
    let axis = |code: u8, share: f64, size: f64, of: &str| {
        let millimetres = |share_of: f64| mm(share_of * size * MM_PER_INCH);
        match code % 5 {
            // Moves with the shape in proportion.
            0 | 1 => {
                if of == "Width" {
                    w(share)
                } else {
                    h(share)
                }
            }
            // Keeps its distance from the left edge or the bottom.
            2 => E::F(millimetres(share)),
            // Keeps its distance from the centre.
            3 => E::F(format!("{of}*0.5+{}", millimetres(share - 0.5))),
            // Keeps its distance from the right edge or the top.
            _ => E::F(format!("{of}-{}", millimetres(1.0 - share))),
        }
    };
    (axis(handle.xcon, handle.x, metric.0, "Width"), axis(handle.ycon, handle.y, metric.1, "Height"))
}

/// The row name of a menu label: its letters and digits.
pub(in crate::stencil) fn row_name(label: &str) -> String {
    label.chars().filter(char::is_ascii_alphanumeric).collect()
}

/// Gives a one-dimensional figure that has a height, or whose ends are not level, or that places its own text block, a frame of its own (**GEN-1D-1**, ours; a drop keeps it):
/// its ends the master's vector apart (the US length where the spec records one, along the same line), the pin midway between them, the width their distance, the angle
/// theirs, and the height the figure's, a fixed length. Another level figure of no height keeps the frame every link of that kind drops with. A drop would write that frame
/// over a text block of the figure's own, which then no longer follows its handles.
pub(in crate::stencil) fn frame(facts: &Facts, units: Units, shape: &mut Shape) {
    let (_, metric_high) = facts.metric_mm;
    let own_text = shape.sheet.cell("TxtPinX").is_some();
    let Some((vx, vy)) = facts.vector_mm.filter(|(_, vy)| facts.one_d() && (metric_high != 0.0 || *vy != 0.0 || own_text)) else { return };
    // The metric vector is the spec's own; a US length is laid along the same line.
    let (scale, high) = match (units, facts.us_in) {
        (Units::Us, Some((long, high, _))) => (long * MM_PER_INCH / vx.same_hypot(vy), high * MM_PER_INCH),
        _ => (1.0, metric_high),
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The ends keep every digit of the vector, which a drop reads from these cells.
    for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", vx * scale / MM_PER_INCH), ("EndY", vy * scale / MM_PER_INCH)] {
        put(sheet, &CellAddr::direct(name), exact_length(value));
    }
    let height = if high == 0.0 { "0".to_owned() } else { mm(high) };
    for (name, formula) in [
        ("PinX", "GUARD((BeginX+EndX)/2)"),
        ("PinY", "GUARD((BeginY+EndY)/2)"),
        ("Width", "GUARD(SQRT((EndX-BeginX)^2+(EndY-BeginY)^2))"),
        ("Height", height.as_str()),
        ("LocPinX", "Width*0.5"),
        ("LocPinY", "Height*0.5"),
        ("Angle", "GUARD(ATAN2(EndY-BeginY,EndX-BeginX))"),
    ] {
        let cell = Cell::with_formula(formula, None);
        put(sheet, &CellAddr::direct(name), if name == "Angle" { cell } else { cell.with_unit("IN") });
    }
}

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none; a write it does refuse (a row a drawing
/// deleted) is reported and leaves the sheet as it was, never taking the build down.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    if let Err(why) = sheet.set_cell(addr, cell) {
        log::warn!("a built cell at {addr:?} was refused: {why}");
    }
}

/// Finishes the shortcut-menu rows the catalogue has written: a flyout item, a separator above an item, and the tick of a row whose effect follows a cell.
fn finish_menu(pen: &Pen, sheet: &mut Sheet) {
    let Some(section) = sheet.sections.iter().find(|s| s.name.as_str() == "Actions") else { return };
    let rows: Vec<Arc<str>> = section.rows.iter().filter_map(|row| row.name.clone()).collect();
    for name in rows {
        let Some(act) = pen.facts.actions.iter().find(|act| *name == *row_name(act.label)) else { continue };
        let checked = pen.ticks.iter().find(|(label, _)| *label == act.label).map(|(_, formula)| formula.as_str());
        let mut boolean =
            |cell: &str, value: Cell| put(sheet, &CellAddr::in_row("Actions", None, RowKey::name(name.as_ref()), cell), value.with_unit("BOOL"));
        if act.flyout {
            boolean("FlyoutChild", constant_number(1.0));
        }
        if act.separator {
            boolean("BeginGroup", constant_number(1.0));
        }
        if let Some(formula) = checked {
            boolean("Checked", Cell::with_formula(formula, None));
        }
    }
}

/// The `User` section: the rows the drawing holds.
fn users(pen: &Pen) -> Option<Arc<Section>> {
    if pen.users.is_empty() {
        return None;
    }
    let rows = pen
        .users
        .iter()
        .map(|(name, value)| {
            let cell = match value {
                UserValue::Number(e) => e.number_cell(),
                UserValue::Length(e) => e.cell(),
                UserValue::Flag(on) => constant_number(if *on { 1.0 } else { 0.0 }).with_unit("BOOL"),
                UserValue::Point(text) => Cell::constant(Value::from_text(text)).with_unit("PNT"),
            };
            row_of(None, Some(name), None, vec![("Value", cell)])
        })
        .collect();
    Some(Arc::new(section_of("User", None, Vec::new(), rows)))
}

/// A `Character` section of one row that gives the text its size, in inches.
fn character(size: f64) -> Arc<Section> {
    let row = row_of(Some(0), None, None, vec![("Size", points_cell(size))]);
    Arc::new(section_of("Character", None, Vec::new(), vec![row]))
}

/// The `Control` section of a member whose handle sets where its words stand: moved in both directions, gluing to nothing (codes 0, 0).
fn text_control(x: E, y: E) -> Arc<Section> {
    let cells = vec![
        ("X", x.cell()),
        ("Y", y.cell()),
        ("XDyn", E::F(format!("Controls.{TEXT_HANDLE}")).cell()),
        ("YDyn", E::F(format!("Controls.{TEXT_HANDLE}.Y")).cell()),
        ("XCon", constant_number(0.0)),
        ("YCon", constant_number(0.0)),
        ("CanGlue", constant_number(0.0).with_unit("BOOL")),
    ];
    Arc::new(section_of("Control", None, Vec::new(), vec![row_of(None, Some(TEXT_HANDLE), None, cells)]))
}

/// A member's shape: its frame as guarded formulas of the group, its paths and its own cells.
fn member_shape(place: usize, member: &Member) -> Shape {
    let id = MASTER_SHAPE_ID.saturating_add(1).saturating_add(u32::try_from(place).unwrap_or(u32::MAX));
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let frame = member
        .frame
        .clone()
        .unwrap_or_else(|| [format!("{group}!Width*0.5"), format!("{group}!Height*0.5"), format!("{group}!Width"), format!("{group}!Height")]);
    let mut cells: Vec<(&str, Cell)> = Vec::new();
    for (name, text) in ["PinX", "PinY", "Width", "Height"].into_iter().zip(frame.iter()) {
        cells.push((name, Cell::with_formula(&format!("GUARD({text})"), None).with_unit("IN")));
    }
    cells.push(("LocPinX", Cell::with_formula("Width*0.5", None).with_unit("IN")));
    cells.push(("LocPinY", Cell::with_formula("Height*0.5", None).with_unit("IN")));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        cells.push((flat, constant_number(0.0)));
    }
    for (name, cell) in &member.cells {
        cells.push((name, cell.clone()));
    }
    let handle = member.text_handle.as_ref().map(|(x, y)| {
        cells.push(("TxtPinX", E::F(format!("Controls.{TEXT_HANDLE}")).cell()));
        cells.push(("TxtPinY", E::F(format!("Controls.{TEXT_HANDLE}.Y")).cell()));
        text_control(E::F((*x).to_owned()), E::F(y.clone()))
    });
    let sheet = Sheet {
        links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells: cells.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect(),
        sections: geometry(&member.paths).into_iter().chain(member.text_height.map(character)).chain(handle).collect(),
        ..Sheet::default()
    };
    let text = member.text.map(|words| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    Shape {
        id,
        name: Some(Arc::from(member.name)),
        name_u: Some(Arc::from(member.name)),
        kind: ShapeType::Shape,
        sheet: Arc::new(sheet),
        text,
        ..Shape::new(id)
    }
}

/// Puts what the pen holds on the shape of a master, in the place of whatever geometry and points it had: the `Geometry` sections, the `Connection`
/// points, the `Control` rows, the `User` rows, the protection cells and the members of a group; and it finishes the shortcut-menu rows the
/// catalogue has written (their flyouts, separators and ticks).
pub(in crate::stencil) fn apply(pen: Pen, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let sized = pen.text_size.is_some();
    sheet.remove_sections(|s| matches!(s.name.as_str(), "Geometry" | "Connection" | "Control") || (sized && s.name.as_str() == "Character"));
    let made = geometry(&pen.paths).into_iter().chain(connections(&pen)).chain(controls(&pen)).chain(users(&pen)).chain(pen.text_size.map(character));
    for section in made {
        sheet.push_section(section);
    }
    finish_menu(&pen, sheet);
    for lock in pen.facts.locks {
        put(sheet, &CellAddr::direct(lock), constant_number(1.0));
    }
    for (name, cell) in &pen.cells {
        put(sheet, &CellAddr::direct(name), cell.clone());
    }
    if let Some(words) = pen.words {
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    }
    if !pen.members.is_empty() {
        grouped(shape, &pen.members);
    }
}

/// Makes `shape` a group of `members`, in the place of whatever it held.
pub(in crate::stencil) fn grouped(shape: &mut Shape, members: &[Member]) {
    shape.kind = ShapeType::Group;
    shape.children = ShapeList::from_vec(members.iter().enumerate().map(|(place, m)| Arc::new(member_shape(place, m))).collect());
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_general/figure/harness_tests.rs"]
pub(crate) mod harness_tests;

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_general/figure/fixtures.rs"]
mod fixtures;
