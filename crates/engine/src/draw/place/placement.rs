//! Size & Position: the pin of a shape, giving several shapes one size, and reading where a shape is for the window's fields
//! (`docs/commands/shapes.md` "Size and position").
//!
//! * [`pin_shapes`] puts the pin at one of the nine places of the shape's own box, or at a point of its own frame, **and the shape stays where it is
//!   on the page**. A place is written as a formula
//!   of the size, the form makes the cell with, and a point as a value. A line has no pin of its own and is refused. No route is
//!   made again and Auto Size is not asked (`settle_kept`).
//! * [`size_shapes`] writes `Width` and `Height` and nothing else, so each shape keeps its pin, along its own axes as
//!   has them; a group is sized as one shape with the stretch gives it.
//! * [`placements`] reads what the fields show. Lengths are in the page's drawing units; the command turns them into paper inches.

use std::collections::{HashMap, HashSet};

use diacraft_calc::Changes;
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, ShapeRef, SheetRef, Value};

use crate::draw::arrange::{SAME_PLACE, tidy_angle};
use crate::draw::layers::refuse_locked_member;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scale::{MAX_SCALED_MEMBERS, scale_members_of};
use crate::draw::scan;
use crate::draw::settle::{settle, settle_kept};
use crate::draw::{Problem, checked, write_cells, write_length};
use crate::stencil::number_text;

/// The most characters of a shape's name an answer holds: a file's name is as long as the file allows, and 4,096 of them are one answer.
pub(crate) const MAX_NAME_CHARS: usize = 256;

/// One of the nine places of a shape's box, in the shape's own frame (y up, so the top is at `Height`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    TopLeft,
    TopCenter,
    TopRight,
    MiddleLeft,
    Center,
    MiddleRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

/// Where the pin goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PinAt {
    /// One of the nine places, held as a formula of the size.
    Place(Place),
    /// A point of the shape's own frame, in the page's drawing units from the corner at (0, 0), held as a value.
    Local(P),
}

/// Gives each shape named the width `width` and the height `height`, whichever of them is given, along the shape's own axes, each shape keeping its
/// pin, in the page's drawing units. → how many shapes changed: a shape that has the size already is not counted and not written.
/// What [`size_shapes`] did: how many shapes changed, and the shapes a size lock changed or passed over.
#[derive(Debug, Default)]
pub(crate) struct SizedShapes {
    pub sized: usize,
    pub held: Vec<crate::draw::protect::Passed>,
}

/// A group that [`size_shapes`] changes the size of: where it is, and the size its members are carried from and to.
struct SizedGroup {
    id: u32,
    at: ShapeRef,
    old: (f64, f64),
    new: (f64, f64),
}

/// The size writes of the shapes named, the groups that carry their members, and the shapes the locks hold or pass over.
struct SizePlan {
    plan: Vec<(SheetRef, &'static str, f64)>,
    sized: Vec<u32>,
    groups: Vec<SizedGroup>,
    held: Vec<crate::draw::protect::Passed>,
}

// ---- reading -------------------------------------------------------------------------------------------------------------------------

/// What an end of a line is glued to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glue {
    /// The shape.
    pub id: u32,
    /// Its connection point, counted from 0, or `None` for an end glued to the whole of the shape.
    pub point: Option<u32>,
}

/// An end of a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineEnd {
    /// Where it is on the page.
    pub at: P,
    pub glued: Option<Glue>,
}

/// A line or a connector: the shape has all four of `BeginX`, `BeginY`, `EndX` and `EndY`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineFacts {
    pub begin: LineEnd,
    pub end: LineEnd,
    /// The distance between the ends.
    pub length: f64,
}

/// Where a shape is, for the Size & Position window, in the page's drawing units.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapePlacement {
    pub id: u32,
    /// The shape's name (`Name`, else `NameU`), and `Sheet.<id>` for a shape with none, as `NAME()` answers; at most
    /// `MAX_NAME_CHARS` characters.
    pub name: String,
    /// Whether the shape is a line or a connector.
    pub one_d: bool,
    /// Whether the shape holds members.
    pub group: bool,
    /// The pin on the page.
    pub pin: P,
    /// The pin in the shape's own frame (`LocPinX`, `LocPinY`).
    pub local_pin: P,
    /// Which of the nine places the local pin is, `None` for any other point (and for a line, which has no pin of its own).
    pub place: Option<Place>,
    pub width: f64,
    pub height: f64,
    /// The angle in degrees from 0 up to 360, counterclockwise: the cell `Angle` for a shape, and for a line the way it points from its begin to its
    /// end (the cell `Angle` when the ends are one point).
    pub angle: f64,
    pub flip_x: bool,
    pub flip_y: bool,
    pub line: Option<LineFacts>,
}

