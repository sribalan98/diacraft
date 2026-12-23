//! The phases in which one shape's edits for a theme are planned.

use diacraft_doc::{FormulaSlot, Links, Owner, Resolver, Shape, ShapeRef, ShapeType, SheetRef};

use super::super::masters::{MasterShape, family, from_odg};
use super::{COLOUR_SCHEME, CUSTOM_SCHEME, FOLLOW_PAGE, Follow, LOCKS, MAX_THEMED_SHAPES, Planner, SELECTORS, ShapeEdit, decide, locked, whole};
use crate::draw::Problem;

/// What a shape starts with: the cells Remove Theme left, its own links and the shape of a master it stands for.
pub(super) struct ShapeStart {
    taken: Option<&'static [&'static str]>,
    own: Links,
    stood: Option<(MasterShape, Links)>,
}

/// A deleted-member marker is no shape, and nothing is written into it.
pub(super) fn deleted_member(shape: &Shape) -> bool {
    shape.del
}

/// A shape draws: not a group (its members do), a guide or a picture. A shape with no `Type` is read as a shape
/// (the missing type is seen with `Del`, and a hand-written part may leave it out).
pub(super) fn draws(shape: &Shape) -> bool {
    matches!(shape.kind, ShapeType::Shape | ShapeType::Unspecified)
}

/// A group that waits for the theme with a colour scheme of its own is given the page's again, and nothing else: it follows no style.
pub(super) fn waits_for_theme(planner: &mut Planner<'_>, shape: &Shape, master: Option<u32>, draws: bool) -> bool {
    !draws && planner.is_waiting_group(shape, master)
}

/// A shape Remove Theme took the theme off, a group among them, loses cells to a theme command of its page, and no number of it is rewritten.
pub(super) fn shape_start(planner: &mut Planner<'_>, shape: &Shape, master: Option<u32>, draws: bool, waits: bool) -> Option<ShapeStart> {
    let taken = planner.cells_taken(shape);
    let removed = taken.is_some();
    if !draws && !waits && !removed {
        return None;
    }
    let own = shape.sheet.links;
    let stood = planner.masters.stands_for(planner.doc, shape, master);
    Some(ShapeStart { taken, own, stood })
}

/// A shape read from an `.odg` follows the theme by links of its own (`masters::from_odg`): its file says the style it follows as its automatic style's parent.
pub(super) fn follow_theme(
    planner: &mut Planner<'_>,
    path: &[u32],
    shape: &Shape,
    draws: bool,
    waits: bool,
    start: &ShapeStart,
) -> (ShapeEdit, bool) {
    let own = start.own;
    let through = if from_odg(shape) { None } else { start.stood.clone() };
    let passed = draws && keeps_with_its_group(planner, path, shape);
    if passed {
        hold(planner, start);
    }
    let families = match planner.style {
        Some(theme) if theme != 0 && draws && !passed => {
            let theirs = through.as_ref().map(|(_, links)| *links);
            [0, 1, 2].map(|f| decide(family(own, f), theirs.map(|links| family(links, f)), theme))
        }
        _ => [Follow::Nothing; 3],
    };
    let (stands, theirs) = match through {
        Some((at, links)) => (Some(at), links),
        None => (None, Links::default()),
    };
    let mut edit = ShapeEdit { path: path.to_vec(), families, stands, theirs, ..ShapeEdit::default() };
    let removed = start.taken.is_some();
    for (i, name) in SELECTORS.iter().enumerate() {
        if removed || planner.rewrite.get(i) != Some(&true) {
            continue;
        }
        let Some(cell) = shape.sheet.cell(name) else { continue };
        let Some(now) = cell.value.as_ref().and_then(whole) else { continue };
        // A number of its own: not the page's (65534), not a custom scheme (65535), not a formula's, and not what the page selects already.
        if now == 65_534 || now == 65_535 || cell.formula != FormulaSlot::Absent {
            continue;
        }
        if let Some(&number) = planner.target.get(i) {
            // A custom set's number says that the cell's formula names a master: a shape that is to take it follows the page.
            let number = if (i == 1 && number == CUSTOM_SCHEME) || (waits && number != 0) { FOLLOW_PAGE } else { number };
            if now != number {
                edit.selectors.push((i, number));
            }
        }
    }
    let taken = start.taken.unwrap_or_default();
    let mut kept_by_theme_lock = false;
    if !taken.is_empty() || !edit.selectors.is_empty() {
        // Locks are looked up only for a shape that has a number of its own to change: most have none.
        let doc = planner.doc;
        let resolver = planner.resolver.get_or_insert_with(|| {
            super::note_resolver();
            Resolver::new(doc)
        });
        let at = ShapeRef { owner: Owner::Page(planner.page), path: path.to_vec() };
        let worked = &planner.worked;
        if removed {
            // Any of the theme locks keeps the shape as Remove Theme left it.
            kept_by_theme_lock = LOCKS.iter().flat_map(|locks| locks.iter()).any(|lock| locked(resolver, worked, &at, lock));
            edit.takes = if kept_by_theme_lock { &[] } else { taken };
        } else {
            let asked = edit.selectors.len();
            edit.selectors.retain(|(i, _)| LOCKS.get(*i).is_none_or(|locks| !locks.iter().any(|lock| locked(resolver, worked, &at, lock))));
            kept_by_theme_lock = edit.selectors.len() < asked;
        }
    }
    (edit, kept_by_theme_lock)
}

