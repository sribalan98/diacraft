//! Remove Theme (`docs/commands/themes.md`): the Quick Styles menu item that takes the
//! theme off the shapes selected.
//!
//! On each shape named, and each shape inside it, that shows a theme with Allow Themes ticked, the eight cells of [`REMOVED_CELLS`] take a plain 0,
//! and nothing else is written: the shape's own `LineWeight` stays, as a file does not tell a weight a person set from one a drop wrote. A later
//! theme, variant, effects or connectors of the page takes the eight cells away again (`apply.rs`, [`holds_removed`]), and a colour set takes
//! [`RECOLOURED_CELLS`] alone.
//!
//! One edit, so one undo step ("Remove Theme", `undo_label.rs`); a call that writes nothing is no step. The shapes looked at are bounded by
//! [`MAX_THEMED_SHAPES`].

use std::collections::HashSet;
use std::ops::ControlFlow;

use diacraft_calc::{Budget, Since};
use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, MAX_SHAPE_DEPTH, Shape, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome,
};

use super::allow::{Reading, named_shapes};
use super::apply::{MAX_THEMED_SHAPES, recalculate_page, route_changed};
use super::custom::COLOUR_CELL;
use crate::draw::{Problem, find_named, layers};

/// The eight cells Remove Theme writes 0 in: what selects a theme for a shape, and the embellishment level.
pub(super) const REMOVED_CELLS: [&str; 8] = [
    "ColorSchemeIndex",
    "ConnectorSchemeIndex",
    "EffectSchemeIndex",
    "EmbellishmentIndex",
    "FontSchemeIndex",
    "ThemeIndex",
    "VariationColorIndex",
    "VariationStyleIndex",
];

/// The cell a colour set chosen after Remove Theme takes away: the colour scheme alone.
pub(super) const RECOLOURED_CELLS: [&str; 1] = [COLOUR_CELL];

/// What a call did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Removed {
    /// How many of the shapes named had a cell written or taken away, on themselves or on a shape inside them.
    pub changed: usize,
    /// The shapes named whose Allow Themes is cleared: they keep their theme.
    pub cleared: Vec<u32>,
    /// The shapes named with a cell that a guard kept as it was.
    pub kept: Vec<u32>,
}

/// A shape Remove Theme acts on, and the shape named that it is or is inside.
struct Target {
    named: u32,
    at: ShapeRef,
}

/// Whether the shape holds the cell itself as a plain 0.
fn holds_plain_zero(shape: &Shape, name: &str) -> bool {
    shape.sheet.cell(name).is_some_and(|c| c.formula == FormulaSlot::Absent && c.value.as_ref().and_then(Value::number) == Some(0.0))
}

/// Whether `shape` is as Remove Theme left it, or as a colour set chosen after that left it: a plain 0 in each of [`REMOVED_CELLS`] but `ColorSchemeIndex`, and in that one a plain 0 or no
/// cell. A later choice for the page takes cells away from such a shape (`apply.rs`).
pub(super) fn holds_removed(shape: &Shape) -> bool {
    REMOVED_CELLS.iter().all(|name| holds_plain_zero(shape, name) || (*name == COLOUR_CELL && shape.sheet.cell(name).is_none()))
}

/// The shapes among those named, and inside them, that show a theme and whose Allow Themes is ticked; and the named shapes whose Allow Themes is cleared.
fn find(doc: &Document, page: u32, shapes: &[(u32, ShapeRef)]) -> Result<(Vec<Target>, Vec<u32>), Problem> {
    let mut targets = Vec::new();
    let cleared = each_target(doc, page, shapes, |target| {
        targets.push(target);
        ControlFlow::Continue(())
    })?;
    Ok((targets, cleared))
}

