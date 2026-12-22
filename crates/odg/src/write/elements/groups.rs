//! New groups: a group of new shapes is a `draw:g` holding its members, each placed on the page by the map of the groups around it, as a group has
//! no frame of its own in ODF.
//!
//! The reader rebuilds a group from its members as their box, so a group whose frame is that box within [`FRAME_TOLERANCE`] is written as
//! it is, whatever the turn of its members. One whose frame is not that box is written as its members all the same, with a
//! [`crate::SaveNote::GroupFrameNotKept`]. A group's cells beyond its frame ride in DiaCraft's document file (`ext::docfile`, `group` entries), and
//! its own text in one more member, its face ([`Face`]). **A turned or flipped group** writes each member at its page pose ([`super::own::PageTurn`])
//! and the face at the group's, and its page turn and flips ride in its entry ([`KeptFrame`], [`ATTR_TURN`]); where the turn has no place (a flat
//! drawing, a group whose name is not its own) and there is no face, the members are written and the save says so. A flip of a group of the file is
//! written by its members' kinds. A frame that is not numbers is refused in words.
mod face;
mod face_mark;
mod kept_frame;
mod span;

use diacraft_doc::Shape;

use super::own;
use crate::read::Affine;
use crate::write::changes::compare::NewShape;
use crate::write::{GroupFigures, WriteError, styling};
pub(crate) use face::Face;
pub(crate) use face_mark::FaceMark;
pub(crate) use kept_frame::KeptFrame;
pub(crate) use span::Span;

/// How far a new group's frame may be from the box of its members and still be that box, inches: a millionth of an inch (25 nanometres, a four-hundredth of the
/// hundredth of a millimetre a path is written in). **The frame cells of a drawing handed to the writer are at nine places** (`flatten.rs` of the engine writes each
/// number so, and so does `shape.group`), so the group's size and pin are off the exact box by half a billionth each, and a member's box worked from its pin, its size
/// and its angle each so rounded is off by that and by a turn of half a billionth of a radian carried to its corners: a few parts in a hundred million at the size of a
/// page, a hundred times less than this. A frame within it reads back as the session's (the reader makes the box from what is written, at 1E-12).
pub(crate) const FRAME_TOLERANCE: f64 = 1e-6;

/// The part of the size of a group that its frame may be off its members' box by, beside [`FRAME_TOLERANCE`]: a billionth of the largest length the frame has (a member
/// turned by a rounded angle is off by that angle's half billionth of a radian times its distance from the turn, which grows with the size of the group, and a drawing
/// nested deeply carries the rounding of each level), so that a group a thousand inches wide is held to a millionth of that and not to a millionth of an inch.
pub(crate) const FRAME_RELATIVE: f64 = 1e-9;

/// The words of the refusal of a group's text that no face can hold: the face is a custom shape on the group's frame, so the words of a group whose frame is no lengths
/// above 0 have no place in the file; they are refused, and never dropped.
pub(crate) const WORDS_GROUP_TEXT_NO_FACE: &str = "a text on a group whose frame has no size (a group's text is written in one more member on the group's frame, which such a group does not have in the file: give the group a size, or put the text on a shape beside it)";

/// The words of the refusal of a new picture that holds members (a picture is written as a frame holding the picture, and a group as a `draw:g` holding its members: the
/// shape cannot be both).
pub(crate) const WORDS_PICTURE_GROUP: &str =
    "a new picture that is a group (a picture is written as a frame and a group as its members: take the members out of the picture)";

/// The words of the refusal of a new line or connector that holds members (a one-dimensional shape is written as a line or a connector, and a group as its members: the
/// shape cannot be both, and the ends of a `draw:g` are nobody's).
pub(crate) const WORDS_LINE_GROUP: &str = "a new line or connector that is a group (a one-dimensional shape is written as a line or a connector and a group as its members: take the members out of it)";

/// The local name of the attribute of DiaCraft's extension that marks the automatic style of a group's face, the one more member that holds the group's own figure and words
/// (`diacraft:face`), and its two values: `1` for a face that holds the group's figure (and its words, when it has any), `text` for one that holds its words alone.
pub(crate) const FACE_ATTR: &str = "face";

/// The sections of a shape's text rows: what a face's words are formatted by, and ride with them.
pub(crate) const TEXT_SECTIONS: [&str; 4] = ["Character", "Paragraph", "Tabs", "Field"];

/// The path of a text face, which draws nothing (its style has no fill and no line): the rectangle of its frame, so that another program sets the words in the frame.
pub(crate) const TEXT_FACE_PATH: &str = "M 0 0 L 21600 0 21600 21600 0 21600 Z N";

