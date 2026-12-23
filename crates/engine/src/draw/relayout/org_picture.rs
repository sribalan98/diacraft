//! The picture on a position: Org Chart, Picture, Insert Picture, Change Picture, Delete Picture and Hide Picture (`docs/commands/diagrams.md` "The
//! picture on a position", ours; "Org chart picture on a
//! shape").
//!
//! A single-form position holds the picture as its own `ForeignData`, drawn in the box of its `ImgOffsetX` to `ImgHeight`,
//! formulas of its size; a group holds it on its `frame` member (`org_group::parts`). Hide is the user cell
//! `User.DiaCraftOrgPictureHidden`, and Delete takes the picture and its cells away. Every command takes the `ID` of a position or of any of its
//! members (`org_group::position_of`), and `take` and `put` carry a picture through a change of master (`org_group::take_picture`, `carry_picture`).
//! A family (`org_style.rs`) draws it in its slot, or holds it unshown. **Files.** `.diacraft` and VSDX keep a shape's `ForeignData`
//! whatever its type; for `.odg` the tests in `integration-tests/crates/engine/it/draw/relayout/orgchart_files.rs` say what a save keeps.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, ForeignData, RawAttrs, RowKey, Shape, ShapeRef, ShapeType, SheetRef, Value as CellValue};

use super::super::pictures::{self, Info, media_for};
use super::super::settle::{settle, settle_cells};
use super::super::{Problem, shape_mut, write_cells};
use super::org_group::{self, Form};
use super::org_style;
use crate::stencil::number_text;

/// The user cell that hides the picture.
pub(crate) const HIDDEN_ROW: &str = "DiaCraftOrgPictureHidden";

/// The share of the height the square of the picture is across, and the share each side of it is in from the shape's edge.
const SQUARE: f64 = 0.84;
const PAD: f64 = 0.08;

/// The cells a picture writes, by name: the box and the text block.
const CELLS: [&str; 6] = ["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight", "TxtWidth", "TxtPinX"];

/// The cells of a picture's box: what a `frame` member's picture writes, which writes no text block.
const BOX: [&str; 4] = ["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"];

/// The most a picture's proportions are taken to be, either way: a picture thinner than that is drawn as that thin.
const MOST_ASPECT: f64 = 1.0e3;

/// The share of what a portrait picture passes its frame by that is cut at the bottom: a quarter goes above the frame, three quarters below.
const PORTRAIT_LOW: f64 = 0.75;

/// What a position's picture is now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PictureState {
    /// The shape holds a picture.
    pub has: bool,
    /// It is hidden.
    pub hidden: bool,
}

/// Where the picture of a position is held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Holder {
    /// The position's own shape: the single form.
    Own(ShapeRef),
    /// The `frame` member of the group `group` (its `ID`).
    Frame { group: u32, frame: ShapeRef },
    /// Nowhere: a group with no `frame` (Compact's; a reference position with no picture).
    None,
}

/// What setting a picture did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PictureSet {
    /// The drawing held the same bytes already.
    pub shared: bool,
    /// The shape had a picture, which this one replaced.
    pub replaced: bool,
    /// The position's frame has no size (the Vacancy's): the picture is kept and nothing of it is drawn.
    pub held: bool,
}

/// Where [`put`] put a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Put {
    /// On the position, or on its `frame`.
    Placed,
    /// On a `frame` of zero size: kept, and nothing of it drawn.
    Held,
    /// Nowhere: the group has no `frame`. Nothing was written.
    NoFrame,
}

/// What [`take`] took off a position.
pub(super) struct Taken {
    /// The picture, when the position held one (Delete Picture also takes a single shape's cells left with none).
    pub(super) picture: Option<Arc<ForeignData>>,
    /// Whether it was hidden.
    pub(super) hidden: bool,
}

fn hidden_addr() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(HIDDEN_ROW), "Value")
}

/// A formula of `Height` for the share `k`, with the value it gives at `height`.
fn of_height(k: f64, height: f64) -> Cell {
    Cell::with_formula(&format!("Height*{}", number_text(k)), Some(CellValue::from_text(&number_text(k * height)))).with_unit("IN")
}

