//! The vocabulary the Extras stencils' masters are written in, and the finisher that turns a [`Plan`] into the cells of a master.
//!
//! The two stencils (`connectors`, `callouts`) hold links and annotation marks whose figures follow their two ends, their control handles and their Shape Data, which no outline of shares of a
//! box can say. A master is therefore a [`Plan`]: how its frame follows its ends ([`Frame`]), its paths as formulas, its control handles, `User` rows, shortcut-menu items, connection points,
//! locks, text block and style. **Our own drawing**: every figure is written from the spec's words about the look (M18) and the numbers it observed (sizes, handle places, text
//! blocks); no picture of another product is traced.
//!
//! **Formulas and lengths.** A path, handle, point or text cell is a formula as text, with no value: the build of the master settles it. A fixed length is written `{n}`, millimetres, and
//! becomes `n mm*IF(DropOnPageScale>0,DropOnPageScale,1)`, so that a length stays as long on paper when a drop is beyond the range of eight of the page's drawing scale.

#[path = "plan/handle.rs"]
mod handle;
#[path = "plan/item.rs"]
mod item;
#[path = "plan/phases.rs"]
mod phases;

pub(super) use handle::Handle;
pub(crate) use item::Item;
pub(crate) use item::{Effect, High, Straight};

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, Text, TextPart, Value};

use crate::formatting::Rgb;
use crate::stencil::meta::exact_length;
use crate::stencil::{Units, flagged_section, length, plain, put, row};

/// A block over the whole frame, centred.
pub(super) const WHOLE: Block = Block {
    pt: 8.0,
    align: Align::Centre,
    pin: ("Width*0.5", "Height*0.5"),
    size: ("Width", "Height"),
    loc: None,
    angle: "0",
    margin_pt: 4.0,
    words: "",
};

/// The connectors' common style (S-R4 (S)): a hairline in black, filled black where a figure is filled.
pub(super) const HAIR: Look = Look { weight_pt: 0.24, fill_pattern: 1, fill: Some(Rgb(0, 0, 0)), ink: None, begin: 0, end: 0 };

/// A plan that says nothing: a table's base.
pub(super) const PLAIN: Plan = Plan {
    frame: Frame::Level,
    vector: (0.0, 0.0),
    paths: &[],
    handles: &[],
    user: &[],
    settings: &[],
    items: &[],
    points: &[],
    locks: &[],
    block: WHOLE,
    look: HAIR,
    glue: 0,
    tie: false,
    measure: false,
    filled_body: false,
};

/// The base of a plan whose shape may glue dynamically (M12).
pub(super) const GLUING: Plan = Plan { glue: 3, ..PLAIN };

/// The factor a drop beyond the range of eight writes, as a shape of one piece reads it.
const FACTOR: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";

/// One piece of a path. The path begins with a move.
#[derive(Clone, Copy)]
pub(super) enum Seg {
    M(F, F),
    L(F, F),
    /// An arc of a circle from the pen to `to` through `via`.
    A {
        to: Xy,
        via: Xy,
    },
    /// The ellipse with this centre, a point on its right and a point on top: the whole path.
    Oval {
        centre: Xy,
        right: Xy,
        top: Xy,
    },
}

/// One `Geometry` section.
#[derive(Clone, Copy)]
pub(super) struct Path {
    pub fill: bool,
    pub line: bool,
    /// `NoShow` as a formula (`User.Left=0`): the path is not drawn while it is true.
    pub hide: Option<F>,
    pub segs: &'static [Seg],
}

/// The start value of a `User` cell a menu item writes: a constant, which an effect rewrites.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Setting {
    Number(f64),
    Bool(bool),
}

