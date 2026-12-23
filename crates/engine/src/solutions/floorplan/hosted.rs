//! Doors, windows, openings and wall fixtures held by a wall.
//!
//! **Which wall.** A shape dropped or moved onto a wall: its pin lies within the wall's length and within one thickness of its band, across. Of
//! several, the one whose band's middle is nearest the pin (`wall_under`). **What is written** (`place`), each cell a formula naming the wall by
//! `Sheet.<id>!`, with `A` the way of the wall's line (`ATAN2` of its ends), `D` the distance along it from its begin where the shape's pin goes (the
//! foot of the pin on the line, held so that an opening's width stays on the wall) and `C` how far across the line:
//! `PinX = BeginX + D*COS(A) - C*SIN(A)`, `PinY = BeginY + D*SIN(A) + C*COS(A)`. `C` is the middle of the band (`Height*0.5 - LocPinY`) for an
//! opening, and for a fixture the side of the band it was dropped on, out by half its own height. `Angle` is `A` (plus half a turn for a fixture on
//! the right-hand side), and an opening's `Height` is the wall's. The calculation of the edit works the values out, and the shape follows the wall
//! from then on. **When** (`moved`, `arrive`): after an edit that gave the shape a new pin, whatever command made it, and not while the pin's formulas
//! name a shape, which then carries it. **Letting go** (`let_go`): a shape moved where no wall is, or whose wall goes, keeps what its cells hold
//! (`remap::freeze_refs`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, FormulaSlot, Page, Shape, ShapeRef, Sheet, SheetRef};

use super::Kind;
use super::formula;
use super::kinds::on_page;
use super::walls::{Band, bands, digits};
use crate::draw::remap::freeze_refs;
use crate::draw::shapes::subtree_ids;
use crate::draw::{Problem, Reader, settle, shape_mut, sheet_refs, write_cells};

/// The cells of a held shape that name its wall.
pub(super) const HELD_CELLS: [&str; 8] = ["PinX", "PinY", "Angle", "Height", "BeginX", "BeginY", "EndX", "EndY"];

/// The cells that say where a door, a window, an opening or a wall fixture is.
pub(super) const PIN: [&str; 2] = ["PinX", "PinY"];

/// The doors, windows, openings and wall fixtures of `page` that the edit gave a new pin which no formula ties to a shape of the page:
/// the ones it dropped, pasted or moved, by whatever command. One whose two coordinates name a shape is carried by that shape.
pub(super) fn moved(after: &Document, before: &Document, page: u32, masters: &HashMap<u32, Kind>) -> Vec<(ShapeRef, u32, Kind)> {
    let (Some(now), Some(was)) = (after.page(page), before.page(page)) else { return Vec::new() };
    let here: HashSet<u32> = now.shapes.iter().map(|s| s.id).collect();
    let old: HashMap<u32, &Arc<Shape>> = was.shapes.iter().map(|s| (s.id, s)).collect();
    // Read when the first shape that was not on the old page's top level is met, and once.
    let mut anywhere: Option<HashSet<u32>> = None;
    on_page(after, page, masters)
        .into_iter()
        .filter(|(_, _, kind)| matches!(kind, Kind::Opening | Kind::Fixture))
        .filter(|(_, shape, _)| match old.get(&shape.id) {
            Some(old) => !Arc::ptr_eq(old, shape) && PIN.iter().any(|cell| rewritten(old.sheet.cell(cell), shape.sheet.cell(cell))),
            // One that was a member of a group kept its place on the page.
            None => !anywhere.get_or_insert_with(|| every_id(was)).contains(&shape.id),
        })
        .filter(|(_, shape, _)| !PIN.iter().all(|cell| names(&shape.sheet, cell).any(|id| here.contains(&id))))
        .map(|(at, shape, kind)| (at, shape.id, kind))
        .collect()
}

/// The `ID`s of every shape of a page, the members of groups among them.
fn every_id(page: &Page) -> HashSet<u32> {
    crate::tally::draw::old_page_walked();
    page.shapes.iter().flat_map(|shape| subtree_ids(shape)).collect()
}