/// `IF(User.DiaCraftOrgPictureHidden=1,0,<formula>)`: the cell is 0 when the picture is hidden.
fn unless_hidden(formula: &str, value: f64) -> Cell {
    Cell::with_formula(&format!("IF(User.{HIDDEN_ROW}=1,0,{formula})"), Some(CellValue::from_text(&number_text(value)))).with_unit("IN")
}

/// Where the position `at` holds its picture: its `frame` member for the group form (the fallback included: the first member with a picture of a group that names
/// no frame), itself for the single form.
pub(super) fn holder(doc: &Document, at: &ShapeRef) -> Holder {
    match org_group::form(doc, at) {
        Form::Single => Holder::Own(at.clone()),
        Form::Group => match (doc.shape(at), org_group::parts(doc, at).frame()) {
            (Some(group), Some(frame)) => Holder::Frame { group: group.id, frame: frame.at.clone() },
            _ => Holder::None,
        },
    }
}

fn holds_picture(shape: &Shape) -> bool {
    shape.foreign.as_ref().is_some_and(|f| f.picture.is_some())
}

/// Whether the hidden flag position `at` reads, its own or its master's, holds a number other than 0: a group dropped from a position master holds none of its own, and the master's
/// is 1 while the card shows no picture.
fn flag_in_effect(doc: &Document, at: &ShapeRef) -> bool {
    let found = diacraft_doc::Resolver::new(doc).resolve(&SheetRef::Shape(at.clone()), &hidden_addr());
    found.and_then(|f| f.value.cell).and_then(|c| c.value.as_ref()).and_then(CellValue::number).is_some_and(|n| n != 0.0)
}

/// The picture of position `at` now: the frame member's for the group form, the flag the position's own or its master's in both forms.
pub(crate) fn state(doc: &Document, at: &ShapeRef) -> PictureState {
    let Some(shape) = doc.shape(at) else { return PictureState::default() };
    let has = match holder(doc, at) {
        Holder::Own(_) => holds_picture(shape),
        Holder::Frame { frame, .. } => doc.shape(&frame).is_some_and(|m| holds_picture(m)),
        Holder::None => false,
    };
    PictureState { has, hidden: has && flag_in_effect(doc, at) }
}

/// A picture's width over its height, from its bytes: 1 for a picture whose size is not read, and never past [`MOST_ASPECT`] either way.
pub(super) fn aspect_of(foreign: &ForeignData) -> f64 {
    let aspect = foreign.picture.as_ref().and_then(|media| pictures::inspect(&media.bytes).ok()).map_or(1.0, |info| info.width / info.height);
    if aspect.is_finite() && aspect > 0.0 { aspect.clamp(1.0 / MOST_ASPECT, MOST_ASPECT) } else { 1.0 }
}

/// The box of a picture on the `frame` member of the group `group` (its `ID`), a member `width` by `height`: the
/// picture **fills the shorter side of the member's box and is cropped** (the renderer cuts a picture to its shape's frame), its proportions (`aspect`, width over
/// height) kept; the two sizes `MAX(Width,Height*a)` and `MAX(Height,Width/a)` of the member's own size, each 0 while the group's flag hides the picture, and the offsets
/// `(Width-ImgWidth)*0.5` and `(Height-ImgHeight)*0.5`: centred, but a **portrait** picture (taller than wide) is cut one to three, its `ImgOffsetY` `(Height-ImgHeight)*0.75`.
pub(super) fn frame_cells(group: u32, width: f64, height: f64, aspect: f64, hidden: bool) -> Vec<(&'static str, Cell)> {
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect.clamp(1.0 / MOST_ASPECT, MOST_ASPECT) } else { 1.0 };
    let (across, down) = (number_text(aspect), number_text(1.0 / aspect));
    let (wide, high) = (format!("MAX(Width,Height*{across})"), format!("MAX(Height,Width*{down})"));
    let (fw, fh) = if hidden { (0.0, 0.0) } else { (width.max(height * aspect), height.max(width / aspect)) };
    // A portrait picture is cut one to three, top to bottom; any other stays centred.
    let low = if aspect < 1.0 { PORTRAIT_LOW } else { 0.5 };
    let inches = |formula: String, value: f64| Cell::with_formula(&formula, Some(CellValue::from_text(&number_text(value)))).with_unit("IN");
    let sized = |formula: &str, value: f64| inches(format!("IF(Sheet.{group}!User.{HIDDEN_ROW}=1,0,{formula})"), value);
    vec![
        ("ImgOffsetX", inches("(Width-ImgWidth)*0.5".to_owned(), (width - fw) * 0.5)),
        ("ImgOffsetY", inches(format!("(Height-ImgHeight)*{}", number_text(low)), (height - fh) * low)),
        ("ImgWidth", sized(&wide, fw)),
        ("ImgHeight", sized(&high, fh)),
    ]
}

