//! The shape the container gallery makes: a framed box with a heading and no master (in
//! `docs/commands/containers.md`). It holds its own cells, so a drawing needs no stencil to have one and a reader that does not know the shape draws
//! it from its rows.
//!
//! The frame is `Geometry` rows that follow `Width` and `Height`, in the 14 looks of [`STYLES`], drawn in code. The heading is the shape's text, in a
//! strip along one side (`Txt*` formulas of the box), turned a quarter on the left and the right. `User.msvStructureType` `Container` and a
//! `Relationships` cell of ties (`draw/container`) make it a container, and `reference.rs` holds the reference gallery's values. Every length is in
//! the page's drawing units; the caller gives the strip's thickness (`band`), which is fixed, so a taller box has a taller body and the same heading.

pub(crate) mod designs;
mod phases;
pub(crate) mod reference;

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Section, Shape, ShapeType, Sheet, Text, TextPart, Value};

use crate::formatting::Rgb;
use crate::stencil::{MasterSpec, More, Outline, SIDES, flagged_section, length, length_formula, number_text, plain, put, row};

/// The gallery, in the order it shows (the specification's gallery has 14 tiles; the look of each is ours).
pub const STYLES: [StyleSpec; 14] = [
    style("frame", "Frame", Frame::Plain, false, false, false),
    style("frame-centre", "Frame, centred heading", Frame::Plain, false, false, true),
    style("strip", "Strip", Frame::Plain, false, true, false),
    style("strip-centre", "Strip, centred heading", Frame::Plain, false, true, true),
    style("tint", "Tint", Frame::Plain, true, false, false),
    style("tint-strip", "Tint and strip", Frame::Plain, true, true, false),
    style("tint-strip-centre", "Tint and strip, centred heading", Frame::Plain, true, true, true),
    style("dashed", "Dashed", Frame::Dashed, false, false, false),
    style("dashed-strip", "Dashed and strip", Frame::Dashed, false, true, false),
    style("brackets", "Corner brackets", Frame::Brackets, false, false, false),
    style("brackets-centre", "Corner brackets, centred heading", Frame::Brackets, false, false, true),
    style("heavy", "Heavy", Frame::Heavy, false, true, false),
    style("heavy-tint", "Heavy and tint", Frame::Heavy, true, true, true),
    style("underline", "Underline", Frame::Open, false, true, false),
];

/// The style a new container has when none is named.
pub(crate) const DEFAULT_STYLE: &str = "strip";

/// The styles that are not in the gallery: the look of a phase of a cross-functional flowchart, a dashed separator and a divider under its label. A container that has
/// one reads as one made from the gallery, so that its outline is made again for its size.
pub(crate) const PHASE_STYLE: StyleSpec = style("phase", "Phase", Frame::Edge, false, true, true);

/// The looks of the parts of a cross-functional flowchart that has a style, which are not in the gallery either: the frame with its title bar, the frame with its
/// title bar and its edge band, and a lane whose label strip is filled.
/// The frame's title keeps the alignment of the frame it was (`frame`, at the start), and a lane's label stays centred (`strip-centre`): a style changes no paragraph of a text.
pub(crate) const FRAME_BAR_STYLE: StyleSpec = barred("cff-frame", "Flowchart frame", false, false, Bars::Strip);
pub(crate) const FRAME_BAR_EDGE_STYLE: StyleSpec = barred("cff-frame-edge", "Flowchart frame with an edge band", false, false, Bars::StripAndEdge);
pub(crate) const LANE_BAR_STYLE: StyleSpec = barred("cff-lane", "Flowchart lane", true, true, Bars::Strip);

/// The ink of the frame and the heading's divider, and the tint of a tinted box.
const INK: Rgb = Rgb(89, 89, 89);
const TINT: Rgb = Rgb(232, 238, 247);
/// The ink of the bars of a cross-functional flowchart's style and of its lanes' labels, #115472, and the words written on them.
pub const BAR_INK: Rgb = Rgb(0x11, 0x54, 0x72);
pub(crate) const BAR_TEXT: Rgb = Rgb(255, 255, 255);
/// The edge band's thickness, a share of the heading strip's (ours).
pub(crate) const EDGE_SHARE: f64 = 1.0 / 3.0;

/// A line weight in inches on paper: 1 point is 1/72 inch.
const THIN: f64 = 1.0 / 72.0;
const THICK: f64 = 2.25 / 72.0;

