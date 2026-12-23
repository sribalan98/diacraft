//! The text block of a shape on its own: where it is, and moving, resizing and turning it (`docs/commands/text.md` "Text boxes and the text block";
//! "Text Block tool" and "Rotate text").
//!
//! The block sits in the shape's frame by seven cells (`TxtPinX`, `TxtPinY`, `TxtLocPinX`, `TxtLocPinY`, `TxtWidth`, `TxtHeight`, `TxtAngle`), and
//! these functions write those and nothing of the shape. A point of the block goes to the shape's by [`Pose::up`] with the block's cells and the
//! shape's flips, the groups' flips taken as the renderer takes them, and a cell found nowhere has its default. A
//! move writes the pins as values, a `BOUND` or `SETATREF` formula kept, and records a connector label's place along its
//! route; a resize is made as a shape's, and a turn keeps the angle in the range the files hold.
//! A connector label's gesture recalculates the changed cells and what reads them (`settle_kept`).

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, CellEdit, Document, Owner, Resolver, ShapeRef, SheetRef, Value};

use crate::draw::arrange::{MAX_TURN, SAME_PLACE, Turn, same_angle, tidy_angle, write_angle_cell};
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::settle::settle_kept;
use crate::draw::shapes::evaluate_number;
use crate::draw::worked::Worked;
use crate::draw::{Problem, checked, require_shape, write_cells, write_length};
use crate::stencil::text_transform_cells;

/// The seven cells of the text block.
const BLOCK_CELLS: [&str; 7] = ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtWidth", "TxtHeight", "TxtAngle"];

/// Where a shape's text block is, on the page, in the page's drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockPlace {
    /// The four corners of the block on the page, in the order of its own frame: the corner at (0, 0), then (`width`, 0), (`width`, `height`) and
    /// (0, `height`). `text_block_resize` takes the first.
    pub corners: [P; 4],
    /// The block's pin on the page: the point it turns about.
    pub pin: P,
    /// The block's size along its own axes (`TxtWidth`, `TxtHeight`).
    pub width: f64,
    pub height: f64,
    /// `TxtAngle`, in radians, as the cell holds it.
    pub angle: f64,
    /// The way the block's x axis points on the page, in radians: the direction the text runs (the net angle).
    pub direction: f64,
}

/// The text block's cells in the shape's drawing units, with the values for the cells found nowhere.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Block {
    width: f64,
    height: f64,
    pin: P,
    loc: P,
    angle: f64,
}

/// A text an importer put on a shape at the top of a page: the shape's place among the page's shapes, and the width and the height of the text's lines, with the space to keep round them, in drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextExtent {
    pub(crate) place: usize,
    pub(crate) size: P,
}

impl Block {
    /// The block's frame in the shape's, with the flips of the shape whose pose is `shape` and those of the groups it is in. The
    /// groups' flips are the renderer's too (no flip above a shape mirrors its text, so the block takes them as it takes the shape's,
    /// about its local pin, and the block is drawn where this says), and with them the frame is right-handed on the page.
    fn pose(&self, shape: &Pose, groups: (bool, bool)) -> Pose {
        Pose { pin: self.pin, loc: self.loc, angle: self.angle, flip_x: shape.flip_x != groups.0, flip_y: shape.flip_y != groups.1 }
    }
}

/// What a text-block cell is: the number it holds on the shape, its master or a style (a cell that holds a formula and no saved value is what the formula works out to),
/// else the printed formula (a cell and a factor, `Width*0.5`, which names another such cell, three deep at most), as the renderer reads it; 0 when there is none.
fn number_of(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, name: &str, depth: u8) -> f64 {
    let addr = CellAddr::direct(name);
    let Some(found) = res.resolve(sheet, &addr) else { return 0.0 };
    if let Some(n) = worked.number_of(sheet, &addr, &found) {
        return n;
    }
    let Some(formula) = found.default.formula.filter(|_| depth < 4) else { return 0.0 };
    let Some((base, factor)) = formula.split_once('*') else { return 0.0 };
    let Ok(factor) = factor.trim().parse::<f64>() else { return 0.0 };
    let value = number_of(res, worked, sheet, base.trim(), depth + 1) * factor;
    if value.is_finite() { value } else { 0.0 }
}

fn read_block(reader: &Reader<'_>, sheet: &SheetRef) -> Block {
    read_block_with(reader.resolver(), reader.worked(), sheet)
}