/// The cells of a picture on a position with no family: its box in the square at the left of a shape `width` by `height` (drawing units) and the text block beside it, the picture's
/// proportions (`aspect`, width over height) kept inside the square: the longer side fills it.
pub(super) fn cells(width: f64, height: f64, aspect: f64) -> Vec<(&'static str, Cell)> {
    let aspect = aspect.max(1.0e-3);
    let (fw, fh) = if aspect >= 1.0 { (SQUARE, SQUARE / aspect) } else { (SQUARE * aspect, SQUARE) };
    let (ox, oy) = (PAD + (SQUARE - fw) / 2.0, PAD + (SQUARE - fh) / 2.0);
    let text_width = (width - height).max(width * 0.25);
    vec![
        ("ImgOffsetX", of_height(ox, height)),
        ("ImgOffsetY", of_height(oy, height)),
        ("ImgWidth", unless_hidden(&format!("Height*{}", number_text(fw)), fw * height)),
        ("ImgHeight", unless_hidden(&format!("Height*{}", number_text(fh)), fh * height)),
        (
            "TxtWidth",
            Cell::with_formula(
                &format!("IF(User.{HIDDEN_ROW}=1,Width,MAX(Width-Height,Width*0.25))"),
                Some(CellValue::from_text(&number_text(text_width))),
            )
            .with_unit("IN"),
        ),
        (
            "TxtPinX",
            Cell::with_formula(
                &format!("IF(User.{HIDDEN_ROW}=1,Width*0.5,Height+TxtWidth*0.5)"),
                Some(CellValue::from_text(&number_text(height + text_width * 0.5))),
            )
            .with_unit("IN"),
        ),
    ]
}

/// The `ForeignData` of a picture of `bytes`.
fn foreign_of(info: &Info, media: Arc<diacraft_doc::Media>) -> Arc<ForeignData> {
    let attrs = RawAttrs::from_pairs([("ForeignType", info.format.foreign_type())]);
    Arc::new(ForeignData { attrs, picture: Some(media), ..ForeignData::default() })
}

/// The width and the height of a shape, as numbers.
fn size_of(doc: &Document, at: &ShapeRef) -> (f64, f64) {
    let reader = super::super::read::Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))
}