/// The names of the `User` rows of a container's settings.
pub(crate) const STYLE_ROW: &str = "DiaCraftContainerStyle";
pub(crate) const HEADING_ROW: &str = "DiaCraftContainerHeading";
pub(crate) const MARGIN_ROW: &str = "DiaCraftContainerMargin";
pub(crate) const RESIZE_ROW: &str = "DiaCraftContainerResize";
pub(crate) const LOCK_ROW: &str = "DiaCraftContainerLock";
/// The reference's cell of Lock Container, which is read first and written with [`LOCK_ROW`].
pub(crate) const REFERENCE_LOCK_ROW: &str = "msvSDContainerLocked";
/// The heading strip's thickness a shape holds where it is not the strip's usual one (a lane of a cross-functional flowchart).
pub(crate) const BAND_ROW: &str = "DiaCraftContainerBand";

/// The side of the box the heading strip lies along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

/// How the frame is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    /// A thin solid outline.
    Plain,
    /// A heavy solid outline.
    Heavy,
    /// A dashed outline.
    Dashed,
    /// Only the four corners.
    Brackets,
    /// No outline at all: only the heading's divider line, if the style has a strip.
    Open,
    /// A dashed line along one edge only (a phase's separator): the left edge when the heading is at the top or the bottom, and the top edge when it is at a side.
    Edge,
}

/// One style of the gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyleSpec {
    /// A stable lowercase id programs use (`container.add {style}`).
    pub id: &'static str,
    /// The words the gallery shows.
    pub name: &'static str,
    pub frame: Frame,
    /// A light tint fills the box.
    pub tint: bool,
    /// A divider line closes the heading strip.
    pub strip: bool,
    /// The heading is centred along its strip (left otherwise).
    pub centred: bool,
    /// What the style fills in [`BAR_INK`]: nothing (the gallery's styles), or the heading strip and maybe a band beside it, the box itself taking no fill.
    pub bars: Bars,
}

/// What a style of the parts of a cross-functional flowchart fills (ours): a shape has one fill, and the styles want two inks on a part (the dark bars and the
/// inside), so a barred part fills only its bars and leaves its box, whose outline takes no fill (`NoFill` 1), to show what lies behind it: the lists' fill, the structure's inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bars {
    /// The box takes the style's tint, or nothing.
    None,
    /// The heading strip is filled.
    Strip,
    /// The heading strip is filled, and a band a third of its thickness along the side before it (the left of a strip along the top, the top of one down the left): the edge band of R260's "1"
    /// styles (ours: R260 reads a band of the frame's left side, of no thickness it measured).
    StripAndEdge,
}

/// The look of a container: what a style, a side and a size decide, ready to be put on a shape (new or old).
pub(crate) struct Look {
    /// The cells to write, by name.
    pub cells: Vec<(&'static str, Cell)>,
    /// The `Geometry` sections, `IX` 0 up.
    pub geometry: Vec<Section>,
    /// The `Paragraph` and `Character` sections.
    pub text_sections: Vec<Section>,
}

/// What a new container is made with.
pub(crate) struct Made<'a> {
    pub id: u32,
    pub centre: (f64, f64),
    pub size: (f64, f64),
    pub style: &'static StyleSpec,
    pub side: Side,
    /// The strip's thickness and the margin round the members, in drawing units.
    pub band: f64,
    pub margin: f64,
    pub resize: u8,
    pub heading: &'a str,
}

/// A coordinate of a path: the formula (of `Width` and `Height`) and the value it has at the box.
type Co = (String, f64);

impl Side {
    /// The sides in the order Rotate Heading takes them: one step clockwise each time.
    pub const AROUND: [Side; 4] = [Side::Top, Side::Right, Side::Bottom, Side::Left];

    /// The word programs use for the side.
    pub fn word(self) -> &'static str {
        match self {
            Side::Top => "top",
            Side::Right => "right",
            Side::Bottom => "bottom",
            Side::Left => "left",
        }
    }

    /// The side a word names (`top`, `right`, `bottom`, `left`).
    pub fn from_word(word: &str) -> Option<Side> {
        Side::AROUND.into_iter().find(|s| s.word() == word)
    }

    /// The number the container's `User.DiaCraftContainerHeading` holds.
    pub fn number(self) -> u8 {
        match self {
            Side::Top => 0,
            Side::Right => 1,
            Side::Bottom => 2,
            Side::Left => 3,
        }
    }

    /// The side a number names; any other number is the top.
    pub fn from_number(n: f64) -> Side {
        Side::AROUND.into_iter().find(|s| (f64::from(s.number()) - n).abs() < 0.5).unwrap_or(Side::Top)
    }

    /// The side one step on, clockwise.
    pub fn next(self) -> Side {
        match self {
            Side::Top => Side::Right,
            Side::Right => Side::Bottom,
            Side::Bottom => Side::Left,
            Side::Left => Side::Top,
        }
    }

    /// Whether the heading runs down the box (its text is turned).
    pub fn is_vertical(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }
}