/// The cells of a group's text block and of its margins and alignment that its face says and a read gives back (`read`'s `FACE_TEXT_CELLS`), each with the length of the frame a
/// share of it names, for a cell that has one.
const BLOCK_SAID: [(&str, Option<&str>); 6] = [
    ("TxtPinX", Some("Width")),
    ("TxtPinY", Some("Height")),
    ("TxtWidth", Some("Width")),
    ("TxtHeight", Some("Height")),
    ("TxtAngle", None),
    ("VerticalAlign", None),
];

/// The name of the attribute of a group's entry in DiaCraft's document file that holds the box its members take up in its own frame: `x0 y0 x1 y1`, inches.
pub(crate) const ATTR_MEMBERS_BOX: &str = "box";

/// The name of the attribute of a group's entry that holds the frame the entry keeps: `Width Height LocPinX LocPinY`, inches.
pub(crate) const ATTR_FRAME: &str = "frame";

/// The name of the attribute of a group's entry that holds its turn and flips on the page (item 5): `a fx fy`, the page turn in radians as the shortest text
/// that reads back as it, then the page `FlipX` and `FlipY` as `0` or `1`. It rides beside `box` and `frame` and never as a cell of the entry's sheet: the reader needs the
/// page turn before it measures the members, and a group's `Angle`, `FlipX` and `FlipY` cells say its turn in the group round it, not on the page.
pub(crate) const ATTR_TURN: &str = "turn";

/// The attribute of a group's entry that says which standard glue id (0 top, 1 right, 2 bottom, 3 left) each of the group's first four connection rows is on (
/// item 5): four numbers, the id of row 0 first. Written for a group whose rows are the four side middles in another order than DiaCraft's basic shapes have them.
pub(crate) const ATTR_SIDES: &str = "sides";

/// The largest turn a `turn` attribute may hold, radians.
const MOST_TURN: f64 = 1e6;

/// How far a carried turn read again may be from the one the session holds and be it still (radians): a save of what was read writes the same turn.
const SAME_TURN: f64 = 1e-12;

/// The largest number a kept frame's attribute may hold, inches: a frame past it is no drawing's, and an entry that holds one keeps no frame.
const MOST_FRAME_NUMBER: f64 = 1e9;

/// How far a number of a kept frame read again may be from the one the session holds and still be it, as a part of its size and an inch: a billionth. The box of a group's
/// members read again is worked from the members' places, which the file holds within [`crate::write::markup::lengths::TOLERANCE`] of the session's; a few such roundings add up past that
/// figure but stay far below a billionth.
const SAME_FRAME_NUMBER: f64 = 1e-9;

/// A group of a page whose frame is not the box of its members and that DiaCraft's document file (a flat drawing: its own style) keeps ([`frames_off_box`]).
pub(crate) struct FrameOff<'a> {
    /// The group.
    pub shape: &'a Shape,
    /// The frame its entry keeps.
    pub frame: KeptFrame,
}

/// A box as `(x0, y0, x1, y1)`, inches, y up.
type Box4 = (f64, f64, f64, f64);

/// How far a group's frame may be from the box of its members in a drawing whose group has the largest length `scale` (inches): [`FRAME_TOLERANCE`] or
/// [`FRAME_RELATIVE`] of the length, whichever is more. (A length that is not a number leaves [`FRAME_TOLERANCE`].)
pub(crate) fn tolerance(scale: f64) -> f64 {
    FRAME_TOLERANCE.max(FRAME_RELATIVE * scale)
}

/// The box a shape takes up in its parent's frame: its frame turned, or for a 1-D shape its two ends. `None` for a cell that is not a number.
pub(crate) fn extent(shape: &Shape) -> Option<Box4> {
    if shape.sheet.cell("BeginX").is_some() {
        let [a, b] = own::ends(&shape.sheet, &Affine::IDENTITY)?;
        return Some((a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)));
    }
    let pose = own::pose_2d(&shape.sheet, &Affine::IDENTITY)?;
    let [a, b, c, d] = pose.lin;
    let (w, h) = pose.size;
    let (ex, ey) = (((a.abs() * w) + (c.abs() * h)) / 2.0, ((b.abs() * w) + (d.abs() * h)) / 2.0);
    Some((pose.centre.0 - ex, pose.centre.1 - ey, pose.centre.0 + ex, pose.centre.1 + ey))
}

/// What `shape` takes up in its parent's frame, as the reader counts it: its extent for a leaf, and for a group the box of its members' spans carried by its own place (the box of a turned
/// group is the box of its members' box, not of their own corners, which is smaller where they do not fill it). No input makes the walk recurse; one step for each shape.
pub(crate) fn span_of(shape: &Shape, steps: &mut u64) -> Span {
    // The shapes of the subtree in the order they are met, each with the place of its group in the list: a group is met before its members.
    let mut nodes: Vec<(&Shape, Option<usize>)> = vec![(shape, None)];
    let mut at = 0;
    while let Some(&(here, _)) = nodes.get(at) {
        *steps = steps.saturating_add(1);
        nodes.extend(here.children.iter().map(|c| (&**c, Some(at))));
        at += 1;
    }
    // From the last shape to the first, each shape's span joins its group's.
    let mut inside = vec![Span::Empty; nodes.len()];
    for (i, &(here, parent)) in nodes.iter().enumerate().rev() {
        let span = if here.children.is_empty() {
            extent(here).map_or(Span::Unreadable, Span::Box)
        } else {
            inside.get(i).copied().unwrap_or(Span::Empty).carried(own::local_to_parent(&here.sheet))
        };
        match parent.and_then(|p| inside.get_mut(p)) {
            Some(slot) => *slot = slot.join(span),
            None => return span,
        }
    }
    Span::Empty
}