/// How a master's frame follows its two ends, or its own size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Frame {
    /// The routed connector of DiaCraft's own: its frame is the connector tool's.
    Routed,
    /// Level: `Width` and `Height` are the end's place from the begin, signs and all.
    Level,
    /// Level, with `Width` and `Height` never negative: an end left of or under the begin flips the frame.
    Flipped,
    /// Level, `Width` never negative and `Height` signed.
    FlippedX,
    /// Level, `Width` the end's place along x and `Height` a length of its own; the end is `User.EndLocalY` up.
    LevelHeight(F),
    /// Along the line: `Width` is the length, the angle follows the ends and the begin is `base` of `Height` up the frame.
    Rotating { height: F, base: F },
    /// Turned a quarter, with the pin at the end, which stands at `(x, y)` of the frame.
    Upright { width: F, height: F, x: F, y: F },
    /// No box at all: the pin is the begin.
    Point,
    /// A two-dimensional shape of this size, turned by the angle (a formula).
    Box { width: F, height: F, angle: F },
}

/// The horizontal alignment of a master's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Align {
    Left,
    Centre,
}

/// The text block of a master.
#[derive(Clone, Copy)]
pub(super) struct Block {
    pub pt: f64,
    pub align: Align,
    /// Where the block's pin stands in the shape.
    pub pin: Xy,
    /// The block's size.
    pub size: Xy,
    /// The block's own pin, `None` for its middle.
    pub loc: Option<Xy>,
    pub angle: F,
    pub margin_pt: f64,
    /// The words the drop shows: ours, and empty for none.
    pub words: &'static str,
}

/// What a master looks like besides its paths.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub weight_pt: f64,
    /// The pattern of `FillPattern`: 1 solid, 0 none.
    pub fill_pattern: u8,
    /// `FillForegnd`: `None` leaves the style's.
    pub fill: Option<Rgb>,
    /// `LineColor`: `None` leaves the style's.
    pub ink: Option<Rgb>,
    pub begin: u8,
    pub end: u8,
}

/// Everything a master is besides its identity.
#[derive(Clone, Copy)]
pub(crate) struct Plan {
    pub(super) frame: Frame,
    /// The end's place from the begin on drop, in millimetres: `(0, 0)` for a two-dimensional master.
    pub(super) vector: (f64, f64),
    pub(super) paths: &'static [Path],
    pub(super) handles: &'static [Handle],
    pub(super) user: &'static [(&'static str, &'static str)],
    pub(super) settings: &'static [(&'static str, Setting)],
    pub(crate) items: &'static [Item],
    pub(super) points: &'static [Xy],
    pub(super) locks: &'static [&'static str],
    pub(super) block: Block,
    pub(super) look: Look,
    /// `GlueType`, 0 for none written.
    pub(super) glue: u8,
    /// A data callout: it ties to a shape as the gallery's callouts do, holds the end of its leader in `Scratch` row 0 (the `Tie` handle's place until it is tied) and
    /// shows the rows `callout.fields` picks.
    pub(super) tie: bool,
    /// The text is the measured length, the shape's width, written in the drawing's units.
    pub(super) measure: bool,
    /// A one-dimensional master whose figure has a closed body the reference fills: it drops with its `look`'s fill, where every other link drops with No Fill.
    pub(super) filled_body: bool,
}

/// A formula as text, with `{n}` for a fixed length of `n` millimetres.
pub(super) type F = &'static str;

/// A pair of formulas: a point.
pub(super) type Xy = (F, F);

impl Path {
    /// The path hidden while `when` is true.
    pub(super) const fn hidden_while(mut self, when: F) -> Path {
        self.hide = Some(when);
        self
    }
}

/// A path that only draws its line.
pub(super) const fn line(segs: &'static [Seg]) -> Path {
    Path { fill: false, line: true, hide: None, segs }
}

/// A path that is filled and outlined.
pub(super) const fn solid(segs: &'static [Seg]) -> Path {
    Path { fill: true, line: true, hide: None, segs }
}

/// A path that is filled and draws no outline.
pub(super) const fn area(segs: &'static [Seg]) -> Path {
    Path { fill: true, line: false, hide: None, segs }
}

/// A handle that does not glue.
pub(super) const fn handle(row: F, x: F, y: F, con: (u8, u8), tip: F) -> Handle {
    Handle { row, x, y, con, glue: false, tip }
}

/// A shown item with an effect.
pub(super) const fn item(row: &'static str, menu: &'static str, effect: Effect) -> Item {
    Item { row, menu, effect: Some(effect), checked: false, hidden: false }
}