fn read_block_with(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef) -> Block {
    let n = |name: &str| number_of(res, worked, sheet, name, 0);
    Block {
        width: n("TxtWidth"),
        height: n("TxtHeight"),
        pin: (n("TxtPinX"), n("TxtPinY")),
        loc: (n("TxtLocPinX"), n("TxtLocPinY")),
        angle: n("TxtAngle"),
    }
}

/// The way the text of the shape `sheet` reads, a direction in the shape's own frame: the block's x axis, turned by `TxtAngle`, with `flips` the flips of the
/// shape and its groups together, as the picture's text takes them. Carried to the page it is the text's heading there.
pub(crate) fn reading_direction(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, flips: (bool, bool)) -> P {
    let angle = number_of(res, worked, sheet, "TxtAngle", 0);
    Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle, flip_x: flips.0, flip_y: flips.1 }.up_vector((1.0, 0.0))
}

/// The four corners of the text block of the shape `sheet` **in the shape's own frame**, in the drawing units of its cells, in the order of the block's own frame: (0, 0), (`width`, 0),
/// (`width`, `height`), (0, `height`). `shape` is the shape's pose and `groups` the flips of the groups it is in (`Reader::group_flips`: the block takes them as the
/// renderer's text does). The window's pointer reads a text block with this, through the resolver and the reader of unsaved formulas it already holds, and [`text_block_place`] carries the
/// same corners to the page: one rule for where a block is.
pub fn text_block_in_frame(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, shape: &Pose, groups: (bool, bool)) -> [P; 4] {
    let block = read_block_with(res, worked, sheet);
    let pose = block.pose(shape, groups);
    [(0.0, 0.0), (block.width, 0.0), (block.width, block.height), (0.0, block.height)].map(|p| pose.up(p))
}

/// The frame of the text block of the shape `sheet` in the shape's own frame: its point (0, 0), and the points one drawing unit along its width and up its height from there. `flips` are the
/// flips of the shape and its groups together, as [`reading_direction`] takes them.
pub(crate) fn text_block_axes(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, flips: (bool, bool)) -> [P; 3] {
    let frame = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: flips.0, flip_y: flips.1 };
    let pose = read_block_with(res, worked, sheet).pose(&frame, (false, false));
    [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)].map(|p| pose.up(p))
}

/// Where the text block of shape `id` on a page is: `None` for a page or shape that is not there.
pub fn text_block_place(doc: &Document, page: u32, id: u32) -> Option<BlockPlace> {
    let reader = Reader::new(doc);
    let at = reader.find(page, id)?;
    Some(text_block_at(&reader, &at))
}

/// Where the text block of the shape at `at` is on its page.
fn text_block_at(reader: &Reader<'_>, at: &ShapeRef) -> BlockPlace {
    let sheet = SheetRef::Shape(at.clone());
    let block = read_block(reader, &sheet);
    let pose = block.pose(&reader.pose(&sheet), reader.group_flips(at));
    let corners =
        text_block_in_frame(reader.resolver(), reader.worked(), &sheet, &reader.pose(&sheet), reader.group_flips(at)).map(|p| reader.to_page(at, p));
    let along = reader.vector_to_page(at, pose.up_vector((1.0, 0.0)));
    BlockPlace {
        corners,
        pin: reader.to_page(at, block.pin),
        width: block.width,
        height: block.height,
        angle: block.angle,
        direction: along.1.atan2(along.0),
    }
}

/// The box on page `page`, in its drawing units, round `texts`, each in the middle of its shape's text block and turned with it. A text may be larger than its block, as the text of a
/// connector is. `None` when there is none.
pub(crate) fn texts_box(doc: &Document, page: u32, texts: &[TextExtent]) -> Option<kurbo::Rect> {
    let reader = Reader::new(doc);
    let boxes = texts.iter().filter_map(|text| {
        let at = ShapeRef { owner: Owner::Page(page), path: vec![u32::try_from(text.place).ok()?] };
        let block = text_block_at(&reader, &at);
        let [low, _, high, _] = block.corners;
        let (sin, cos) = block.direction.sin_cos();
        let (w, h) = text.size;
        let size = ((w * cos).abs() + (h * sin).abs(), (w * sin).abs() + (h * cos).abs());
        let round = kurbo::Rect::from_center_size(((low.0 + high.0) / 2.0, (low.1 + high.1) / 2.0), size);
        round.is_finite().then_some(round)
    });
    boxes.reduce(|all, round| all.union(round))
}