/// What the members of each new group take up in the group's own frame, for the list of new shapes `news` (a group is followed by its members, so a member's place is
/// after its group's): **the shapes that the reader would find inside the group, to the leaves.** A member that is a group counts by the box of its own members (carried
/// by its map), and not by its own frame, which the file does not keep: the reader makes each group's frame from its members, so the frame of a group round it is the box of
/// theirs. One pass from the last shape to the first, each shape once, so the cost is the number of shapes and no more. Gives one entry for each new shape (the span of a
/// shape that holds no member is [`Span::Empty`]), or none at all when the list holds no member of a group.
pub(crate) fn spans_inside(news: &[NewShape], steps: &mut u64) -> Result<Vec<Span>, WriteError> {
    if news.iter().all(|n| n.parent.is_none() && n.shape.children.is_empty()) {
        return Ok(Vec::new());
    }
    let mut inside: Vec<Span> = Vec::new();
    inside.try_reserve_exact(news.len()).map_err(|_| WriteError::Limit { what: "memory for the new shapes of a page", max: news.len() as u64 })?;
    inside.resize(news.len(), Span::Empty);
    // The members of a new group that are shapes of the file, moved into it: they are no new shape, and count in its box from the model.
    let new_ids: std::collections::HashSet<u32> = news.iter().map(|n| n.shape.id).collect();
    for (k, n) in news.iter().enumerate() {
        for member in n.shape.children.iter().filter(|m| !new_ids.contains(&m.id)) {
            let span = span_of(member, steps);
            if let Some(slot) = inside.get_mut(k) {
                *slot = slot.join(span);
            }
        }
    }
    for (k, n) in news.iter().enumerate().rev() {
        *steps = steps.saturating_add(1);
        let Some(parent) = n.parent else { continue };
        let span = if n.shape.children.is_empty() {
            extent(&n.shape).map_or(Span::Unreadable, Span::Box)
        } else {
            inside.get(k).copied().unwrap_or(Span::Empty).carried(own::local_to_parent(&n.shape.sheet))
        };
        if let Some(slot) = inside.get_mut(parent) {
            *slot = slot.join(span);
        }
    }
    Ok(inside)
}

/// Whether a group of the model was read with an automatic graphic style of its own (`draw:style-name`, held by the reader): the model writer writes that style back with the group
/// As it writes a shape's, and the cells the style gives the group are the markup's.
///
/// **The one answer is [`super::shapes::AsRead::of_group`]'s**: the group names a style when its record is not `Ok(None)`, so a group whose name the writer refuses (a character XML
/// 1.0 does not allow) is a styled group, as the markup sees it (it refuses the save), and the document file and the markup never tell two groups apart.
pub(crate) fn names_a_style(shape: &Shape) -> bool {
    !matches!(super::shapes::AsRead::of_group(shape), Ok(None))
}

/// The cells of a group that its own style says (the model path: [`names_a_style`]): **the cells the reader reads back from the style the writer writes**, which are no data of DiaCraft's for
/// the group, and so no entry of the document file is made for them (`ext::docfile`). The same cells [`super::shapes`] writes natively for a shape of the file, but those a file's colour
/// or number spells back as they are (a cell with a formula, or a colour the file does not spell as the cell does, is carried beside the style, as an entry says).
pub(crate) fn style_cells(shape: &Shape) -> Vec<&'static str> {
    if !names_a_style(shape) {
        return Vec::new();
    }
    let (_, mut ops, mut names) = super::shapes::native_style_as(&shape.sheet, &[], true, true);
    styling::held::graphic_ops_said(shape, &mut ops, &mut names);
    names.retain(|name| shape.sheet.cells.get(*name).is_some_and(|cell| crate::ext::native::style_reproduced_read(name, cell)));
    names
}

/// The angle and the two flips a group's sheet holds, as numbers (a cell that is not there, or not a number, is 0).
pub(crate) fn turn_of_sheet(sheet: &diacraft_doc::Sheet) -> [f64; 3] {
    ["Angle", "FlipX", "FlipY"].map(|name| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0))
}