/// Whether an edit gave a cell another content: another formula, or for a number another value. A formula's value changes when what it reads does,
/// which is no edit of the cell.
fn rewritten(was: Option<&Cell>, now: Option<&Cell>) -> bool {
    let (Some(was), Some(now)) = (was, now) else { return was.is_some() != now.is_some() };
    match (&was.formula, &now.formula) {
        (FormulaSlot::Local(was), FormulaSlot::Local(now)) => was.source != now.source,
        (FormulaSlot::Local(_), _) | (_, FormulaSlot::Local(_)) => true,
        _ => was.value != now.value,
    }
}

/// Each shape of `moved` sits in the wall under its pin, or lets go of the wall it was in. The walls are read once and what
/// the shapes are given is written at once, so that the page is worked out once whatever number of shapes the edit moved.
pub(super) fn arrive(doc: &mut Document, page: u32, moved: &[(ShapeRef, u32, Kind)], masters: &HashMap<u32, Kind>) -> Result<(), Problem> {
    if moved.is_empty() {
        return Ok(());
    }
    let walls = bands(doc, page, masters);
    let mut writes = Vec::new();
    let mut letting: Vec<(&ShapeRef, HashSet<u32>)> = Vec::new();
    let mut placed = Vec::new();
    {
        let reader = Reader::new(doc);
        for (at, id, kind) in moved {
            let Some(shape) = doc.shape(at) else { continue };
            let mut named = named_by(Some(&shape.sheet));
            let pin = reader.pose(&SheetRef::Shape(at.clone())).pin;
            if let Some((wall, (x, y))) = wall_under(&walls, pin, &named) {
                named.remove(&wall.id);
                writes.extend(held_in(doc, &reader, at, *kind, wall, x, left_of(wall, y)));
                placed.push(*id);
            }
            letting.push((at, named));
        }
    }
    let before = doc.clone();
    for (at, gone) in letting {
        let_go(doc, page, at, &gone)?;
    }
    if writes.is_empty() {
        return Ok(());
    }
    write_cells(doc, writes)?;
    settle(doc, &before, page, &placed, &[])
}

/// The wall of `walls` the pin `pin` of the page falls on, and the pin in its frame: one of those the shape's cells name before any other, so that a
/// copy laid over the shape it was made from stays with the copied wall.
fn wall_under<'a>(walls: &'a [Band], pin: (f64, f64), named: &HashSet<u32>) -> Option<(&'a Band, (f64, f64))> {
    walls
        .iter()
        .filter_map(|band| {
            let (x, y) = band.pose.down(pin);
            let inside = x >= 0.0 && x <= band.length && y >= -band.thickness && y <= 2.0 * band.thickness;
            inside.then_some((band, (x, y)))
        })
        .min_by(|a, b| {
            let off = |(band, (_, y)): &(&Band, (f64, f64))| (y - band.thickness / 2.0).abs();
            let other = |(band, _): &(&Band, (f64, f64))| !named.contains(&band.id);
            other(a).cmp(&other(b)).then_with(|| off(a).total_cmp(&off(b)))
        })
}

/// Whether a point `y` across the wall's frame is on the left-hand side of its way. One on the line itself is.
pub(super) fn left_of(wall: &Band, y: f64) -> bool {
    y + wall.slack() >= wall.thickness / 2.0
}