const fn style(id: &'static str, name: &'static str, frame: Frame, tint: bool, strip: bool, centred: bool) -> StyleSpec {
    StyleSpec { id, name, frame, tint, strip, centred, bars: Bars::None }
}

const fn barred(id: &'static str, name: &'static str, strip: bool, centred: bool, bars: Bars) -> StyleSpec {
    StyleSpec { id, name, frame: Frame::Plain, tint: false, strip, centred, bars }
}

/// The style with this id: the gallery's, the phase's and the flowchart parts'.
pub(crate) fn find_style(id: &str) -> Option<&'static StyleSpec> {
    static MORE: [StyleSpec; 4] = [PHASE_STYLE, FRAME_BAR_STYLE, FRAME_BAR_EDGE_STYLE, LANE_BAR_STYLE];
    STYLES.iter().chain(MORE.iter()).find(|s| s.id == id)
}

pub(crate) fn colour(rgb: Rgb) -> Cell {
    Cell::with_formula(&rgb.formula(), Some(Value::from_text(&rgb.hex())))
}

fn co(formula: &str, value: f64) -> Co {
    (formula.to_owned(), value)
}

/// A section of one path through `points`, a `MoveTo` to the first and a `LineTo` to each other, back to the first when `closed`. **Filled and stroked, no flag**: `NoFill`,
/// `NoLine` and `NoShow` are all 0 (see [`look`]).
fn section_of(ix: u32, closed: bool, points: &[(Co, Co)]) -> Section {
    section_filled(ix, closed, true, points)
}

/// [`section_of`], with `NoFill` 1 when `fill` is false: the outline of a barred part, which keeps its area for the pointer and paints none.
fn section_filled(ix: u32, closed: bool, fill: bool, points: &[(Co, Co)]) -> Section {
    let mut section = flagged_section(ix, fill);
    let at = |c: &Co| if c.0 == "0" { length(0.0) } else { length_formula(&c.0, c.1) };
    let back = if closed { points.first() } else { None };
    for (i, (x, y)) in points.iter().chain(back).enumerate() {
        let kind = if i == 0 { "MoveTo" } else { "LineTo" };
        section.rows.push(row(u32::try_from(i + 1).unwrap_or(u32::MAX), Some(kind), vec![("X", at(x)), ("Y", at(y))]));
    }
    section
}

/// The look a container of `style` has with its heading on `side`, for a box of `width` by `height` and a strip `band` thick.
///
/// **The outline is shares of the box, and no flag**. The rows are in the forms DiaCraft's basic shapes use (`0`, `Width`, `Width*k` and the same of
/// `Height`), because those are the forms a custom shape of an `.odg` saved in place can hold, and a section with a flag (`NoFill`, `NoLine`, `NoShow`) is one it cannot yet
/// (a later version writes its sets); a container made in a drawing read from an `.odg` has to save. So every path is a **filled, stroked section** whose area is nothing where
/// it is not the ring: the strip's divider is two points, a corner bracket goes out and back along its two arms. The divider's and the brackets' places are shares worked out
/// for this size; a command that changes the size makes the outline again (`regeometry`), and a drag of the box by hand leaves the divider where its share puts it. **A barred look**
/// is the one with flags: its bars first, filled, then its outline and divider with `NoFill` 1, the order an `.odg` writes them in sets, in place too.
pub(crate) fn look(style: &StyleSpec, side: Side, (width, height): (f64, f64), band: f64) -> Look {
    let mut geometry: Vec<Section> = Vec::new();
    phases::bar_sections(style, side, (width, height), band, &mut geometry);
    phases::box_sections(style, (width, height), &mut geometry);
    phases::separator_section(style, side, (width, height), &mut geometry);
    let heading_edge = phases::heading_edge(style, side, &geometry);
    phases::divider_section(style, side, (width, height), band, &mut geometry);
    text_look(style, side, (width, height), band, heading_edge.as_deref(), geometry)
}