/// Whether the shape is a member of a group that keeps its look: it holds none of the five scheme cells, so it reads the group's, and
/// a group above it has one of the theme locks on. A theme passes over it, whatever numbers the group holds.
fn keeps_with_its_group(planner: &mut Planner<'_>, path: &[u32], shape: &Shape) -> bool {
    if path.len() < 2 || SELECTORS.iter().take(5).any(|name| shape.sheet.cell(name).is_some()) {
        return false;
    }
    let doc = planner.doc;
    let resolver = planner.resolver.get_or_insert_with(|| {
        super::note_resolver();
        Resolver::new(doc)
    });
    (1..path.len()).any(|depth| {
        let group = ShapeRef { owner: Owner::Page(planner.page), path: path.get(..depth).unwrap_or_default().to_vec() };
        LOCKS.iter().flat_map(|locks| locks.iter()).any(|lock| locked(resolver, &planner.worked, &group, lock))
    })
}

/// Holds the master's shape a shape the theme passes over reads a family through, for the families it has no link of its own for: linked, the master's
/// shape would change its look.
fn hold(planner: &mut Planner<'_>, start: &ShapeStart) {
    let Some((at, _)) = &start.stood else { return };
    let held = planner.held.entry(at.clone()).or_default();
    for (f, h) in held.iter_mut().enumerate() {
        *h |= family(start.own, f).is_none();
    }
}

/// A shape made while Apply Theme to New Shapes was off waits with its own `ColorSchemeIndex` 0 over a shape of a master. A command that gives it a colour scheme
/// again has it follow the style too, though it has no other shape begin to.
pub(super) fn wake_waiting_shape(planner: &Planner<'_>, shape: &Shape, draws: bool, start: &ShapeStart, edit: &mut ShapeEdit) {
    if let Some(theme) = planner.wake
        && draws
        && edit.stands.is_some()
        && edit.selectors.iter().any(|(i, _)| SELECTORS.get(*i) == Some(&COLOUR_SCHEME))
        && shape.sheet.cell(COLOUR_SCHEME).and_then(|c| c.value.as_ref()).and_then(whole) == Some(0)
    {
        edit.families = [0, 1, 2].map(|f| decide(family(start.own, f), Some(family(edit.theirs, f)), theme));
    }
}

/// A shape a theme lock kept may have nothing left to write, but its layer is still read, so that it counts in `locked` alone on a locked layer.
pub(super) fn plan_shape(
    planner: &mut Planner<'_>,
    path: &[u32],
    shape: &Shape,
    draws: bool,
    start: &ShapeStart,
    edit: ShapeEdit,
    kept_by_theme_lock: bool,
) -> Result<(), Problem> {
    let writes = !edit.takes.is_empty() || edit.families.iter().any(|f| *f != Follow::Nothing) || !edit.selectors.is_empty();
    if writes || kept_by_theme_lock {
        // A shape on a locked layer is not written into: passed over, and counted. Its list is read only when it has something to change or a theme
        // lock kept its numbers. **The master's shape it reads a family through is held as it is**: linked, it would change the look of the shape the theme passes over.
        let page = planner.page;
        let at = || SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.to_vec() });
        if planner.locks.of(&planner.worked, page, shape, at)?.is_some() {
            planner.locked = planner.locked.saturating_add(1);
            if draws {
                hold(planner, start);
            }
            return Ok(());
        }
        if writes {
            if planner.plan.len() >= MAX_THEMED_SHAPES {
                return Err(Problem::failed(format!("a theme is applied to at most {MAX_THEMED_SHAPES} shapes of a page at a time")));
            }
            planner.plan.push(edit);
        }
    }
    if kept_by_theme_lock {
        planner.theme_locked = planner.theme_locked.saturating_add(1);
    }
    Ok(())
}