/// A line between items.
pub(super) const fn separator(row: &'static str) -> Item {
    Item { row, menu: "-", effect: None, checked: false, hidden: false }
}

/// A row the spec counts and shows nothing for.
pub(super) const fn hidden_row(row: &'static str) -> Item {
    Item { row, menu: "", effect: None, checked: false, hidden: true }
}

/// The block of a connector's label (S-R4 (T)): 8 pt, 0.5556 by 0.2444 inches, centred on `pin`.
pub(super) const fn label(pin: Xy) -> Block {
    Block { pin, size: ("{14.11}", "{6.21}"), ..WHOLE }
}

/// `text` with every `{n}` made `n mm*<factor>`.
pub(super) fn expand(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let (head, tail) = rest.split_at(open);
        out.push_str(head);
        let Some(close) = tail.find('}') else {
            out.push_str(tail);
            return out;
        };
        let inner = tail.get(1..close).unwrap_or("");
        out.push('(');
        out.push_str(inner);
        out.push_str(" mm*");
        out.push_str(FACTOR);
        out.push(')');
        rest = tail.get(close + 1..).unwrap_or("");
    }
    out.push_str(rest);
    out
}

/// A cell holding a formula the build settles.
fn formula(text: &str) -> Cell {
    Cell::with_formula(&expand(text), None)
}

/// A length formula the build settles.
fn length_cell(text: &str) -> Cell {
    formula(text).with_unit("IN")
}

fn number(n: f64) -> Cell {
    plain(n)
}

/// A row of a named section.
fn named(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    for (cell, value) in cells {
        row.cells.insert(CellName::new(cell), value);
    }
    Arc::new(row)
}

fn string_cell(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// The cells of the frame, its ends `vector` apart, in inches.
fn frame_cells(frame: Frame, vector: (f64, f64)) -> Vec<(&'static str, Cell)> {
    let mid_x = ("PinX", length_cell("(BeginX+EndX)/2"));
    let mid_y = ("PinY", length_cell("(BeginY+EndY)/2"));
    let half = |name: &'static str, of: &str| (name, length_cell(of));
    // A link's ends keep every digit of its vector, which a drop reads from these cells.
    let ends = [("BeginX", length(0.0)), ("BeginY", length(0.0)), ("EndX", exact_length(vector.0)), ("EndY", exact_length(vector.1))];
    let level = |width: &'static str, height: Cell| {
        vec![
            mid_x.clone(),
            mid_y.clone(),
            ("Width", length_cell(width)),
            ("Height", height),
            half("LocPinX", "Width*0.5"),
            half("LocPinY", "Height*0.5"),
            ("Angle", number(0.0)),
        ]
    };
    let mut cells = match frame {
        Frame::Routed | Frame::Box { .. } => Vec::new(),
        Frame::Level => level("GUARD(EndX-BeginX)", length_cell("GUARD(EndY-BeginY)")),
        Frame::Flipped => {
            let mut cells = level("GUARD(ABS(EndX-BeginX))", length_cell("GUARD(ABS(EndY-BeginY))"));
            cells.push(("FlipX", formula("GUARD(EndX<BeginX)")));
            cells.push(("FlipY", formula("GUARD(EndY<BeginY)")));
            cells
        }
        Frame::FlippedX => {
            let mut cells = level("GUARD(ABS(EndX-BeginX))", length_cell("GUARD(EndY-BeginY)"));
            cells.push(("FlipX", formula("GUARD(EndX<BeginX)")));
            cells
        }
        Frame::LevelHeight(height) => {
            let mut cells = level("GUARD(EndX-BeginX)", length_cell(height));
            if let Some(slot) = cells.iter_mut().find(|(n, _)| *n == "LocPinY") {
                *slot = half("LocPinY", "(EndY-BeginY)*0.5");
            }
            cells
        }
        Frame::Rotating { height, base } => vec![
            mid_x,
            mid_y,
            ("Width", length_cell("GUARD(SQRT((EndX-BeginX)^2+(EndY-BeginY)^2))")),
            ("Height", length_cell(height)),
            half("LocPinX", "Width*0.5"),
            ("LocPinY", length_cell(base)),
            ("Angle", formula("GUARD(ATAN2(EndY-BeginY,EndX-BeginX))")),
        ],
        Frame::Upright { width, height, x, y } => vec![
            ("PinX", length_cell("EndX")),
            ("PinY", length_cell("EndY")),
            ("Width", length_cell(width)),
            ("Height", length_cell(height)),
            ("LocPinX", length_cell(x)),
            ("LocPinY", length_cell(y)),
            ("Angle", formula("GUARD(90 deg)")),
        ],
        Frame::Point => vec![
            ("PinX", length_cell("BeginX")),
            ("PinY", length_cell("BeginY")),
            ("Width", length(0.0)),
            ("Height", length(0.0)),
            ("LocPinX", length(0.0)),
            ("LocPinY", length(0.0)),
            ("Angle", number(0.0)),
        ],
    };
    match frame {
        Frame::Routed => {}
        Frame::Box { width, height, angle } => {
            cells.extend([
                ("Width", length_cell(width)),
                ("Height", length_cell(height)),
                ("LocPinX", length_cell("Width*0.5")),
                ("LocPinY", length_cell("Height*0.5")),
                ("Angle", formula(angle)),
            ]);
        }
        _ => cells.extend(ends),
    }
    cells
}