/// Puts the picture `foreign` on the position `at` of `page`, shown or `hidden`: on its `frame` member for the group form (the member's `ForeignData` and
/// `Type` `Foreign`, its box in its own, the group's flag; no text block), on the shape for the single form (the square at its left and the text block
/// beside it). A family the position wears draws it again. Refused in words for a shape or a frame with no size to put it in; a frame of zero size keeps it ([`Put::Held`]).
pub(super) fn put(doc: &mut Document, page: u32, at: &ShapeRef, foreign: Arc<ForeignData>, hidden: bool) -> Result<Put, Problem> {
    let id = doc.shape(at).map(|s| s.id).ok_or_else(|| Problem::failed("the position went away"))?;
    let aspect = aspect_of(&foreign);
    let earlier = doc.clone();
    let flag = CellEdit::Cell(Cell::constant(CellValue::from_text(if hidden { "1" } else { "0" })));
    let group_sheet = SheetRef::Shape(at.clone());
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = vec![(group_sheet.clone(), hidden_addr(), flag)];
    let mut touched: Vec<(SheetRef, CellAddr)> = vec![(group_sheet, hidden_addr())];
    let (holder_at, cells, placed) = match holder(doc, at) {
        Holder::None => return Ok(Put::NoFrame),
        Holder::Own(own) => {
            let (width, height) = size_of(doc, &own);
            if !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0) {
                return Err(Problem::failed(format!("position {id} has no size to put a picture in")));
            }
            (own, cells(width, height, aspect), Put::Placed)
        }
        Holder::Frame { group, frame } => {
            // The group's flag at 0 first, so that a member the masters shrink to nothing while it is 1 (after Delete) takes its shown size before its box and
            // whether it is placed are worked out; the flag the picture is to have is written with the box.
            if flag_in_effect(doc, at) {
                let shown = vec![(SheetRef::Shape(at.clone()), hidden_addr(), CellEdit::Value(CellValue::from_text("0")))];
                write_cells(doc, shown)?;
                settle_cells(doc, page, vec![(SheetRef::Shape(at.clone()), hidden_addr())])?;
            }
            let (width, height) = size_of(doc, &frame);
            if !(width.is_finite() && height.is_finite() && width >= 0.0 && height >= 0.0) {
                return Err(Problem::failed(format!("the picture frame of position {id} has no size to put a picture in")));
            }
            // A member 0 by 0 with the flag at 0 is so in its master (the Vacancy's, M4): it holds the picture and draws none of it.
            let placed = if width > 0.0 && height > 0.0 { Put::Placed } else { Put::Held };
            (frame, frame_cells(group, width, height, aspect, hidden), placed)
        }
    };
    {
        let shape = shape_mut(doc, page, &holder_at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        shape.foreign = Some(foreign);
        shape.tidy_rel_source();
        // A shape of `Type` `Foreign` holds its picture in every format (a VSDX reader takes `ForeignData` of that type only); it keeps its geometry, text, data and glue.
        shape.kind = ShapeType::Foreign;
    }
    let sheet = SheetRef::Shape(holder_at);
    for (name, cell) in cells {
        writes.push((sheet.clone(), CellAddr::direct(name), CellEdit::Cell(cell)));
        touched.push((sheet.clone(), CellAddr::direct(name)));
    }
    write_cells(doc, writes)?;
    if org_style::style_of(doc, at).is_some() {
        // A position with a family draws the picture in the family's slot.
        org_style::refresh(doc, page, at)?;
        settle(doc, &earlier, page, &[id], &[])?;
    } else {
        settle_cells(doc, page, touched)?;
    }
    Ok(placed)
}

/// Takes the shape's own hidden flag row away, and the `User` section it leaves empty.
fn drop_flag(shape: &mut Shape) {
    let mut counted = shape.counted_sheet();
    for section in counted.sheet.sections.iter_mut() {
        if section.name.as_str() == "User" && section.rows.iter().any(|row| row.name.as_deref() == Some(HIDDEN_ROW)) {
            let section = Arc::make_mut(section);
            section.retain_rows(|row| row.name.as_deref() != Some(HIDDEN_ROW));
        }
    }
    counted.remove_sections(|s| s.name.as_str() == "User" && s.rows.is_empty() && s.cells.is_empty());
}

/// Takes the picture of the shape at `holder` away with the cells `names` and gives it back its `Type`.
fn clear(shape: &mut Shape, names: &[&str]) {
    shape.foreign = None;
    shape.tidy_rel_source();
    if shape.kind == ShapeType::Foreign {
        shape.kind = ShapeType::Shape;
    }
    let mut counted = shape.counted_sheet();
    for name in names {
        counted.remove_cell(&CellAddr::direct(name));
    }
}