/// Gives a shape that has none of the seven cells all seven. → the addresses written, for the recalculation.
fn ensure_set(doc: &mut Document, sheet: &SheetRef) -> Result<Vec<CellAddr>, Problem> {
    let (has_some, size) = {
        let reader = Reader::new(doc);
        let some = BLOCK_CELLS.iter().any(|name| reader.is_set(sheet, &CellAddr::direct(name)));
        (some, (reader.number(sheet, "Width"), reader.number(sheet, "Height")))
    };
    if has_some {
        return Ok(Vec::new());
    }
    let cells = text_transform_cells(size.0, size.1);
    let addresses = cells.iter().map(|(name, _)| CellAddr::direct(name)).collect();
    write_cells(doc, cells.into_iter().map(|(name, cell)| (sheet.clone(), CellAddr::direct(name), CellEdit::Cell(cell))).collect())?;
    Ok(addresses)
}

/// Works out again what reads the cells written, and nothing else.
fn settle_cells(doc: &mut Document, page: u32, sheet: &SheetRef, addresses: Vec<CellAddr>) -> Result<(), Problem> {
    let changes = Changes { cells: addresses.into_iter().map(|addr| (sheet.clone(), addr)).collect(), ..Changes::default() };
    settle_kept(doc, page, &changes)
}

/// Moves the text block of shape `id` by (`dx`, `dy`), a distance on the page in drawing units. → whether anything changed: a
/// distance of nothing writes nothing.
pub(crate) fn move_text_block(doc: &mut Document, page: u32, id: u32, dx: f64, dy: f64) -> Result<bool, Problem> {
    let (dx, dy) = (checked("dx", dx)?, checked("dy", dy)?);
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    let block = read_block(&reader, &sheet);
    let shift = reader.pose(&sheet).down_vector(reader.vector_from_page(&at, (dx, dy)));
    let planned: Vec<(&'static str, f64)> = [("TxtPinX", block.pin.0, shift.0), ("TxtPinY", block.pin.1, shift.1)]
        .into_iter()
        .filter(|(_, _, by)| by.abs() > SAME_PLACE)
        .map(|(name, was, by)| (name, was + by))
        .collect();
    if planned.is_empty() {
        return Ok(false);
    }
    let dragged = (block.pin.0 + shift.0, block.pin.1 + shift.1);
    let anchor = crate::draw::label::position_after_drag(&reader, &at, &sheet, dragged);
    let imported = crate::draw::label::anchor_after_drag(&reader, &at, &sheet, dragged);
    let mut written = ensure_set(doc, &sheet)?;
    for (name, value) in planned {
        write_length(doc, &sheet, name, checked(name, value)?)?;
        written.push(CellAddr::direct(name));
    }
    if let Some(anchor) = anchor {
        let writes = anchor
            .into_iter()
            .map(|(addr, n)| {
                written.push(addr.clone());
                (sheet.clone(), addr, CellEdit::Value(Value::from_text(&n.to_string())))
            })
            .collect();
        write_cells(doc, writes)?;
    }
    if let Some(imported) = imported {
        let writes = crate::draw::label::anchor_writes(&sheet, &imported)
            .map(|(sheet, write)| {
                written.push(write.addr.clone());
                (sheet, write.addr, write.edit)
            })
            .collect();
        write_cells(doc, writes)?;
    }
    settle_cells(doc, page, &sheet, written)?;
    Ok(true)
}

/// Gives the text block of shape `id` the size `width` by `height` along its own axes, its corner at (0, 0) of its own frame at (`x`, `y`) on the
/// page: all in drawing units. → whether anything changed: a block that has the size and the place already is left alone.
pub(crate) fn resize_text_block(doc: &mut Document, page: u32, id: u32, x: f64, y: f64, width: f64, height: f64) -> Result<bool, Problem> {
    let (x, y, width, height) = (checked("x", x)?, checked("y", y)?, checked("width", width)?, checked("height", height)?);
    if width <= 0.0 || height <= 0.0 {
        return Err(Problem::bad("`width` and `height` must be more than 0"));
    }
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let (block, shape, groups, corner) = {
        let reader = Reader::new(doc);
        let shape = reader.pose(&sheet);
        // The corner as the shape's own frame has it: the page's point carried down through the groups, and then down the shape's pose.
        (read_block(&reader, &sheet), shape, reader.group_flips(&at), shape.down(reader.point_from_page(&at, (x, y))))
    };
    let old_corner = block.pose(&shape, groups).up((0.0, 0.0));
    if (block.width - width).abs() <= SAME_PLACE
        && (block.height - height).abs() <= SAME_PLACE
        && (old_corner.0 - corner.0).abs() <= SAME_PLACE
        && (old_corner.1 - corner.1).abs() <= SAME_PLACE
    {
        return Ok(false);
    }
    let mut written = ensure_set(doc, &sheet)?;
    write_length(doc, &sheet, "TxtWidth", width)?;
    write_length(doc, &sheet, "TxtHeight", height)?;
    written.extend(["TxtWidth", "TxtHeight"].map(CellAddr::direct));
    // The local pin for the new size, worked out on its own (the pin is placed with it, and the page is recalculated once).
    let loc = (evaluate_number(doc, &sheet, "TxtLocPinX").unwrap_or(block.loc.0), evaluate_number(doc, &sheet, "TxtLocPinY").unwrap_or(block.loc.1));
    // The pin is the local pin carried from the corner by the block's turn and the flips of the shape and of its groups.
    let to_pin = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: block.angle, flip_x: shape.flip_x != groups.0, flip_y: shape.flip_y != groups.1 }
        .up_vector(loc);
    for (name, was, now) in [("TxtPinX", block.pin.0, corner.0 + to_pin.0), ("TxtPinY", block.pin.1, corner.1 + to_pin.1)] {
        if (now - was).abs() > SAME_PLACE {
            write_length(doc, &sheet, name, checked(name, now)?)?;
            written.push(CellAddr::direct(name));
        }
    }
    settle_cells(doc, page, &sheet, written)?;
    Ok(true)
}