/// Whether `cell` is one the model gained at 0 for a turn cell (`Angle`, `FlipX`, `FlipY`) that the file's group (`base`) lacks: a constant 0 and nothing else on it. The
/// reader makes these cells only when they are not 0, so a group that holds one at 0 turns no more than one that holds none ([`turn_of_sheet`] reads both as 0), and the
/// cell is no change of the group's frame.
fn is_turn_gained_at_zero(base: &diacraft_doc::Sheet, name: &str, cell: &diacraft_doc::Cell) -> bool {
    ["Angle", "FlipX", "FlipY"].contains(&name)
        && base.cell(name).is_none()
        && matches!(cell.formula, diacraft_doc::FormulaSlot::Absent)
        && cell.error.is_none()
        && cell.raw.is_empty()
        && cell.extra.is_none()
        && cell.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0)
}

/// Whether `cell` is an `Angle` the model gained that the file's group lacks, a plain number and nothing else on it: **a turn, which is written** (its members turned, its entry's `turn`).
fn is_plain_turn_gained(base: &diacraft_doc::Sheet, name: &str, cell: &diacraft_doc::Cell) -> bool {
    name == "Angle"
        && base.cell(name).is_none()
        && matches!(cell.formula, diacraft_doc::FormulaSlot::Absent)
        && cell.error.is_none()
        && cell.raw.is_empty()
        && cell.extra.is_none()
        && cell.value.as_ref().and_then(diacraft_doc::Value::number).is_some_and(f64::is_finite)
}

/// Whether a group's change (`delta`, from the sheet `base` the file's group has) holds an edit of a frame cell that the file cannot say (`moved` says the group changed lists in this save, so a
/// formula Group or Add to Group gave it of its frame or pose rides in its entry): a cell of the frame given a formula
/// or other content, one set as a number to put the pin elsewhere, or one taken out. The frame is the box of the members and no entry of the document file carries it, so
/// such an edit would be written nowhere. **A turn cell the model gained at 0 is not one** ([`is_turn_gained_at_zero`]): it is the turn the file's group has, and the
/// change that holds it beside another cell is saved. **Nor is a size that goes back to the master's formula** ([`is_size_gone_back_to_the_master`]).
pub(crate) fn frame_cell_edited(base: &diacraft_doc::Sheet, delta: &own::Tier2Delta, moved: bool) -> bool {
    delta.cells.iter().any(|(name, cell)| {
        own::POSE_CELLS.contains(&name.as_str())
            && !(moved && rides_as_frame_formula(name.as_str(), cell))
            && !is_turn_gained_at_zero(base, name.as_str(), cell)
            && !is_plain_turn_gained(base, name.as_str(), cell)
            && !is_size_gone_back_to_the_master(base, name.as_str(), cell)
            && !had_a_riding_formula(base, name.as_str())
    }) || delta.removed_cells.iter().any(|name| own::POSE_CELLS.contains(&name.as_str()))
}

/// Whether the file's group holds a formula of its own in the frame cell `name` ([`rides_as_frame_formula`]): its entry carries it, so a change of it, to a number (a move
/// or a resize of a member group) or to another formula, is written: the entry is made again from the model, and the members are moved to the values.
fn had_a_riding_formula(base: &diacraft_doc::Sheet, name: &str) -> bool {
    base.cell(name).is_some_and(|cell| rides_as_frame_formula(name, cell))
}

/// Whether the frame or pose cell `name` of a group holds a formula that the markup cannot say and that the reader does not make: such a cell rides, formula and value, in the group's
/// entry of DiaCraft's document file (item 5). **The local pin at the middle**, `Width*0.5` and `Height*0.5`, is what the reader makes for a group, and
/// rides in no entry; a plain number rides in none either.
pub(crate) fn rides_as_frame_formula(name: &str, cell: &diacraft_doc::Cell) -> bool {
    let diacraft_doc::FormulaSlot::Local(formula) = &cell.formula else { return false };
    !matches!((name, &*formula.source), ("LocPinX", "Width*0.5") | ("LocPinY", "Height*0.5"))
}

/// **Whether a group whose frame cells have these numbers is read back on the frame the session has** (the member formulas' bullet):
/// every group is, by the box of its members, its face, its turn or the frame its entry (a flat drawing: its style) keeps, **but one whose frame is not numbers or is past what the reader reads**.
/// The numbers are the group's `Width`, `Height`, `LocPinX`, `LocPinY`, `PinX` and `PinY`. The engine asks this of every group round a member, and keeps the member's formulas only where it holds, so
/// that the writer and the engine judge alike.
#[must_use]
pub fn group_frame_reads_back([width, height, loc_x, loc_y, pin_x, pin_y]: [f64; 6]) -> bool {
    [width, height, loc_x, loc_y, pin_x, pin_y].iter().all(|v| v.is_finite() && v.abs() <= MOST_FRAME_NUMBER) && width >= 0.0 && height >= 0.0
}