/// The cells and the text sections of a look, with the geometry already made. `heading_edge` names the cell of the geometry that holds the heading's inner edge, where it has one.
fn text_look(style: &StyleSpec, side: Side, (width, height): (f64, f64), band: f64, heading_edge: Option<&str>, geometry: Vec<Section>) -> Look {
    let barred = style.bars != Bars::None;
    let mut cells: Vec<(&'static str, Cell)> = vec![
        ("FillPattern", plain(if style.tint || barred { 1.0 } else { 0.0 })),
        ("FillForegnd", colour(if barred { BAR_INK } else { TINT })),
        ("LinePattern", plain(if matches!(style.frame, Frame::Dashed | Frame::Edge) { 2.0 } else { 1.0 })),
        ("LineColor", colour(INK)),
        ("LineWeight", length(if style.frame == Frame::Heavy { THICK } else { THIN })),
        ("VerticalAlign", plain(1.0)),
    ];
    // The heading's text block: a strip along the side. The block's pin is its middle, and a quarter turn takes the block's width along the side.
    let half = band * 0.5;
    let (mut tx, mut ty, tw, angle): (Cell, Cell, Cell, f64) = match side {
        Side::Top => (
            length_formula("Width*0.5", width * 0.5),
            length_formula(&format!("Height-{}", number_text(half)), height - half),
            length_formula("Width*1", width),
            0.0,
        ),
        Side::Bottom => (length_formula("Width*0.5", width * 0.5), length(half), length_formula("Width*1", width), 0.0),
        Side::Left => (length(half), length_formula("Height*0.5", height * 0.5), length_formula("Height*1", height), 90.0),
        Side::Right => (
            length_formula(&format!("Width-{}", number_text(half)), width - half),
            length_formula("Height*0.5", height * 0.5),
            length_formula("Height*1", height),
            -90.0,
        ),
    };
    // The block follows the edge the outline draws, so that a box resized by a way that does not make the outline again keeps its words in the heading: the divider is a share of the
    // box there, and a block of a fixed thickness would leave it.
    let mut thickness = length(band);
    let mut half_thickness = half;
    if let Some(edge) = heading_edge {
        let extent = if side.is_vertical() { width } else { height };
        let depth = band.min(extent).max(0.0);
        half_thickness = depth * 0.5;
        match side {
            Side::Top => {
                ty = length_formula(&format!("(Height+{edge})*0.5"), height - half_thickness);
                thickness = length_formula(&format!("Height-{edge}"), depth);
            }
            Side::Bottom => {
                ty = length_formula(&format!("{edge}*0.5"), half_thickness);
                thickness = length_formula(&format!("{edge}*1"), depth);
            }
            Side::Left => {
                tx = length_formula(&format!("{edge}*0.5"), half_thickness);
                thickness = length_formula(&format!("{edge}*1"), depth);
            }
            Side::Right => {
                tx = length_formula(&format!("(Width+{edge})*0.5"), width - half_thickness);
                thickness = length_formula(&format!("Width-{edge}"), depth);
            }
        }
    }
    let along = if side.is_vertical() { height } else { width };
    cells.push(("TxtPinX", tx));
    cells.push(("TxtPinY", ty));
    cells.push(("TxtWidth", tw));
    cells.push(("TxtHeight", thickness));
    cells.push(("TxtLocPinX", length_formula("TxtWidth*0.5", along * 0.5)));
    cells.push(("TxtLocPinY", length_formula("TxtHeight*0.5", half_thickness)));
    cells.push(("TxtAngle", plain(f64::to_radians(angle))));
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.rows.push(row(0, None, vec![("HorzAlign", plain(if style.centred { 1.0 } else { 0.0 }))]));
    let mut character = Section::new("Character", None);
    // Bold: bit 1 of `Style`; on a filled bar, in white.
    let mut first = vec![("Style", plain(1.0))];
    if barred {
        first.push(("Color", colour(BAR_TEXT)));
    }
    character.rows.push(row(0, None, first));
    Look { cells, geometry, text_sections: vec![paragraph, character] }
}

/// The side an edge band lies on, beside a heading strip on `side`: the left of a strip along the top or the bottom, the top of one down a side.
pub(crate) fn edge_side(side: Side) -> Side {
    match side {
        Side::Top | Side::Bottom => Side::Left,
        Side::Left | Side::Right => Side::Top,
    }
}

