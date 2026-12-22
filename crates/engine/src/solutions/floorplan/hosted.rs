//! Doors, windows, openings and wall fixtures held by a wall.
//!
//! **Which wall.** A shape dropped or moved onto a wall: its pin lies within the wall's length and within one thickness of its band, across. Of
//! several, the one whose band's middle is nearest the pin (`wall_under`). **What is written** (`place`), each cell a formula naming the wall by
//! `Sheet.<id>!`, with `A` the way of the wall's line (`ATAN2` of its ends), `D` the distance along it from its begin where the shape's pin goes (the
//! foot of the pin on the line, held so that an opening's width stays on the wall) and `C` how far across the line:
//! `PinX = BeginX + D*COS(A) - C*SIN(A)`, `PinY = BeginY + D*SIN(A) + C*COS(A)`. `C` is the middle of the band (`Height*0.5 - LocPinY`) for an
//! opening, and for a fixture the side of the band it was dropped on, out by half its own height. `Angle` is `A` (plus half a turn for a fixture on
//! the right-hand side), and an opening's `Height` is the wall's. The calculation of the edit works the values out, and the shape follows the wall
//! from then on. **Letting go** (`let_go`): a shape moved where no wall is, or whose wall goes, keeps what its cells hold (`remap::freeze_refs`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, SheetRef};

use super::Kind;
use super::formula;
use super::kinds::on_page;
use super::walls::{Band, bands, digits};
use crate::draw::remap::freeze_refs;
use crate::draw::{Problem, Reader, require_shape, settle, shape_mut, sheet_refs, write_cells};

/// The cells of a held shape that name its wall.
pub(super) const HELD_CELLS: [&str; 8] = ["PinX", "PinY", "Angle", "Height", "BeginX", "BeginY", "EndX", "EndY"];

/// The ids `ids` of `page` that are doors, windows, openings or wall fixtures sit in the wall they were dropped or moved onto, and let go of a wall they left:
/// the caller's edit, which is then one undo step.
pub(crate) fn arrive(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let masters = super::kinds::masters_of(doc);
    if masters.is_empty() {
        return Ok(());
    }
    // The page's top level is read once, whatever number of shapes the edit names.
    let held: HashMap<u32, Kind> = on_page(doc, page, &masters)
        .into_iter()
        .filter(|(_, _, kind)| matches!(kind, Kind::Opening | Kind::Fixture))
        .map(|(_, s, kind)| (s.id, kind))
        .collect();
    for id in ids {
        if let Some(kind) = held.get(id) {
            place(doc, page, *id, *kind, &masters)?;
        }
    }
    Ok(())
}

/// The wall of `walls` the pin `pin` of the page falls on, and the pin in its frame.
fn wall_under(walls: &[Band], pin: (f64, f64)) -> Option<(&Band, (f64, f64))> {
    walls
        .iter()
        .filter_map(|band| {
            let (x, y) = band.pose.down(pin);
            let inside = x >= 0.0 && x <= band.length && y >= -band.thickness && y <= 2.0 * band.thickness;
            inside.then_some((band, (x, y)))
        })
        .min_by(|a, b| {
            let off = |(band, (_, y)): &(&Band, (f64, f64))| (y - band.thickness / 2.0).abs();
            off(a).total_cmp(&off(b))
        })
}

/// Puts the shape `id` in the wall under its pin, or lets it go of the wall it was in.
fn place(doc: &mut Document, page: u32, id: u32, kind: Kind, masters: &HashMap<u32, Kind>) -> Result<(), Problem> {
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let walls = bands(doc, page, masters);
    let reader = Reader::new(doc);
    let pose = reader.pose(&sheet);
    let (width, height) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let Some((wall, (x, y))) = wall_under(&walls, pose.pin) else {
        return let_go(doc, page, id, &HashSet::new());
    };
    let before = doc.clone();
    let w = format!("Sheet.{}!", wall.id);
    // The wall's line, its way and its ends, as the formulas read them.
    let wall_sheet = SheetRef::Shape(wall.at.clone());
    let number = |cell: &str| reader.number(&wall_sheet, cell);
    let (bx, by, ex, ey) = (number("BeginX"), number("BeginY"), number("EndX"), number("EndY"));
    let way = (ey - by).atan2(ex - bx);
    let a = format!("ATAN2({w}EndY-{w}BeginY,{w}EndX-{w}BeginX)");
    let half = if width.is_finite() && width > 0.0 { width / 2.0 } else { 0.0 };
    let along = if kind == Kind::Opening && wall.length >= 2.0 * half { x.clamp(half, wall.length - half) } else { x.clamp(0.0, wall.length) };
    let (across, across_value, turn) = match kind {
        Kind::Opening => (format!("({w}Height*0.5-{w}LocPinY)"), wall.thickness * 0.5 - wall.line_y, 0.0),
        _ => {
            let out = if height.is_finite() { height / 2.0 } else { 0.0 };
            // A fixture dropped on the line itself is the left-hand side's.
            if y + wall.slack() >= wall.thickness / 2.0 {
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
    let wall_id = wall.id;
    let keep: HashSet<u32> = [wall_id].into_iter().collect();
    let_go(doc, page, id, &keep)?;
    write_cells(doc, writes)?;
    settle(doc, &before, page, &[id], &[])
}

/// The unit the shape's own cell `name` shows, if it holds one.
fn local_unit(doc: &Document, sheet: &SheetRef, name: &str) -> Option<String> {
    let SheetRef::Shape(at) = sheet else { return None };
    doc.shape(at)?.sheet.cell(name)?.unit.as_deref().map(str::to_owned)
}

/// Makes the cells of the held shape `id` that name a shape other than those in `keep` the constants of their values.
fn let_go(doc: &mut Document, page: u32, id: u32, keep: &HashSet<u32>) -> Result<(), Problem> {
    let at = require_shape(doc, page, id)?;
    let named: HashSet<u32> = named_by(doc.shape(&at).map(|s| &*s.sheet)).into_iter().filter(|n| !keep.contains(n)).collect();
    if named.is_empty() {
        return Ok(());
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    shape.sheet = freeze_refs(&shape.sheet, &named);
    Ok(())
}

/// The `ID`s the held cells of a sheet name by `Sheet.<id>!`.
fn named_by(sheet: Option<&diacraft_doc::Sheet>) -> HashSet<u32> {
    let Some(sheet) = sheet else { return HashSet::new() };
    HELD_CELLS
        .iter()
        .filter_map(|name| match &sheet.cell(name)?.formula {
            FormulaSlot::Local(formula) => Some(sheet_refs(&formula.source)),
            _ => None,
        })
        .flatten()
        .map(|(_, _, id)| id)
        .collect()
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