/// Whether `cell` is the group's `Width` or `Height` gone from the number the file's group has back to the master's formula (after an `.odg` reopen a change of a plant's
/// spacing clears the size, so that the master's formula shows again). It is a resize: the members' box says the size, and a read gives the number again, as it did before.
fn is_size_gone_back_to_the_master(base: &diacraft_doc::Sheet, name: &str, cell: &diacraft_doc::Cell) -> bool {
    ["Width", "Height"].contains(&name)
        && base.cell(name).is_some_and(|had| matches!(had.formula, diacraft_doc::FormulaSlot::Absent))
        && matches!(cell.formula, diacraft_doc::FormulaSlot::Inherit)
        && cell.error.is_none()
        && cell.raw.is_empty()
        && cell.extra.is_none()
        && cell.value.as_ref().and_then(diacraft_doc::Value::number).is_some()
}

/// Whether the shape's own text holds anything: characters, or a field or a mark.
pub(crate) fn holds_text(shape: &Shape) -> bool {
    shape.text.as_ref().is_some_and(|t| t.parts.iter().any(|p| !matches!(p, diacraft_doc::TextPart::Chars(c) if c.is_empty())))
}

/// The face of the group `shape`, when the writer writes one ([`Face`]), judged by `figure` (the shape the caller resolved for the group, [`crate::write::WriteOptions::group_figures`]: its sheet the
/// group's frame, look, text block and text rows, its text the group's words) or, when there is none, by the group itself: **a two-dimensional group, turned or flipped or not (its face is written at the group's page pose), of a frame that is
/// lengths above 0, that draws a figure of its own or holds words of its own.** It draws a figure when its `DisplayMode` is not 0 (none is 2, the members over nothing)
/// **and its own `Geometry` sections a custom shape's path draws** (`geometry::drawn_outline`: each coordinate as its value is, since the rows ride in the
/// entry; an `EllipticalArcTo` the path cannot draw, or a section past what a path holds, gives none, and the entry alone carries the figure, as before). It holds words when its text holds
/// anything ([`holds_text`]), whatever its `DisplayMode`: the words are never dropped. `None` for any other shape: one with no members, or a 1-D one.
pub(crate) fn face_of(shape: &Shape, figure: Option<&Shape>) -> Option<Face> {
    let source = figure.unwrap_or(shape);
    let sheet = &*source.sheet;
    if shape.children.is_empty() || sheet.cell("BeginX").is_some() {
        return None;
    }
    let pose = own::pose_2d(sheet, &Affine::IDENTITY)?;
    let (w, h) = pose.size;
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return None;
    }
    let mode = sheet.cell("DisplayMode").and_then(|c| c.value.as_ref()?.number()).unwrap_or(2.0);
    let drawn = if mode != 0.0 && sheet.sections.iter().any(|s| s.name.as_str() == "Geometry") {
        super::geometry::drawn_outline(sheet).ok().map(|outline| (outline.path, outline.rows))
    } else {
        None
    };
    let words = words_of(shape, figure).is_some();
    if drawn.is_none() && !words {
        return None;
    }
    let (path, rows) = drawn.map_or((None, 0), |(path, rows)| (Some(path), rows));
    Some(Face { behind: mode == 1.0, path, rows, words })
}

/// The shape whose text and text rows a group's face holds: the caller's resolved figure when its text holds anything (an instance's words and rows merged with its master's), else the
/// group itself when its own text does; `None` for a group that holds no words.
pub(crate) fn words_of<'s>(shape: &'s Shape, figure: Option<&'s Shape>) -> Option<&'s Shape> {
    figure.filter(|f| holds_text(f)).or_else(|| holds_text(shape).then_some(shape))
}

/// Whether `cell` is a number a face's own markup says back: no formula, or a share of the length `axis` of the frame (`Width`, `Height*0.75`), which the read gives again by its
/// own formula of the same share.
fn is_said(cell: &diacraft_doc::Cell, axis: Option<&str>) -> bool {
    let Some(text) = cell.formula.text() else { return true };
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    axis.is_some_and(|axis| text == axis || text.strip_prefix(axis).and_then(|t| t.strip_prefix('*')).is_some_and(|k| k.parse::<f64>().is_ok()))
}

/// Takes the cells of the group's block that its face says into the sheet a read rebuilds (`native`), so that a flat drawing, which has no document file, holds no data for
/// them (the face carries the pose and the block).
pub(crate) fn block_said_into(sheet: &diacraft_doc::Sheet, native: &mut diacraft_doc::Sheet) {
    for (name, axis) in BLOCK_SAID {
        if let Some(cell) = sheet.cells.get(name)
            && is_said(cell, axis)
        {
            // A write the sheet refuses (a full list of cells) leaves the cell as data, which a flat file refuses by name.
            let _ = native.set_cell(&diacraft_doc::CellAddr::direct(name), cell.clone());
        }
    }
}