impl Place {
    /// The nine places, top row first and each row left to right.
    pub const ALL: [Place; 9] = [
        Place::TopLeft,
        Place::TopCenter,
        Place::TopRight,
        Place::MiddleLeft,
        Place::Center,
        Place::MiddleRight,
        Place::BottomLeft,
        Place::BottomCenter,
        Place::BottomRight,
    ];

    /// The name a command takes and answers with.
    pub fn name(self) -> &'static str {
        match self {
            Place::TopLeft => "top-left",
            Place::TopCenter => "top-center",
            Place::TopRight => "top-right",
            Place::MiddleLeft => "middle-left",
            Place::Center => "center",
            Place::MiddleRight => "middle-right",
            Place::BottomLeft => "bottom-left",
            Place::BottomCenter => "bottom-center",
            Place::BottomRight => "bottom-right",
        }
    }

    /// The place a name stands for: [`Place::name`] in any case, with `_` or a space for the hyphen, `centre` for `center`, and `middle-center` for
    /// the middle.
    pub(crate) fn parse(text: &str) -> Option<Place> {
        // No place is named in more than this many bytes: a hostile name is not copied.
        if text.len() > 32 {
            return None;
        }
        let name: String = text.trim().chars().map(|c| if matches!(c, '_' | ' ') { '-' } else { c.to_ascii_lowercase() }).collect();
        let name = name.replace("centre", "center");
        if name == "middle-center" {
            return Some(Place::Center);
        }
        Place::ALL.into_iter().find(|p| p.name() == name)
    }

    /// How far along the box the place is, as fractions of the width and of the height: 0, a half or 1.
    fn fractions(self) -> (f64, f64) {
        match self {
            Place::TopLeft => (0.0, 1.0),
            Place::TopCenter => (0.5, 1.0),
            Place::TopRight => (1.0, 1.0),
            Place::MiddleLeft => (0.0, 0.5),
            Place::Center => (0.5, 0.5),
            Place::MiddleRight => (1.0, 0.5),
            Place::BottomLeft => (0.0, 0.0),
            Place::BottomCenter => (0.5, 0.0),
            Place::BottomRight => (1.0, 0.0),
        }
    }
}

/// A length cell with a value, and the formula that gives it when there is one.
fn length_cell(formula: Option<&str>, value: f64) -> Cell {
    let text = Value::from_text(&number_text(value + 0.0));
    match formula {
        Some(formula) => Cell::with_formula(formula, Some(text)).with_unit("IN"),
        None => Cell::constant(text).with_unit("IN"),
    }
}