/// Takes the picture of position `at` of `page` away, as Delete Picture does: the frame member's `ForeignData`, `Type` and own box (group form; the group's flag is then
/// written 1, as Hide writes it) or the shape's, its box, its text block and its flag (single form); a family it wears is drawn again. → the picture and whether it was hidden, or `None` with nothing changed for a
/// position that holds none. `any_cells` takes the cells away from a single-form position that holds them with no picture too (Delete Picture does).
pub(super) fn take(doc: &mut Document, page: u32, at: &ShapeRef, any_cells: bool) -> Result<Option<Taken>, Problem> {
    let Some(shape) = doc.shape(at) else { return Err(Problem::failed("the position went away")) };
    let (id, hidden) = (shape.id, flag_in_effect(doc, at));
    let (holder_at, names): (ShapeRef, &[&str]) = match holder(doc, at) {
        Holder::None => return Ok(None),
        Holder::Own(own) => (own, &CELLS),
        Holder::Frame { frame, .. } => (frame, &BOX),
    };
    let Some(held) = doc.shape(&holder_at) else { return Ok(None) };
    let picture = held.foreign.clone().filter(|f| f.picture.is_some());
    let leftovers = any_cells && (held.foreign.is_some() || names.iter().any(|n| held.sheet.cell(n).is_some()));
    if picture.is_none() && !leftovers {
        return Ok(None);
    }
    let before = doc.clone();
    let on_frame = holder_at != *at;
    clear(shape_mut(doc, page, &holder_at.path).ok_or_else(|| Problem::failed("the shape went away"))?, names);
    if on_frame {
        // **Delete looks like Hide**: the group's flag is written 1, so the masters shrink the member to nothing; its picture box is the master's again.
        let mut writes = vec![(SheetRef::Shape(at.clone()), hidden_addr(), CellEdit::Cell(Cell::constant(CellValue::from_text("1"))))];
        // A frame that no part row names was the frame by its picture alone (the fallback, a reference drawing's position): with the picture gone it holds the
        // row that names it, so that Insert Picture finds it again.
        if !org_group::has_part_row(doc, &holder_at) {
            let part = CellAddr::in_row("User", None, RowKey::name(org_group::PART_ROW), "Value");
            let named = Cell::constant(CellValue::from_text(org_group::Part::Frame.name())).with_unit("STR");
            writes.push((SheetRef::Shape(holder_at.clone()), part, CellEdit::Cell(named)));
        }
        write_cells(doc, writes)?;
    } else {
        drop_flag(shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the position went away"))?);
    }
    org_style::refresh(doc, page, at)?;
    settle(doc, &before, page, &[id], &[])?;
    Ok(Some(Taken { picture, hidden }))
}

/// Puts a picture of `bytes` (which `info` says what they are) on position `id` (or the position a member `id` belongs to), replacing the one it has (Insert Picture and Change
/// Picture): on its `frame` member for the group form, on the shape for the single form. The picture is shown, even when the one it replaces was
/// hidden. Refused, with the document as it was, for a shape that is no position, a group position with no `frame`, a shape or frame with no size, and pictures that would pass
/// the drawing's budget (`media_for`).
pub(crate) fn set_picture(doc: &mut Document, page: u32, id: u32, info: &Info, bytes: Arc<[u8]>) -> Result<PictureSet, Problem> {
    let position = org_group::position_of(doc, page, id)?;
    if holder(doc, &position.at) == Holder::None {
        return Err(Problem::bad(format!(
            "position {} has no picture frame to put a picture in (its master draws none, as the Compact family's cards)",
            position.id
        )));
    }
    let before = state(doc, &position.at);
    let (media, shared) = media_for(doc, info, bytes)?;
    let put = put(doc, page, &position.at, foreign_of(info, media), false)?;
    Ok(PictureSet { shared, replaced: before.has, held: put == Put::Held })
}

/// Takes position `id`'s picture away (Delete Picture): the frame member's `ForeignData`, `Type` and box (group form), or the shape's `ForeignData`, box and text block's
/// cells (single form), and the user cell. → whether it had one.
pub(crate) fn delete_picture(doc: &mut Document, page: u32, id: u32) -> Result<bool, Problem> {
    let position = org_group::position_of(doc, page, id)?;
    Ok(take(doc, page, &position.at, true)?.is_some())
}

/// Hides or shows position `id`'s picture (Hide Picture): the position's user cell, which the box (and a single form's text block) reads. → whether it changed. A shape with no picture is refused in words.
pub(crate) fn hide_picture(doc: &mut Document, page: u32, id: u32, hidden: bool) -> Result<bool, Problem> {
    let position = org_group::position_of(doc, page, id)?;
    let (id, at) = (position.id, position.at);
    let now = state(doc, &at);
    if !now.has {
        return Err(Problem::bad(format!("position {id} has no picture to hide or show")));
    }
    if now.hidden == hidden {
        return Ok(false);
    }
    let sheet = SheetRef::Shape(at);
    let value = CellValue::from_text(if hidden { "1" } else { "0" });
    write_cells(doc, vec![(sheet.clone(), hidden_addr(), CellEdit::Value(value))])?;
    settle_cells(doc, page, vec![(sheet, hidden_addr())])?;
    Ok(true)
}