/// Goes through the shapes named and the shapes inside them and hands `take` each that shows a theme and whose Allow Themes is ticked, until `take` breaks. → the named
/// shapes, of those gone through, whose Allow Themes is cleared.
fn each_target(doc: &Document, page: u32, shapes: &[(u32, ShapeRef)], mut take: impl FnMut(Target) -> ControlFlow<()>) -> Result<Vec<u32>, Problem> {
    let reading = Reading::new(doc, page)?;
    let mut cleared = Vec::new();
    // A shape named and a shape inside another that is named too is looked at once.
    let mut seen: HashSet<Vec<u32>> = HashSet::new();
    for (named, at) in shapes {
        if reading.is_locked(at) {
            cleared.push(*named);
            continue;
        }
        let mut work = vec![at.path.clone()];
        while let Some(path) = work.pop() {
            if !seen.insert(path.clone()) {
                continue;
            }
            if seen.len() > MAX_THEMED_SHAPES {
                return Err(Problem::failed(format!("a theme is removed from at most {MAX_THEMED_SHAPES} shapes at a time")));
            }
            let here = ShapeRef { owner: at.owner, path };
            let Some(shape) = doc.shape(&here).filter(|shape| !shape.del) else { continue };
            if here.path.len() < MAX_SHAPE_DEPTH {
                for k in 0..shape.children.len() {
                    let mut inside = here.path.clone();
                    inside.push(u32::try_from(k).unwrap_or(u32::MAX));
                    work.push(inside);
                }
            }
            if !reading.is_locked(&here) && reading.shows_a_theme(&here) && take(Target { named: *named, at: here }).is_break() {
                return Ok(cleared);
            }
        }
    }
    Ok(cleared)
}

/// Whether Remove Theme has something to do for the shapes `ids` of page `page`: one of them, or a shape inside one, shows a theme and its Allow Themes is ticked. Shapes the page does not
/// hold and a page that is not there have none.
pub fn can_remove_theme(doc: &Document, page: u32, ids: &[u32]) -> bool {
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let Ok(found) = find_named(doc, page, &wanted) else { return false };
    let present: Vec<(u32, ShapeRef)> = ids.iter().filter_map(|id| Some((*id, found.get(id)?.clone()))).collect();
    let mut any = false;
    let looked = each_target(doc, page, &present, |_| {
        any = true;
        ControlFlow::Break(())
    });
    looked.is_ok() && any
}

/// Takes the theme off the shapes `ids` of page `page`. A shape that is not on the page is an error and nothing changes.
pub fn remove_theme(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Removed, Problem> {
    let shapes = named_shapes(doc, page, ids)?;
    let (targets, cleared) = find(doc, page, &shapes)?;
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    let mut owners: Vec<u32> = Vec::new();
    // The shapes written, among them members of a group that is named.
    let mut written: Vec<u32> = Vec::new();
    for target in &targets {
        let Some(shape) = doc.shape(&target.at) else { continue };
        for name in REMOVED_CELLS {
            if holds_plain_zero(shape, name) {
                continue;
            }
            // A whole cell, so that no unit and no formula stays from what the shape held.
            let edit = CellEdit::Cell(Cell::constant(Value::from_text("0")));
            writes.push((SheetRef::Shape(target.at.clone()), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing }));
            owners.push(target.named);
            if written.last() != Some(&shape.id) {
                written.push(shape.id);
            }
        }
    }
    let mut out = Removed { cleared, ..Removed::default() };
    if writes.is_empty() {
        return Ok(out);
    }
    layers::refuse_locked(doc, page, &written)?;
    let before = Since::of(doc);
    let outcomes = doc.write_batch(writes)?;
    let mut changed: HashSet<u32> = HashSet::new();
    for (id, outcome) in owners.into_iter().zip(outcomes) {
        match outcome {
            WriteOutcome::Written => {
                changed.insert(id);
            }
            WriteOutcome::KeptGuarded | WriteOutcome::Skipped => {
                if !out.kept.contains(&id) {
                    out.kept.push(id);
                }
            }
        }
    }
    out.changed = changed.len();
    if out.changed > 0 {
        // The shapes draw with no theme now: what they draw is worked out again, and the connectors glued to a shape that changed size are routed again.
        recalculate_page(doc, &before, page)?;
        route_changed(doc, &before, &[page], &Budget::default())?;
    }
    Ok(out)
}