/// Puts the pin of each shape named at `at`, the shapes staying where they are on the page. → how many shapes changed: a shape whose
/// pin is at the place already is not counted and not written, and when none changes the document is not touched.
///
/// The shapes are found with one walk of the page, whatever their number.
pub(crate) fn pin_shapes(doc: &mut Document, page: u32, ids: &[u32], at: PinAt) -> Result<usize, Problem> {
    if let PinAt::Local((x, y)) = at {
        checked("x", x)?;
        checked("y", y)?;
    }
    let (_, found) = scan::named(doc, page, ids)?;
    let mut cells: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    let mut pins: Vec<(SheetRef, &'static str, f64)> = Vec::new();
    let mut changed = 0_usize;
    {
        let reader = Reader::new(doc);
        for (id, shape) in &found {
            let sheet = SheetRef::Shape(shape.clone());
            if reader.is_one_d(&sheet) {
                return Err(Problem::failed(format!("shape {id} is a line or a connector: its pin is where its ends put it")));
            }
            let pose = reader.pose(&sheet);
            let (width, height) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
            let (want, formulas) = match at {
                PinAt::Place(place) => {
                    let (fx, fy) = place.fractions();
                    ((width * fx, height * fy), Some((format!("Width*{}", number_text(fx)), format!("Height*{}", number_text(fy)))))
                }
                PinAt::Local(point) => (point, None),
            };
            let (moves_x, moves_y) = ((want.0 - pose.loc.0).abs() > SAME_PLACE, (want.1 - pose.loc.1).abs() > SAME_PLACE);
            if !moves_x && !moves_y {
                continue;
            }
            changed = changed.saturating_add(1);
            // The change of the local pin, and the same change as it is in the shape's parent (turned and flipped): the pin moves by that.
            let by = (if moves_x { want.0 - pose.loc.0 } else { 0.0 }, if moves_y { want.1 - pose.loc.1 } else { 0.0 });
            let carried = pose.up_vector(by);
            if moves_x {
                let formula = formulas.as_ref().map(|f| f.0.as_str());
                cells.push((sheet.clone(), CellAddr::direct("LocPinX"), CellEdit::Cell(length_cell(formula, want.0))));
            }
            if moves_y {
                let formula = formulas.as_ref().map(|f| f.1.as_str());
                cells.push((sheet.clone(), CellAddr::direct("LocPinY"), CellEdit::Cell(length_cell(formula, want.1))));
            }
            for (name, was, by) in [("PinX", pose.pin.0, carried.0), ("PinY", pose.pin.1, carried.1)] {
                if by.abs() > SAME_PLACE {
                    pins.push((sheet.clone(), name, was + by));
                }
            }
        }
    }
    if changed == 0 {
        return Ok(0);
    }
    let mut changes = Changes::default();
    for (sheet, addr, _) in &cells {
        changes.cells.push((sheet.clone(), addr.clone()));
    }
    for (sheet, name, _) in &pins {
        changes.cells.push((sheet.clone(), CellAddr::direct(name)));
    }
    write_cells(doc, cells)?;
    for (sheet, name, value) in pins {
        write_length(doc, &sheet, name, checked(name, value)?)?;
    }
    settle_kept(doc, page, &changes)?;
    Ok(changed)
}

/// The `ID`s that a `Connect` row of the page names as the shape glued to: the only shapes that can move a connector.
fn glued_to(doc: &Document, page: u32) -> HashSet<u32> {
    doc.page(page).map(|p| p.connects.iter().map(|c| c.to_sheet).collect()).unwrap_or_default()
}

/// A line or a connector among the shapes is refused and nothing changes. **A group is sized as one shape and its members follow**: their numbers go through the
/// stretch of the group's frame (`draw/place/scale.rs`), within the members one command carries (`MAX_SCALED_MEMBERS`).
///
/// The shapes are found with one walk of the page, whatever their number.
///
/// **The size locks** (`draw/protect.rs`): a shape's locked axis keeps its length, `LockAspect` alone sizes both axes by the factor of the one given (each shape
/// keeping its pin), and a shape a lock leaves nothing to change is passed over; the shapes a lock changed or passed over are listed, and when none is sized and some were passed
/// over the call is refused in words.
pub(crate) fn size_shapes(doc: &mut Document, page: u32, ids: &[u32], width: Option<f64>, height: Option<f64>) -> Result<SizedShapes, Problem> {
    if width.is_none() && height.is_none() {
        return Err(Problem::bad("give `width`, `height` or both"));
    }
    for (name, value) in [("width", width), ("height", height)] {
        if let Some(value) = value
            && checked(name, value)? <= 0.0
        {
            return Err(Problem::bad("`width` and `height` must be more than 0"));
        }
    }
    let before = doc.clone();
    let (_, found) = scan::named(doc, page, ids)?;
    let Some(SizePlan { plan, sized, groups, held }) = plan_sizes(doc, &found, width, height)? else {
        return Ok(SizedShapes::default());
    };
    apply_sizes(doc, page, plan, &groups)?;
    let member_lines = move_group_members(doc, &groups)?;
    settle_sized(doc, &before, page, &sized, &member_lines, held)
}

/// The groups that change size: where each is, and the size it goes from and to (its members follow).
fn plan_sizes(doc: &Document, found: &[(u32, ShapeRef)], width: Option<f64>, height: Option<f64>) -> Result<Option<SizePlan>, Problem> {
    let mut plan: Vec<(SheetRef, &'static str, f64)> = Vec::new();
    let mut sized: Vec<u32> = Vec::new();
    let mut groups: Vec<SizedGroup> = Vec::new();
    let mut held: Vec<crate::draw::protect::Passed> = Vec::new();
    {
        let reader = Reader::new(doc);
        for (id, shape) in found {
            let sheet = SheetRef::Shape(shape.clone());
            if reader.is_one_d(&sheet) {
                return Err(Problem::failed(format!("shape {id} is a line or a connector: it is sized by its ends")));
            }
            // In document order the members of a group follow it, so the last group that changes is the only one that can hold this shape: the group's size carries it, and a
            // size written here too would be carried a second time.
            if let Some(outer) = groups.last()
                && shape.path.len() > outer.at.path.len()
                && shape.path.starts_with(&outer.at.path)
            {
                return Err(Problem::failed(format!(
                    "shape {id} is in group {}, which is sized in the same command: its members follow the group, so name one of them or the group",
                    outer.id
                )));
            }
            let (old_width, old_height) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
            // The size locks make of the size asked for the size the shape takes, or pass it over.
            let locks = crate::draw::protect::SizeLocks::of(&reader, &sheet);
            let passed = |why| crate::draw::protect::Passed { id: *id, name: crate::draw::protect::name_of(doc, shape, *id), why };
            let (new_width, new_height) = match locks.size((old_width, old_height), (width, height)) {
                crate::draw::protect::Sizes::Refused | crate::draw::protect::Sizes::Kept => {
                    held.push(passed(crate::draw::protect::Why::Own(locks.named())));
                    continue;
                }
                crate::draw::protect::Sizes::To { width: w, height: h, held: changed } => {
                    if changed {
                        held.push(passed(crate::draw::protect::Why::Own(locks.named())));
                    }
                    (w, h)
                }
            };
            let planned = plan.len();
            for (name, wanted) in [("Width", new_width), ("Height", new_height)] {
                if (reader.number(&sheet, name) - wanted).abs() > SAME_PLACE {
                    plan.push((sheet.clone(), name, wanted));
                }
            }
            if plan.len() > planned {
                sized.push(*id);
                if doc.shape(shape).is_some_and(|s| !s.children.is_empty()) {
                    groups.push(SizedGroup { id: *id, at: shape.clone(), old: (old_width, old_height), new: (new_width, new_height) });
                }
            }
        }
    }
    if sized.is_empty() {
        if !held.is_empty() {
            return Err(crate::draw::protect::refusal(&held, "sized"));
        }
        return Ok(None);
    }
    Ok(Some(SizePlan { plan, sized, groups, held }))
}

/// A group's members follow its size: one on a locked layer is not sized through it.
fn apply_sizes(doc: &mut Document, page: u32, plan: Vec<(SheetRef, &'static str, f64)>, groups: &[SizedGroup]) -> Result<(), Problem> {
    if !groups.is_empty() {
        let named: Vec<u32> = groups.iter().map(|g| g.id).collect();
        refuse_locked_member(doc, page, &named, "resized")?;
    }
    for (sheet, name, value) in plan {
        write_length(doc, &sheet, name, value)?;
    }
    Ok(())
}

/// The members of each group that changed go with its frame: the numbers they hold are stretched, and the lines among them are routed again.
fn move_group_members(doc: &mut Document, groups: &[SizedGroup]) -> Result<Vec<u32>, Problem> {
    let mut left = MAX_SCALED_MEMBERS;
    let mut member_lines: Vec<u32> = Vec::new();
    for g in groups {
        scale_members_of(doc, &g.at, g.old, g.new, &mut left, &mut member_lines)?;
    }
    Ok(member_lines)
}

/// Only a shape that a connector is glued to can move one: the others are not handed to the routing, which looks each up from the top of the page.
fn settle_sized(
    doc: &mut Document,
    before: &Document,
    page: u32,
    sized: &[u32],
    member_lines: &[u32],
    held: Vec<crate::draw::protect::Passed>,
) -> Result<SizedShapes, Problem> {
    let glued = glued_to(doc, page);
    let touched: Vec<u32> = sized.iter().copied().filter(|id| glued.contains(id)).collect();
    settle(doc, before, page, &touched, member_lines)?;
    Ok(SizedShapes { sized: sized.len(), held })
}

/// The name a shape is shown by.
fn name_of(shape: &diacraft_doc::Shape) -> String {
    let named = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()));
    named.map_or_else(|| format!("Sheet.{}", shape.id), |name| name.chars().take(MAX_NAME_CHARS).collect())
}

/// An angle in radians as degrees from 0 up to 360, with the noise of the arithmetic taken off.
fn degrees_to_360(radians: f64) -> f64 {
    let d = tidy_angle(radians).to_degrees();
    let d = if d < 0.0 { d + 360.0 } else { d };
    let d = (d * 1.0e9).round() / 1.0e9;
    if d.is_finite() && (0.0..360.0).contains(&d) { d + 0.0 } else { 0.0 }
}

/// Which of the nine places a local pin is, for a box of this size.
fn place_of(local_pin: P, width: f64, height: f64) -> Option<Place> {
    // The cells hold nine places; a pin within a millionth of the place is at it.
    const NEAR: f64 = 1.0e-6;
    Place::ALL.into_iter().find(|p| {
        let (fx, fy) = p.fractions();
        (local_pin.0 - width * fx).abs() <= NEAR && (local_pin.1 - height * fy).abs() <= NEAR
    })
}

/// What the `Connect` rows of a page say each end of the lines in `wanted` is glued to: keyed by the line and whether the end is its end (and not its
/// begin). One pass over the rows, whatever the number of lines.
fn glue_of(doc: &Document, page: u32, wanted: &HashSet<u32>) -> HashMap<(u32, bool), Glue> {
    let mut out = HashMap::new();
    let Some(p) = doc.page(page) else { return out };
    for c in p.connects.iter().filter(|c| wanted.contains(&c.from_sheet)) {
        let is_end = match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => false,
            Some("EndX" | "EndY") => true,
            _ => continue,
        };
        let point = c.to_part.and_then(|part| part.checked_sub(crate::draw::connectors::TO_PART_BASE));
        out.entry((c.from_sheet, is_end)).or_insert(Glue { id: c.to_sheet, point });
    }
    out
}