/// **The groups of `page` turned or flipped on the page whose face says their words and their block** (a face with words, whose block is the whole frame or a rectangle its
/// `draw:text-areas` says). One walk of the page, a step each, which stops past `room`.
pub(crate) fn said_by_faces(page: &diacraft_doc::Page, figures: &GroupFigures, steps: &mut u64, room: u64) -> std::collections::HashSet<u32> {
    let mut out = std::collections::HashSet::new();
    if page.shapes.iter().all(|s| s.children.is_empty()) {
        return out;
    }
    let mut stack: Vec<(&Shape, Option<own::PageTurn>)> = page.shapes.iter().map(|s| (&**s, Some(own::PageTurn::NONE))).collect();
    while let Some((shape, above)) = stack.pop() {
        *steps = steps.saturating_add(1);
        if *steps > room {
            break;
        }
        if shape.children.is_empty() {
            continue;
        }
        let turn = above.and_then(|turn| turn.then(&shape.sheet));
        stack.extend(shape.children.iter().map(|c| (&**c, turn)));
        if turn.is_none_or(own::PageTurn::is_upright) {
            continue;
        }
        let figure = figures.get(&(page.id, shape.id)).map(|f| &**f);
        if !face_of(shape, figure).is_some_and(|face| face.words) {
            continue;
        }
        let Some(words) = words_of(shape, figure) else { continue };
        let sheet = &words.sheet;
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
        let whole = [("TxtWidth", "Width", 1.0), ("TxtHeight", "Height", 1.0), ("TxtPinX", "Width", 0.5), ("TxtPinY", "Height", 0.5)]
            .into_iter()
            .all(|(name, axis, share)| number(name).is_none_or(|v| number(axis).is_some_and(|a| (v - a * share).abs() <= 1e-9)));
        if whole || super::geometry::face_text_area(sheet).is_some() {
            out.insert(shape.id);
        }
    }
    out
}

/// The connectors glued to `group` among `list` (`(group, connector)`, sorted: [`crate::write::changes::compare::PageDiff::glued_to_groups`]): the first [`crate::write::MOST_GLUED_NAMED`] of
/// them, and how many there are.
pub(crate) fn glued_to(list: &[(u32, u32)], group: u32) -> (Vec<u32>, usize) {
    let (from, to) = (list.partition_point(|(g, _)| *g < group), list.partition_point(|(g, _)| *g <= group));
    let found = list.get(from..to).unwrap_or_default();
    (found.iter().take(crate::write::MOST_GLUED_NAMED).map(|(_, connector)| *connector).collect(), found.len())
}

/// How near two numbers of the frame `(w, h)` and of the box `(x0, y0, x1, y1)` of its members are one, [`tolerance`] of the largest length either has, and never when that length is not finite.
fn near_in(a: f64, b: f64, (w, h): (f64, f64), (x0, y0, x1, y1): Box4) -> bool {
    let largest = w.abs().max(h.abs()).max((x1 - x0).abs()).max((y1 - y0).abs());
    largest.is_finite() && (a - b).abs() <= tolerance(largest)
}

/// Whether a frame of the size `(w, h)` is the box `(x0, y0, x1, y1)` that its members take up in its own frame, whose origin is the box's lower-left corner, **wherever its local pin is**: the frame is
/// then where another program draws the group, and where its connectors end on it.
fn is_members_box(size: (f64, f64), b: Box4) -> bool {
    let (x0, y0, x1, y1) = b;
    near_in(x0, 0.0, size, b) && near_in(y0, 0.0, size, b) && near_in(x1, size.0, size, b) && near_in(y1, size.1, size, b)
}

/// Whether the frame cells of a group whose sheet is `sheet` are what the reader rebuilds from the box `(x0, y0, x1, y1)` its members take up in its own frame, whose
/// origin is the box's lower-left corner: the box of the members runs from the origin to the group's size `(w, h)`, and the pin is at its middle, **at [`tolerance`]**.
/// A group that is not the box is one whose frame a `draw:g` cannot keep.
pub(crate) fn frame_is_box(sheet: &diacraft_doc::Sheet, (w, h): (f64, f64), b: Box4) -> bool {
    // The pin at the box's middle, which the pin cells say: the local pin is half the size, and the frame's cells are the box's.
    let local = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
    let pin_at_the_middle =
        local("LocPinX").is_some_and(|v| near_in(v, w / 2.0, (w, h), b)) && local("LocPinY").is_some_and(|v| near_in(v, h / 2.0, (w, h), b));
    is_members_box((w, h), b) && pin_at_the_middle
}

