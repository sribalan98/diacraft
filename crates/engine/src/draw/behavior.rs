//! The Behavior dialog's Placement tab as cells: how a shape is laid out and routed round (`shape.behavior`, `shape.set_behavior`).
//!
//! Each box is a cell:
//! the placement behavior is `ObjType` 0, 1 or 4, and Do not move during placement is flag 1 of `ShapeFixedCode`, each with the
//! other flags kept; then `ShapePermeablePlace`, `ShapePlowCode`, `ShapePermeableX` and `ShapePermeableY`. The tab's box "Do not allow other shapes
//! to move this shape away on drop" has no word here, and its cell is kept.
//!
//! A cell that reads what is asked is not written, a cell is written locally, and a call that writes nothing is no undo step. Setting a behavior
//! routes nothing (`docs/commands/connectors.md`, "What a route goes round"). Only a two-dimensional shape has
//! these choices: a connector, a line or a guide is refused in words.

pub mod double_click;

pub mod controls;

pub mod actions;

pub(super) mod behavior_tab;
mod placement;
mod plow;

pub use placement::Placement;
pub use plow::Plow;

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, ShapeRef, ShapeType, SheetRef, Value};

use self::behavior_tab::Field;
use super::obstacle::{self, HiddenLayers, NEITHER, PLACEABLE, ROUTABLE, flags_of, read_candidate};
use super::read::Reader;
use super::{Problem, scan, write_cells};

/// `ShapeFixedCode` flag 1: layout leaves the shape where it is.
const DO_NOT_MOVE: u8 = 1;

/// What a shape holds of the Placement tab's boxes, and whether a route goes round it now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Behavior {
    pub id: u32,
    pub placement: Placement,
    /// The flags of the effective `ObjType`.
    pub obj_type: u8,
    pub route_through_x: bool,
    pub route_through_y: bool,
    /// `ShapeFixedCode` flag 1.
    pub do_not_move: bool,
    /// `ShapePermeablePlace`.
    pub allow_on_top: bool,
    pub plow: Plow,
    /// Why a route does not go round the shape, or `None` when it is an obstacle now (a connector is glued to a shape that decides, and the layers, are counted).
    pub why_not: Option<&'static str>,
    /// What the shape reads of the Behavior tab's boxes (`draw/behavior/behavior_tab.rs`).
    pub tab: behavior_tab::Values,
    /// The boxes of the Behavior tab that fit the shape: the others are greyed.
    pub fits: Vec<Field>,
}

/// What a call changes: each field that is set (`None` leaves the cell).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BehaviorChange {
    pub placement: Option<Placement>,
    pub route_through_x: Option<bool>,
    pub route_through_y: Option<bool>,
    pub do_not_move: Option<bool>,
    pub allow_on_top: Option<bool>,
    pub plow: Option<Plow>,
    /// The Behavior tab's boxes (`draw/behavior/behavior_tab.rs`).
    pub tab: behavior_tab::Change,
}

/// A cell and the number a write gives it.
type Write = (SheetRef, CellAddr, CellEdit);

impl BehaviorChange {
    /// Whether nothing is asked.
    pub fn is_empty(&self) -> bool {
        *self == BehaviorChange::default()
    }

    /// Whether any of the Placement tab's boxes is asked, which only a two-dimensional shape has.
    fn asks_placement(&self) -> bool {
        *self != BehaviorChange { tab: self.tab, ..BehaviorChange::default() }
    }
}