/// Where the shapes named are, in the order they are named, each once. A shape that is not on the page is an error. The shapes and
/// their glue are found with one walk of the page and one pass over its `Connect` rows, whatever their number.
pub fn placements(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<ShapePlacement>, Problem> {
    let ids = scan::distinct(ids);
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found = scan::scan(doc, page, &wanted)?;
    let reader = Reader::new(doc);
    let glue = glue_of(doc, page, &wanted);
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let at = found.found.get(&id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
        let sheet = SheetRef::Shape(at.clone());
        let pose = reader.pose(&sheet);
        let (width, height) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
        let one_d = reader.is_one_d(&sheet);
        // A line's ends in its parent's frame, where the cells hold them.
        let ends = one_d.then(|| {
            let end = |x: &str, y: &str| (reader.number(&sheet, x), reader.number(&sheet, y));
            (end("BeginX", "BeginY"), end("EndX", "EndY"))
        });
        let line = ends.map(|(begin, finish)| LineFacts {
            begin: LineEnd { at: reader.parent_to_page(at, begin), glued: glue.get(&(id, false)).copied() },
            end: LineEnd { at: reader.parent_to_page(at, finish), glued: glue.get(&(id, true)).copied() },
            length: (finish.0 - begin.0).hypot(finish.1 - begin.1),
        });
        // A line's angle is the way it points, as `shape.rotate` reads it; a line with both ends at one point has none and keeps its cell.
        let angle = match ends {
            Some((begin, finish)) if (finish.0 - begin.0).hypot(finish.1 - begin.1) > SAME_PLACE => (finish.1 - begin.1).atan2(finish.0 - begin.0),
            _ => pose.angle,
        };
        let shape = doc.shape(at);
        out.push(ShapePlacement {
            id,
            name: shape.map_or_else(|| format!("Sheet.{id}"), |s| name_of(s)),
            one_d,
            group: shape.is_some_and(|s| !s.children.is_empty()),
            pin: reader.parent_to_page(at, pose.pin),
            local_pin: pose.loc,
            place: if one_d { None } else { place_of(pose.loc, width, height) },
            width,
            height,
            angle: degrees_to_360(angle),
            flip_x: pose.flip_x,
            flip_y: pose.flip_y,
            line,
        });
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/placement/tests.rs"]
mod tests;
