//! How a part of a data graphic becomes a shape, and how the shapes are made one graphic (`docs/commands/data.md`, "Data graphic designs").
//!
//! A graphic is a group of ordinary shapes. Each member's pin and size are shares of the group's `Width` and `Height`, and each corner of its geometry a share of its own, so a person can
//! resize, restyle or reshape any of them. The strokes are paper lengths. The parts that show a value read the group's `User.DataFraction`.

mod letters;
mod part;

pub(super) use letters::Letters;
pub(super) use part::{Part, Share, frame, share_ref, slot};

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value};

use crate::draw::decor::Ink;
use crate::stencil::number_text;

/// The units of a design's field to an inch of paper.
pub const UNITS_PER_INCH: f64 = 96.0;
/// The room between a shape and the graphic below it, in units.
pub(super) const GAP: f64 = 4.0;

/// A rectangle of a part, as shares of it from its left and foot, where the part's words stand: formulas, so that they follow a value. The words are at least `least` units of the field wide.
#[derive(Clone, Debug)]
pub(super) struct Span {
    pub left: Mark,
    pub right: Mark,
    pub foot: Mark,
    pub top: Mark,
    pub least: f64,
}

/// A coordinate as a share of a part's width or height: the formula of the share and what it is now.
#[derive(Clone, Debug)]
struct Co {
    share: String,
    value: f64,
}

/// A point of a part: `x` from its left and `y` from its foot.
#[derive(Clone, Debug)]
struct At {
    x: Co,
    y: Co,
}

#[derive(Clone, Debug)]
enum Seg {
    Move(At),
    Line(At),
    /// A circular arc through `via` to `to`.
    Arc {
        to: At,
        via: At,
    },
    /// An ellipse that fills the part.
    Ellipse,
}

/// The graphic a member is part of: its `ID`, the field it is drawn in and its size in the page's drawing units.
#[derive(Clone, Copy, Debug)]
pub(super) struct Graphic {
    pub id: u32,
    pub field: (f64, f64),
    pub size: (f64, f64),
}

/// Where a graphic stands: below the shape it shows, by formula, or at a place of its own.
pub(super) enum Stand {
    /// Below the middle of the foot of shape `host`, `gap` drawing units lower, now at `now`.
    Below {
        host: u32,
        gap: f64,
        now: (f64, f64),
    },
    At(f64, f64),
}

/// A coordinate: the formula of a share of a part's width or height, and what it is now. A `y` is a share from the part's foot.
pub(super) type Mark = (String, f64);

impl Co {
    fn fixed(value: f64) -> Co {
        Co { share: number_text(value), value }
    }
}

/// A coordinate that stays where it is.
pub(super) fn mark(value: f64) -> Mark {
    (number_text(value), value)
}

fn constant(value: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(value)))
}

/// A formula and the number it gives now, in the unit `unit`.
fn formula(formula: String, value: f64, unit: &str) -> Cell {
    Cell::with_formula(&formula, Some(Value::from_text(&number_text(value)))).with_unit(unit)
}

fn text_cell(text: &str) -> Cell {
    Cell::with_formula(&format!("\"{text}\""), Some(Value::from_text(text))).with_unit("STR")
}

/// The cell that holds an ink: the call and its value, as the formatting commands write a colour.
pub(in crate::draw) fn ink_cell(ink: Ink) -> Cell {
    let (r, g, b) = ink.rgb();
    Cell::with_formula(&format!("RGB({r},{g},{b})"), Some(Value::from_text(&format!("#{r:02x}{g:02x}{b:02x}"))))
}

pub(super) fn put(sheet: &mut Sheet, name: &str, cell: Cell) {
    sheet.cells.insert(CellName::new(name), cell);
}

/// Adds a section after those the sheet has.
fn add_section(sheet: &mut Sheet, section: Section) {
    sheet.insert_section(sheet.sections.len(), Arc::new(section));
}

fn ix_row(ix: u32, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: row_type.map(Arc::from), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell);
    }
    Arc::new(row)
}

/// A `User` row of a graphic or a member: a name and its value cell.
pub(super) fn user_row(name: &str, cell: Cell) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.insert(CellName::new("Value"), cell);
    Arc::new(row)
}

/// The `User.<name>` row of a text.
pub(super) fn user_text(name: &str, text: &str) -> Arc<Row> {
    user_row(name, text_cell(text))
}

/// The `User.<name>` row of a number, a constant.
pub(super) fn user_number(name: &str, value: f64) -> Arc<Row> {
    user_row(name, constant(value))
}

/// The `User.<name>` row of a formula and the number it gives now.
pub(super) fn user_formula(name: &str, text: String, value: f64) -> Arc<Row> {
    user_row(name, Cell::with_formula(&text, Some(Value::from_text(&number_text(value)))))
}

fn user_section(rows: Vec<Arc<Row>>) -> Section {
    let mut section = Section::new("User", None);
    for row in rows {
        section.append_row(row);
    }
    section
}