fn block_cells(block: &Block) -> Vec<(&'static str, Cell)> {
    let (loc_x, loc_y) = block.loc.unwrap_or(("TxtWidth*0.5", "TxtHeight*0.5"));
    let mut cells = vec![
        ("TxtPinX", length_cell(block.pin.0)),
        ("TxtPinY", length_cell(block.pin.1)),
        ("TxtWidth", length_cell(block.size.0)),
        ("TxtHeight", length_cell(block.size.1)),
        ("TxtLocPinX", length_cell(loc_x)),
        ("TxtLocPinY", length_cell(loc_y)),
        ("TxtAngle", formula(block.angle)),
    ];
    for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        cells.push((name, Cell::constant(Value::from_text(&crate::stencil::number_text(block.margin_pt / 72.0))).with_unit("PT")));
    }
    cells
}

fn geometry_row(ix: u32, seg: &Seg) -> Arc<Row> {
    match seg {
        Seg::M(x, y) => row(ix, Some("MoveTo"), vec![("X", length_cell(x)), ("Y", length_cell(y))]),
        Seg::L(x, y) => row(ix, Some("LineTo"), vec![("X", length_cell(x)), ("Y", length_cell(y))]),
        Seg::A { to, via } => row(
            ix,
            Some("EllipticalArcTo"),
            vec![
                ("X", length_cell(to.0)),
                ("Y", length_cell(to.1)),
                ("A", length_cell(via.0)),
                ("B", length_cell(via.1)),
                ("C", number(0.0)),
                ("D", number(1.0)),
            ],
        ),
        Seg::Oval { centre, right, top } => row(
            ix,
            Some("Ellipse"),
            vec![
                ("X", length_cell(centre.0)),
                ("Y", length_cell(centre.1)),
                ("A", length_cell(right.0)),
                ("B", length_cell(right.1)),
                ("C", length_cell(top.0)),
                ("D", length_cell(top.1)),
            ],
        ),
    }
}

fn geometry_sections(paths: &[Path]) -> Vec<Section> {
    paths
        .iter()
        .enumerate()
        .map(|(n, path)| {
            let mut section = flagged_section(u32::try_from(n).unwrap_or(u32::MAX), path.fill);
            if !path.line {
                put(&mut section.cells, "NoLine", number(1.0));
            }
            if let Some(hide) = path.hide {
                put(&mut section.cells, "NoShow", formula(hide));
            }
            for (i, seg) in path.segs.iter().enumerate() {
                section.rows.push(geometry_row(u32::try_from(i + 1).unwrap_or(u32::MAX), seg));
            }
            section
        })
        .collect()
}