/// The Placement tab's values for the shapes `ids` of page `page`, in the order asked (each once), with whether each is an obstacle now. A shape that is not on the page is an error.
pub(crate) fn shape_behavior(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<Behavior>, Problem> {
    let wanted = scan::distinct(ids);
    let (_, found) = scan::named(doc, page, &wanted)?;
    let at: std::collections::HashMap<u32, ShapeRef> = found.into_iter().collect();
    let reader = Reader::new(doc);
    let glued = obstacle::glued_to(doc, page);
    let layers = HiddenLayers::of(doc, Owner::Page(page));
    Ok(wanted.iter().filter_map(|id| at.get(id).map(|at| describe(&reader, at, *id, &glued, &layers))).collect())
}

fn describe(reader: &Reader<'_>, at: &ShapeRef, id: u32, glued: &std::collections::HashSet<u32>, layers: &HiddenLayers) -> Behavior {
    let sheet = SheetRef::Shape(at.clone());
    let flags = flags_of(reader.number(&sheet, "ObjType"));
    let flag = |name: &str| reader.number(&sheet, name) != 0.0;
    let why_not = match read_candidate(reader, at, layers) {
        Err(why) => Some(why.words()),
        Ok(facts) => facts.check(glued.contains(&id)).err().map(obstacle::NotObstacle::words),
    };
    Behavior {
        id,
        placement: Placement::of_flags(flags),
        obj_type: flags,
        route_through_x: flag("ShapePermeableX"),
        route_through_y: flag("ShapePermeableY"),
        do_not_move: flags_of(reader.number(&sheet, "ShapeFixedCode")) & DO_NOT_MOVE != 0,
        allow_on_top: flag("ShapePermeablePlace"),
        plow: Plow::from_code(reader.number(&sheet, "ShapePlowCode")),
        why_not,
        tab: behavior_tab::read(reader, at),
        fits: {
            let kind = behavior_tab::kind_of(reader, at);
            Field::ALL.into_iter().filter(|field| field.fits(kind)).collect()
        },
    }
}

fn number_write(sheet: &SheetRef, name: &str, value: u8) -> Write {
    (sheet.clone(), CellAddr::direct(name), CellEdit::Value(Value::from_text(&value.to_string())))
}

/// The `ObjType` flags `held` with the placement `placement` says: the flags 1, 2 and 4 are what the choice writes (0, 1 or 4), and **every other flag is kept**, a group's 8 among them
/// (values add up).
const fn with_placement(held: u8, placement: Placement) -> u8 {
    (held & !(PLACEABLE | ROUTABLE | NEITHER)) | placement.flags()
}

/// The flags `held` with `flag` set or cleared, the others kept (`ShapeFixedCode` holds flags that are not one box's).
const fn with_flag(held: u8, flag: u8, on: bool) -> u8 {
    if on { held | flag } else { held & !flag }
}

/// The writes that bring the cells of one shape to what `change` asks, leaving out each that reads it already.
fn plan(reader: &Reader<'_>, sheet: &SheetRef, change: &BehaviorChange, writes: &mut Vec<Write>) {
    if let Some(placement) = change.placement {
        let held = flags_of(reader.number(sheet, "ObjType"));
        let next = with_placement(held, placement);
        if next != held {
            writes.push(number_write(sheet, "ObjType", next));
        }
    }
    for (name, wanted) in
        [("ShapePermeableX", change.route_through_x), ("ShapePermeableY", change.route_through_y), ("ShapePermeablePlace", change.allow_on_top)]
    {
        if let Some(on) = wanted
            && (reader.number(sheet, name) != 0.0) != on
        {
            writes.push(number_write(sheet, name, u8::from(on)));
        }
    }
    if let Some(on) = change.do_not_move {
        let held = flags_of(reader.number(sheet, "ShapeFixedCode"));
        let next = with_flag(held, DO_NOT_MOVE, on);
        if next != held {
            writes.push(number_write(sheet, "ShapeFixedCode", next));
        }
    }
    if let Some(plow) = change.plow
        && Plow::from_code(reader.number(sheet, "ShapePlowCode")) != plow
    {
        writes.push(number_write(sheet, "ShapePlowCode", plow.code()));
    }
}

/// Why shape `id` has no placement behavior, if it has none: a connector or a line, or a guide.
fn refusal(doc: &Document, reader: &Reader<'_>, id: u32, at: &ShapeRef) -> Option<Problem> {
    if doc.shape(at).is_some_and(|shape| shape.kind == ShapeType::Guide) {
        return Some(Problem::bad(format!("shape {id} is a guide: it is an aid and no shape a route goes round")));
    }
    reader.is_one_d(&SheetRef::Shape(at.clone())).then(|| {
        Problem::bad(format!(
            "shape {id} is a connector or a line: it has no placement behavior (connector.reroute and connector.style set how it is routed)"
        ))
    })
}

/// Why a box of the Behavior tab cannot be asked of the shape `id`, if one cannot: a box that does not fit it, or it is a guide.
fn tab_refusal(reader: &Reader<'_>, id: u32, at: &ShapeRef, change: &BehaviorChange) -> Option<Problem> {
    let kind = behavior_tab::kind_of(reader, at);
    change.tab.fields().find(|field| !field.fits(kind)).map(|field| behavior_tab::refuse(id, kind, field))
}

/// Sets the Placement tab's boxes of the shapes `ids` of page `page`, written locally, each only where it differs from what the shape reads, and routes nothing.
/// → how many shapes were written. A shape that is not on the page, a connector, a line or a guide is an error and nothing changes (all or nothing).
pub fn set_behavior(doc: &mut Document, page: u32, ids: &[u32], change: &BehaviorChange) -> Result<usize, Problem> {
    let (_, found) = scan::named(doc, page, ids)?;
    let mut writes: Vec<Write> = Vec::new();
    let mut written = 0usize;
    {
        let reader = Reader::new(doc);
        for (id, at) in &found {
            if let Some(problem) = tab_refusal(&reader, *id, at, change) {
                return Err(problem);
            }
            if change.asks_placement()
                && let Some(problem) = refusal(doc, &reader, *id, at)
            {
                return Err(problem);
            }
            let before = writes.len();
            plan(&reader, &SheetRef::Shape(at.clone()), change, &mut writes);
            behavior_tab::plan(&reader, at, &change.tab, &mut writes);
            written += usize::from(writes.len() > before);
        }
    }
    if !writes.is_empty() {
        write_cells(doc, writes)?;
    }
    Ok(written)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/behavior/tests.rs"]
mod tests;