/// The user cells of a container that make it one: the role, and the settings (`User.DiaCraftContainer*`, ours: the specifications name no cell for the margin, the
/// resizing, the lock or the heading). `margin` is in drawing units.
pub(crate) fn user_rows(style: &StyleSpec, side: Side, margin: f64, resize: u8, locked: bool) -> Section {
    user_rows_of(Some(style.id), side, margin, resize, locked)
}

/// [`user_rows`] for the style named `style`, of the gallery or of the designs, or for a container that has none and is drawn by its own cells.
pub(crate) fn user_rows_of(style: Option<&str>, side: Side, margin: f64, resize: u8, locked: bool) -> Section {
    let mut user = Section::new("User", None);
    // A text a cell holds says `STR`.
    let text = |t: &str| Cell::with_formula(&format!("\"{t}\""), Some(Value::from_text(t))).with_unit("STR");
    user.rows.push(user_row("msvStructureType", text("Container")));
    if let Some(style) = style {
        user.rows.push(user_row(STYLE_ROW, text(style)));
    }
    user.rows.push(user_row(HEADING_ROW, plain(f64::from(side.number()))));
    user.rows.push(user_row(MARGIN_ROW, length(margin)));
    user.rows.push(user_row(RESIZE_ROW, plain(f64::from(resize))));
    user.rows.push(user_row(LOCK_ROW, plain(f64::from(u8::from(locked)))));
    user
}

/// Adds rows to the `User` section of a shape (the section a container has), or makes the rows of the same name new (the swimlane roles).
pub(crate) fn put_user_rows(shape: &mut Shape, rows: Vec<(&str, Cell)>) {
    let mut counted = shape.counted_sheet();
    let place = match counted.sheet.sections.iter().position(|s| s.name.as_str() == "User") {
        Some(place) => place,
        None => counted.push_section(Arc::new(Section::new("User", None))),
    };
    let Some(slot) = counted.sheet.sections.get_mut(place) else { return };
    let section = Arc::make_mut(slot);
    for (name, value) in rows {
        section.retain_rows(|r| r.name.as_deref() != Some(name));
        section.append_row(user_row(name, value));
    }
}

/// Takes rows out of the `User` section of a shape.
pub(crate) fn drop_user_rows(shape: &mut Shape, names: &[&str]) {
    let counted = shape.counted_sheet();
    if let Some(slot) = counted.sheet.sections.iter_mut().find(|s| s.name.as_str() == "User") {
        Arc::make_mut(slot).retain_rows(|r| !r.name.as_deref().is_some_and(|n| names.contains(&n)));
    }
}

fn user_row(name: &str, value: Cell) -> Arc<diacraft_doc::Row> {
    let mut row = diacraft_doc::Row { name: Some(Arc::from(name)), ..diacraft_doc::Row::default() };
    row.cells.insert(CellName::new("Value"), value);
    Arc::new(row)
}

/// The four middles of the sides, so that a connector can be glued to a container (a connector dragged to its edge).
fn sides(width: f64, height: f64) -> Section {
    crate::stencil::connections(&MasterSpec {
        identity: (0, 0),
        id: "container",
        name: "Container",
        width,
        height,
        outline: Outline::Polygon(&[]),
        points: &SIDES,
        more: &More::NONE,
    })
}

/// The shape `made` describes: a container with no members (its `Relationships` is added with the first).
pub(crate) fn container_shape(made: &Made<'_>) -> Shape {
    let (width, height) = made.size;
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    put(cells, "PinX", length(made.centre.0));
    put(cells, "PinY", length(made.centre.1));
    put(cells, "Width", length(width));
    put(cells, "Height", length(height));
    put(cells, "LocPinX", length_formula("Width*0.5", width * 0.5));
    put(cells, "LocPinY", length_formula("Height*0.5", height * 0.5));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    let look = look(made.style, made.side, made.size, made.band);
    for (name, cell) in look.cells {
        put(&mut sheet.cells, name, cell);
    }
    sheet.sections.extend(look.geometry.into_iter().map(Arc::new));
    sheet.sections.extend(look.text_sections.into_iter().map(Arc::new));
    sheet.sections.push(Arc::new(user_rows(made.style, made.side, made.margin, made.resize, false)));
    sheet.sections.push(Arc::new(sides(width, height)));
    let text = (!made.heading.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(made.heading))], ..Default::default() }));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), text, ..Shape::new(made.id) }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/container/reference_tests.rs"]
mod reference_tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/container/tests.rs"]
mod tests;