fn control_section(handles: &[Handle]) -> Section {
    let mut section = Section::new("Control", None);
    for h in handles {
        let anchor = format!("Controls.{}", h.row);
        section.rows.push(named(
            h.row,
            vec![
                ("X", length_cell(h.x)),
                ("Y", length_cell(h.y)),
                ("XDyn", length_cell(&anchor)),
                ("YDyn", length_cell(&format!("{anchor}.Y"))),
                ("XCon", number(f64::from(h.con.0))),
                ("YCon", number(f64::from(h.con.1))),
                ("CanGlue", number(f64::from(u8::from(h.glue)))),
                ("Prompt", string_cell(h.tip)),
            ],
        ));
    }
    section
}

fn connection_section(points: &[Xy]) -> Section {
    let mut section = Section::new("Connection", None);
    for (i, (x, y)) in points.iter().enumerate() {
        section.rows.push(row(
            u32::try_from(i).unwrap_or(u32::MAX),
            None,
            vec![("X", length_cell(x)), ("Y", length_cell(y)), ("DirX", number(0.0)), ("DirY", number(0.0)), ("Type", number(0.0))],
        ));
    }
    section
}

/// Takes the sections `names` out of the sheet.
fn drop_sections(shape: &mut Shape, names: &[&str]) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.retain(|s| !names.contains(&s.name.as_str()));
}

/// The working of a data callout's leader before it is tied to anything: no share of a way inside a target, and the end where its handle is (the cells `callouts.rs` ties write over).
fn tie_section() -> Section {
    let mut section = Section::new("Scratch", None);
    section.rows.push(row(
        0,
        None,
        vec![("A", length(0.0)), ("B", length(0.0)), ("C", number(0.0)), ("X", length_cell("Controls.Tie")), ("Y", length_cell("Controls.Tie.Y"))],
    ));
    section
}

/// The text of a master that shows the shape's width: one field of the format `0.## u`, whose shown form at the master's own width is `shown`.
fn measure(units: Units, width: f64, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    // A metric drawing measures in millimetres: the cells the field reads say so.
    // The observed text block is that of the metric label; a US label (`0.79 in.`) is longer and would wrap in it.
    if units == Units::Us {
        put(&mut sheet.cells, "TxtWidth", length_cell("{12.5}"));
    }
    let shown = if units == Units::Metric {
        for name in ["Width", "EndX"] {
            if let Some(cell) = sheet.cells.get(name).cloned() {
                put(&mut sheet.cells, name, cell.with_unit("MM"));
            }
        }
        format!("{} mm", crate::stencil::number_text((width * 25.4 * 100.0).round() / 100.0))
    } else {
        format!("{} in.", crate::stencil::number_text((width * 100.0).round() / 100.0))
    };
    let mut field = Section::new("Field", None);
    field.rows.push(row(
        0,
        None,
        vec![
            ("Value", Cell::with_formula("FORMAT(Width,\"0.## u\")", Some(Value::from_text(&shown))).with_unit("STR")),
            ("Format", string_cell("@")),
            ("Type", number(0.0)),
        ],
    ));
    sheet.sections.push(Arc::new(field));
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from(shown.as_str()) }], ..Default::default() }));
}

/// Puts what `plan` says on the shape of a master built for it, for a drawing of `units`. `vector` is a link's end from its begin on those units, in inches.
pub(super) fn dress(plan: &Plan, units: Units, vector: Option<(f64, f64)>, shape: &mut Shape) {
    if plan.frame != Frame::Routed {
        drop_sections(shape, &["Geometry", "Connection"]);
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    let cells = &mut sheet.cells;
    let ends = vector.unwrap_or((plan.vector.0 / 25.4, plan.vector.1 / 25.4));
    for (name, cell) in frame_cells(plan.frame, ends) {
        put(cells, name, cell);
    }
    phases::routed_ends(plan, vector, sheet);
    for (name, cell) in block_cells(&plan.block) {
        put(&mut sheet.cells, name, cell);
    }
    let look = plan.look;
    put(&mut sheet.cells, "LineWeight", Cell::constant(Value::from_text(&crate::stencil::number_text(look.weight_pt / 72.0))).with_unit("PT"));
    phases::finish_dress(plan, units, vector, shape);
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/extras/plan/tests.rs"]
mod tests;