/// A shape linked to the root style, flat, with no fill, line or shadow of its own yet.
fn plain(id: u32, kind: ShapeType) -> Shape {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode", "ShdwPattern", "FillPattern", "LinePattern"] {
        put(&mut sheet, flat, constant(0.0));
    }
    Shape { kind, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// The shape a part becomes, with `ID` `id`.
pub(super) fn member(id: u32, part: &Part, graphic: Graphic) -> Shape {
    let mut shape = plain(id, ShapeType::Shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let (left, top, width, height) = part.frame;
    let (fw, fh) = graphic.field;
    let (gw, gh) = graphic.size;
    let g = graphic.id;
    let (across, up) = ((left + width * 0.5) / fw, 1.0 - (top + height * 0.5) / fh);
    let (wide, high) = (width / fw, height / fh);
    put(sheet, "PinX", formula(format!("Sheet.{g}!Width*{}", number_text(across)), gw * across, "IN"));
    put(sheet, "PinY", formula(format!("Sheet.{g}!Height*{}", number_text(up)), gh * up, "IN"));
    put(sheet, "Width", formula(format!("Sheet.{g}!Width*{}", number_text(wide)), gw * wide, "IN"));
    put(sheet, "Height", formula(format!("Sheet.{g}!Height*{}", number_text(high)), gh * high, "IN"));
    let (w, h) = (gw * wide, gh * high);
    put(sheet, "LocPinX", formula("Width*0.5".to_owned(), w * 0.5, "IN"));
    put(sheet, "LocPinY", formula("Height*0.5".to_owned(), h * 0.5, "IN"));
    if let Some(ink) = part.fill {
        put(sheet, "FillPattern", constant(1.0));
        put(sheet, "FillForegnd", ink_cell(ink));
        put(sheet, "FillGradientEnabled", constant(0.0));
    }
    if let Some((ink, units)) = part.stroke {
        put(sheet, "LinePattern", constant(1.0));
        put(sheet, "LineColor", ink_cell(ink));
        put(sheet, "LineWeight", Cell::constant(Value::from_text(&number_text(units / UNITS_PER_INCH))).with_unit("PT"));
        put(sheet, "LineCap", constant(if part.flat { 1.0 } else { 0.0 }));
        put(sheet, "LineColorTrans", constant(0.0));
    }
    add_section(sheet, geometry(part, (w, h)));
    if let Some(share) = part.words {
        match &part.span {
            Some(span) => span_block(sheet, span, part.letters, (w, h), gw / fw),
            None => text_block(sheet, share, part.letters, (w, h)),
        }
    }
    add_section(sheet, user_section(vec![user_text(super::PART_ROW, &part.name)]));
    shape
}

/// The height of a part's box in its design, for each unit of its width.
fn shape_of_design(part: &Part) -> f64 {
    let (_, _, width, height) = part.frame;
    height / width
}

/// The `Geometry` section of a part whose box is `(width, height)` drawing units.
fn geometry(part: &Part, (w, h): (f64, f64)) -> Section {
    let mut section = Section::new("Geometry", Some(0));
    let flag = |section: &mut Section, name: &str, set: bool| {
        section.cells.insert(CellName::new(name), constant(f64::from(u8::from(set))));
    };
    flag(&mut section, "NoFill", part.fill.is_none());
    flag(&mut section, "NoLine", part.stroke.is_none());
    flag(&mut section, "NoSnap", false);
    flag(&mut section, "NoQuickDrag", false);
    match &part.hidden {
        Some((text, now)) => {
            section.cells.insert(CellName::new("NoShow"), formula(text.clone(), f64::from(u8::from(*now)), "BOOL"));
        }
        None => flag(&mut section, "NoShow", false),
    }
    let x = |c: &Co| formula(format!("Width*({})", c.share), w * c.value, "IN");
    let y = |c: &Co| formula(format!("Height*({})", c.share), h * c.value, "IN");
    for (n, seg) in part.path.iter().enumerate() {
        let ix = u32::try_from(n + 1).unwrap_or(u32::MAX);
        let row = match seg {
            Seg::Move(at) => ix_row(ix, Some("MoveTo"), vec![("X", x(&at.x)), ("Y", y(&at.y))]),
            Seg::Line(at) => ix_row(ix, Some("LineTo"), vec![("X", x(&at.x)), ("Y", y(&at.y))]),
            Seg::Arc { to, via } => ix_row(
                ix,
                Some("EllipticalArcTo"),
                vec![
                    ("X", x(&to.x)),
                    ("Y", y(&to.y)),
                    ("A", x(&via.x)),
                    ("B", y(&via.y)),
                    ("C", constant(0.0)),
                    // The ratio of the axes is 1 while the part keeps the shape of the design (a circle), and follows the box when it is stretched (an ellipse).
                    ("D", formula(format!("Width/Height*{}", number_text(shape_of_design(part))), 1.0, "")),
                ],
            ),
            Seg::Ellipse => ix_row(
                ix,
                Some("Ellipse"),
                vec![
                    ("X", x(&Co::fixed(0.5))),
                    ("Y", y(&Co::fixed(0.5))),
                    ("A", x(&Co::fixed(1.0))),
                    ("B", y(&Co::fixed(0.5))),
                    ("C", x(&Co::fixed(0.5))),
                    ("D", y(&Co::fixed(1.0))),
                ],
            ),
        };
        section.append_row(row);
    }
    section
}

/// The text of a part, over the `share` of its width from the left: for a tag, paper letters in the middle of the body, left of the tip.
fn text_block(sheet: &mut Sheet, share: f64, letters: Letters, (w, h): (f64, f64)) {
    put(sheet, "TxtWidth", formula(format!("Width*{}", number_text(share)), w * share, "IN"));
    put(sheet, "TxtHeight", formula("Height*1".to_owned(), h, "IN"));
    put(sheet, "TxtPinX", formula(format!("Width*{}", number_text(share * 0.5)), w * share * 0.5, "IN"));
    put(sheet, "TxtPinY", formula("Height*0.5".to_owned(), h * 0.5, "IN"));
    put(sheet, "TxtLocPinX", formula("TxtWidth*0.5".to_owned(), w * share * 0.5, "IN"));
    put(sheet, "TxtLocPinY", formula("TxtHeight*0.5".to_owned(), h * 0.5, "IN"));
    letters_of(sheet, letters);
}

/// The text of a part in the rectangle `span` of it, which follows the values its formulas read; `scale` is the drawing units of a unit of the field.
fn span_block(sheet: &mut Sheet, span: &Span, letters: Letters, (w, h): (f64, f64), scale: f64) {
    let (left, right, foot, top) = (&span.left, &span.right, &span.foot, &span.top);
    let least = span.least * scale;
    let width = (w * (right.1 - left.1)).max(least);
    let height = h * (top.1 - foot.1);
    put(sheet, "TxtWidth", formula(format!("MAX(Width*(({})-({})),{} in)", right.0, left.0, number_text(least)), width, "IN"));
    put(sheet, "TxtHeight", formula(format!("Height*(({})-({}))", top.0, foot.0), height, "IN"));
    put(sheet, "TxtPinX", formula(format!("Width*(({})+({}))*0.5", left.0, right.0), w * (left.1 + right.1) * 0.5, "IN"));
    put(sheet, "TxtPinY", formula(format!("Height*(({})+({}))*0.5", foot.0, top.0), h * (foot.1 + top.1) * 0.5, "IN"));
    put(sheet, "TxtLocPinX", formula("TxtWidth*0.5".to_owned(), width * 0.5, "IN"));
    put(sheet, "TxtLocPinY", formula("TxtHeight*0.5".to_owned(), height * 0.5, "IN"));
    letters_of(sheet, letters);
}

/// How the words of a text block are written: in the middle of its height, with no margins, in the size and ink of `letters`.
fn letters_of(sheet: &mut Sheet, letters: Letters) {
    put(sheet, "VerticalAlign", constant(1.0));
    for side in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(sheet, side, constant(0.0));
    }
    let size = Cell::constant(Value::from_text(&number_text(letters.size / UNITS_PER_INCH))).with_unit("PT");
    let mut characters = Section::new("Character", None);
    characters.append_row(ix_row(0, None, vec![("Color", ink_cell(letters.ink)), ("Size", size)]));
    add_section(sheet, characters);
    let mut paragraphs = Section::new("Paragraph", None);
    paragraphs.append_row(ix_row(0, None, vec![("HorzAlign", constant(f64::from(letters.align)))]));
    add_section(sheet, paragraphs);
}

/// The formulas that stand a graphic below shape `host`: the middle of the foot of the host's box carried into the frame of the graphic's parent, so that a host that
/// moves, grows, turns or lies in a group takes the graphic with it.
pub(super) fn stand_formulas(host: u32, gap: f64) -> (String, String) {
    let foot = format!("LOCTOPAR(PNT(Sheet.{host}!Width*0.5,Sheet.{host}!Height*0),Sheet.{host}!Width,Width)");
    (format!("PNTX({foot})"), format!("PNTY({foot})-Height*0.5-{} in", number_text(gap)))
}

/// The group of a graphic: `members` in a box of `size` drawing units, standing as `stand` says, with the rows `user` in its `User` section.
pub(super) fn group(id: u32, members: Vec<Shape>, size: (f64, f64), stand: &Stand, user: Vec<Arc<Row>>) -> Shape {
    let mut shape = plain(id, ShapeType::Group);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let (w, h) = size;
    match stand {
        Stand::Below { host, gap, now } => {
            let (x, y) = stand_formulas(*host, *gap);
            put(sheet, "PinX", formula(x, now.0, "IN"));
            put(sheet, "PinY", formula(y, now.1, "IN"));
        }
        Stand::At(x, y) => {
            put(sheet, "PinX", constant(*x).with_unit("IN"));
            put(sheet, "PinY", constant(*y).with_unit("IN"));
        }
    }
    put(sheet, "Width", constant(w).with_unit("IN"));
    put(sheet, "Height", constant(h).with_unit("IN"));
    put(sheet, "LocPinX", formula("Width*0.5".to_owned(), w * 0.5, "IN"));
    put(sheet, "LocPinY", formula("Height*0.5".to_owned(), h * 0.5, "IN"));
    put(sheet, "LockAspect", constant(1.0));
    add_section(sheet, user_section(user));
    shape.children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    shape
}