/// Turns the text block of shape `id` about its pin: `Turn::By` a turn on the page, counterclockwise, and `Turn::To` an
/// angle for `TxtAngle`, both in radians. → whether anything changed: an angle the cell has already writes nothing.
pub(crate) fn rotate_text_block(doc: &mut Document, page: u32, id: u32, turn: Turn) -> Result<bool, Problem> {
    let (Turn::To(value) | Turn::By(value)) = turn;
    if !value.is_finite() || value.abs() > MAX_TURN {
        return Err(Problem::bad("the angle must be a number of a few turns at most"));
    }
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    let block = read_block(&reader, &sheet);
    let mirrored = reader.is_mirrored(&at);
    let wanted = tidy_angle(match turn {
        Turn::To(angle) => angle,
        Turn::By(by) => block.angle + if mirrored { -by } else { by },
    });
    if same_angle(wanted, block.angle) {
        return Ok(false);
    }
    let native_pose = crate::draw::label::native_text(&reader, &at, &sheet).then(|| reader.pose(&sheet));
    let mut written = ensure_set(doc, &sheet)?;
    write_angle_cell(doc, &sheet, "TxtAngle", wanted)?;
    // Respect redirected writes to BOUND or SETATREF: those formulas own the cell.
    if let Some(pose) = native_pose
        && doc.shape(&at).and_then(|shape| shape.sheet.cell("TxtAngle")).is_some_and(|cell| cell.formula.text().is_none())
    {
        let (addr, edit) = match turn {
            Turn::By(_) => {
                let heading = tidy_angle(pose.angle + if pose.flip_x != pose.flip_y { -wanted } else { wanted }).to_degrees();
                let formula = diacraft_formula::parse(&format!("IF(FlipX=FlipY,1,-1)*({heading} deg-Angle)"));
                (CellAddr::direct("TxtAngle"), CellEdit::Formula { formula: formula.into(), value: Some(Value::from_text(&wanted.to_string())) })
            }
            Turn::To(_) => {
                let addr = crate::draw::label::user_value(crate::draw::label::LOCAL_ANGLE);
                written.push(addr.clone());
                (addr, CellEdit::Value(Value::from_text("1")))
            }
        };
        write_cells(doc, vec![(sheet.clone(), addr, edit)])?;
    }
    written.push(CellAddr::direct("TxtAngle"));
    settle_cells(doc, page, &sheet, written)?;
    Ok(true)
}