/// Whether a new group's frame is what the reader rebuilds from the markup the group is written as (see the module's words): `Ok(true)` when it is the box of its
/// members, with its pin at the box's middle, **at [`tolerance`]**; `Ok(false)` when it is not, which is written as its members all the same and said in a note
/// And the reason in words when the group cannot be written at all. `inside` is what the members take up in the group's frame ([`spans_inside`]).
pub(crate) fn check_frame(group: &NewShape, inside: Span) -> Result<bool, WriteError> {
    // A picture that holds members is no group: its picture would be left out of a `draw:g`. It was refused by its frame, which is nothing like its members' box (and was
    // saved with its picture told as left out when the frame happened to be); a frame that is not the box is no refusal now, so it is refused here.
    if super::shapes::is_new_picture(&group.shape) {
        return Err(WriteError::Unsupported(WORDS_PICTURE_GROUP));
    }
    // A one-dimensional shape that holds members is no group either: its ends are what a line or a connector is, and a `draw:g` has none; the reader gives back a group
    // with a frame, whose moves and ends the session's shape does not follow, and a second save of it is refused.
    if group.shape.sheet.cell("BeginX").is_some() {
        return Err(WriteError::Unsupported(WORDS_LINE_GROUP));
    }
    let sheet = &*group.shape.sheet;
    let pose = own::pose_2d(sheet, &group.outer).ok_or(WriteError::Unsupported("a new group whose frame is not numbers"))?;
    // Its words are written in its face, on its frame: a frame of no size has no place for them.
    let (w, h) = pose.size;
    if holds_text(&group.shape) && !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return Err(WriteError::Unsupported(WORDS_GROUP_TEXT_NO_FACE));
    }
    match inside {
        Span::Box(b) => Ok(frame_is_box(sheet, pose.size, b)),
        Span::Unreadable => Err(WriteError::Unsupported("a new group with a member whose frame is not numbers")),
        Span::Empty => Err(WriteError::Unsupported("a new group with no members")),
    }
}

/// The text of [`ATTR_SIDES`] for `sides`: the ids, each in decimal, separated by a space.
pub(crate) fn sides_text(sides: [u32; 4]) -> String {
    format!("{} {} {} {}", sides[0], sides[1], sides[2], sides[3])
}

/// The ids a [`ATTR_SIDES`] value says: four numbers below 4, each once (a permutation of the four sides); nothing else reads.
pub(crate) fn parse_sides(text: &str) -> Option<[u32; 4]> {
    let mut out = [0u32; 4];
    let mut seen = [false; 4];
    let mut words = text.split_ascii_whitespace();
    for slot in &mut out {
        let id: u32 = words.next()?.parse().ok()?;
        let taken = seen.get_mut(usize::try_from(id).ok()?)?;
        if std::mem::replace(taken, true) {
            return None;
        }
        *slot = id;
    }
    words.next().is_none().then_some(out)
}

/// The three words of a `turn` attribute: a finite turn of at most [`MOST_TURN`] radians, then the two flips as exactly `0` or `1`, and nothing more.
fn parse_turn(text: &str) -> Option<own::PageTurn> {
    let mut words = text.split_ascii_whitespace();
    let angle: f64 = words.next()?.parse().ok().filter(|a: &f64| a.is_finite() && a.abs() <= MOST_TURN)?;
    let mut flip = || match words.next()? {
        "0" => Some(1.0),
        "1" => Some(-1.0),
        _ => None,
    };
    let flips = (flip()?, flip()?);
    words.next().is_none().then_some(own::PageTurn { angle: own::wrap_turn(angle), flips })
}

/// Four numbers separated by white space, each finite and within [`MOST_FRAME_NUMBER`], and nothing more.
fn four_numbers(text: &str) -> Option<[f64; 4]> {
    let mut out = [0.0; 4];
    let mut words = text.split_ascii_whitespace();
    for slot in &mut out {
        let v: f64 = words.next()?.parse().ok()?;
        if !v.is_finite() || v.abs() > MOST_FRAME_NUMBER {
            return None;
        }
        *slot = v;
    }
    words.next().is_none().then_some(out)
}

/// Whether two values of the attribute `key` of a group's entry say the same: the same text, or, for the two attributes of a kept frame, four numbers each that are the same within
/// [`SAME_FRAME_NUMBER`] (the box of the members of a group read again is a few roundings from the session's, and that is no change of the group), or, for a turn, the turn within
/// [`SAME_TURN`] radian and the same flips.
pub(crate) fn same_entry_value(key: &str, a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    if key == ATTR_TURN {
        return matches!((parse_turn(a), parse_turn(b)), (Some(p), Some(q)) if p.flips == q.flips && own::wrap_turn(p.angle - q.angle).abs() <= SAME_TURN);
    }
    if key != ATTR_MEMBERS_BOX && key != ATTR_FRAME {
        return false;
    }
    match (four_numbers(a), four_numbers(b)) {
        (Some(p), Some(q)) => p.iter().zip(q.iter()).all(|(x, y)| (x - y).abs() <= SAME_FRAME_NUMBER * (1.0 + x.abs().max(y.abs()))),
        _ => false,
    }
}