/// The cells that hold the shape at `at` in `wall`: its pin `along` the wall from its begin, and for a fixture on the side `left` says.
pub(super) fn held_in(
    doc: &Document,
    reader: &Reader<'_>,
    at: &ShapeRef,
    kind: Kind,
    wall: &Band,
    along: f64,
    left: bool,
) -> Vec<(SheetRef, CellAddr, CellEdit)> {
    let sheet = SheetRef::Shape(at.clone());
    let (width, height) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let w = format!("Sheet.{}!", wall.id);
    // The wall's line, its way and its ends, as the formulas read them.
    let wall_sheet = SheetRef::Shape(wall.at.clone());
    let number = |cell: &str| reader.number(&wall_sheet, cell);
    let (bx, by, ex, ey) = (number("BeginX"), number("BeginY"), number("EndX"), number("EndY"));
    let way = (ey - by).atan2(ex - bx);
    let a = format!("ATAN2({w}EndY-{w}BeginY,{w}EndX-{w}BeginX)");
    let half = if width.is_finite() && width > 0.0 { width / 2.0 } else { 0.0 };
    let along =
        if kind == Kind::Opening && wall.length >= 2.0 * half { along.clamp(half, wall.length - half) } else { along.clamp(0.0, wall.length) };
    let (across, across_value, turn) = match kind {
        Kind::Opening => (format!("({w}Height*0.5-{w}LocPinY)"), wall.thickness * 0.5 - wall.line_y, 0.0),
        _ => {
            let out = if height.is_finite() { height / 2.0 } else { 0.0 };
            if left {
                (format!("({w}Height-{w}LocPinY+{})", digits(out)), wall.thickness - wall.line_y + out, 0.0)
            } else {
                (format!("(-{w}LocPinY-{})", digits(out)), -wall.line_y - out, std::f64::consts::PI)
            }
        }
    };
    let d = digits(along);
    let (cos, sin) = (way.cos(), way.sin());
    let pin_x = (format!("{w}BeginX+{d}*COS({a})-{across}*SIN({a})"), bx + along * cos - across_value * sin);
    let pin_y = (format!("{w}BeginY+{d}*SIN({a})+{across}*COS({a})"), by + along * sin + across_value * cos);
    let angle = if turn == 0.0 { (a.clone(), way) } else { (format!("{a}+{}", digits(turn)), way + turn) };
    let unit_of = |cell: &str| local_unit(doc, &sheet, cell).unwrap_or_else(|| "IN".to_owned());
    let mut writes = vec![
        (sheet.clone(), CellAddr::direct("PinX"), formula(&pin_x.0, pin_x.1, &unit_of("PinX"))),
        (sheet.clone(), CellAddr::direct("PinY"), formula(&pin_y.0, pin_y.1, &unit_of("PinY"))),
        (sheet.clone(), CellAddr::direct("Angle"), formula(&angle.0, angle.1, "DEG")),
    ];
    if kind == Kind::Opening {
        writes.push((sheet.clone(), CellAddr::direct("Height"), formula(&format!("{w}Height"), wall.thickness, &unit_of("Height"))));
    }
    writes
}

/// The unit the shape's own cell `name` shows, if it holds one.
fn local_unit(doc: &Document, sheet: &SheetRef, name: &str) -> Option<String> {
    let SheetRef::Shape(at) = sheet else { return None };
    doc.shape(at)?.sheet.cell(name)?.unit.as_deref().map(str::to_owned)
}

/// Makes the cells of the held shape at `at` that name a shape of `gone` the constants of their values.
fn let_go(doc: &mut Document, page: u32, at: &ShapeRef, gone: &HashSet<u32>) -> Result<(), Problem> {
    if gone.is_empty() {
        return Ok(());
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    shape.sheet = freeze_refs(&shape.sheet, gone);
    Ok(())
}

/// The `ID`s the cell `name` of `sheet` names by `Sheet.<id>!`.
pub(super) fn names(sheet: &Sheet, name: &str) -> impl Iterator<Item = u32> {
    let found = match sheet.cell(name).map(|cell| &cell.formula) {
        Some(FormulaSlot::Local(formula)) => sheet_refs(&formula.source),
        _ => Vec::new(),
    };
    found.into_iter().map(|(_, _, id)| id)
}

/// The `ID`s the held cells of a sheet name by `Sheet.<id>!`.
fn named_by(sheet: Option<&Sheet>) -> HashSet<u32> {
    let Some(sheet) = sheet else { return HashSet::new() };
    HELD_CELLS.iter().flat_map(|name| names(sheet, name)).collect()
}

/// After an edit: each held shape of the page whose cells name a shape that is no longer on the page keeps the values they hold.
pub(super) fn let_go_of_gone(doc: &mut Document, page: u32, masters: &HashMap<u32, Kind>) -> Result<(), Problem> {
    let ids: HashSet<u32> = doc.page(page).map(|p| p.shapes.iter().map(|s| s.id).collect()).unwrap_or_default();
    let held: Vec<(Vec<u32>, HashSet<u32>)> = on_page(doc, page, masters)
        .into_iter()
        .filter(|(_, _, kind)| kind.is_hosted())
        .filter_map(|(at, shape, _)| {
            let gone: HashSet<u32> = named_by(Some(&shape.sheet)).into_iter().filter(|n| !ids.contains(n)).collect();
            (!gone.is_empty()).then_some((at.path, gone))
        })
        .collect();
    for (path, gone) in held {
        if let Some(shape) = shape_mut(doc, page, &path) {
            shape.sheet = freeze_refs(&Arc::clone(&shape.sheet), &gone);
        }
    }
    Ok(())
}