/// Whether two lists of attributes of a group's entry say the same: the same names in the same order, each value the same by [`same_entry_value`].
pub(crate) fn same_entry_attrs(a: &[(String, String)], b: &[(String, String)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|((ka, va), (kb, vb))| ka == kb && same_entry_value(ka, va, vb))
}

/// **The groups of `page` whose frame is not the box of their members** ([`frame_is_box`], at [`tolerance`]) **and whose frame the document keeps**:
/// a two-dimensional group whose frame and whose members' frames are numbers. **A group that is turned or flipped on the page is kept whatever its frame is** (its turn is in
/// its entry). An upright, unflipped one is kept while its frame is not the box. **Every such group keeps its frame**, whether a connector is glued to it
/// (its connection points read back on the kept frame, and another program ends the connector on the box of the members, as it does for a UML classifier's local pin at its bottom left corner)
/// and whatever its name: one whose name is not its own is keyed by its place (`nth`, `ext::docfile`). The box is the leaves' (a member group counts by its own members, carried by its own
/// place), as [`spans_inside`] finds it for new groups and the reader rebuilds it. One walk of the page, **a step for each shape, counted in `steps`**; none for a page whose top level holds no group.
/// **The walk stops once `steps` is past `room`** and finds nothing: the caller's charge of the steps then says it was over.
pub(crate) fn frames_off_box<'a>(page: &'a diacraft_doc::Page, steps: &mut u64, room: u64) -> Vec<FrameOff<'a>> {
    if page.shapes.iter().all(|s| s.children.is_empty()) {
        return Vec::new();
    }
    // The page's shapes in pre-order, each with the place of its group (a member comes after its group) and its turn and flips on the page.
    let mut nodes: Vec<(&Shape, Option<usize>, Option<own::PageTurn>)> = Vec::new();
    let mut stack: Vec<(&Shape, Option<usize>)> = page.shapes.iter().rev().map(|s| (&**s, None)).collect();
    while let Some((shape, parent)) = stack.pop() {
        *steps = steps.saturating_add(1);
        if *steps > room {
            return Vec::new();
        }
        let at = nodes.len();
        let above = parent.map_or(Some(own::PageTurn::NONE), |p| nodes.get(p).and_then(|(_, _, turn)| *turn));
        nodes.push((shape, parent, above.and_then(|turn| turn.then(&shape.sheet))));
        stack.extend(shape.children.iter().rev().map(|c| (&**c, Some(at))));
    }
    // What the members of each group take up in its frame, to the leaves: last to first, so a group's members are done before it.
    let mut inside = vec![Span::Empty; nodes.len()];
    for (i, (shape, parent, _)) in nodes.iter().enumerate().rev() {
        let Some(parent) = *parent else { continue };
        let span = if shape.children.is_empty() {
            extent(shape).map_or(Span::Unreadable, Span::Box)
        } else {
            inside.get(i).copied().unwrap_or(Span::Empty).carried(own::local_to_parent(&shape.sheet))
        };
        if let Some(slot) = inside.get_mut(parent) {
            *slot = slot.join(span);
        }
    }
    let mut out = Vec::new();
    for (i, (shape, _, turn)) in nodes.iter().enumerate() {
        if shape.children.is_empty() || shape.sheet.cell("BeginX").is_some() {
            continue;
        }
        let Some(Span::Box(b)) = inside.get(i).copied() else { continue };
        let Some(turn) = *turn else { continue };
        let turned = !turn.is_upright();
        let Some(pose) = own::pose_2d(&shape.sheet, &Affine::IDENTITY) else { continue };
        if !turned && frame_is_box(&shape.sheet, pose.size, b) {
            continue;
        }
        let number = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
        let (Some(lx), Some(ly)) = (number("LocPinX"), number("LocPinY")) else { continue };
        let frame = KeptFrame { members: b, size: pose.size, pin: (lx, ly), turn: turned.then_some(turn) };
        // A frame the entry could not say, or the reader would not read back, is none to keep.
        let said = frame.attrs();
        let of = |key: &str| said.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str());
        if KeptFrame::parse(of(ATTR_MEMBERS_BOX).unwrap_or_default(), of(ATTR_FRAME).unwrap_or_default(), of(ATTR_TURN)).is_none() {
            continue;
        }
        out.push(FrameOff { shape, frame });
    }
    out
}

/// The frames of the groups of `page` that the file keeps, by the group's `ID` ([`frames_off_box`]): the save says nothing of such a frame, which is read back as the session has it.
pub(crate) fn kept_frames(page: &diacraft_doc::Page, steps: &mut u64) -> std::collections::HashMap<u32, KeptFrame> {
    frames_off_box(page, steps, u64::MAX).into_iter().map(|f| (f.shape.id, f.frame)).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/groups/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/write/elements/groups/kani_proofs.rs"]
mod kani_proofs;
