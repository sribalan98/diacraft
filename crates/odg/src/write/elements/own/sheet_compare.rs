//! The phases of comparing two sheets of one shape.

use std::sync::Arc;

use super::{
    Followed, PIN_PLACES, POSE_CELLS, ROUTE_SECTION, SPECIAL_SECTIONS, Tier2Delta, WORDS_LINKS, carry, cell_moved, inherited_style_moved,
    pin_place_edited, section_delta_into, section_moved, section_same_to_save, text_rows_ride, user_same_but_values,
};
use crate::write::styling::stylemap::{CellVal, MARGINS, StyleEdit, ops_for, static_cell};
use crate::write::{splice, styling};

type Sections = Vec<Arc<diacraft_doc::Section>>;

fn of(v: &[&Arc<diacraft_doc::Section>], names: &[&str], keep: bool) -> Sections {
    v.iter().copied().filter(|s| names.contains(&s.name.as_str()) == keep).cloned().collect()
}

fn same_all(followed: Followed, a: &Sections, b: &Sections, steps: &mut u64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| section_same_to_save(followed, x, y, steps))
}

/// The modifiers a handle drag changed, or nothing when the sheets and their handles are as they were.
pub(super) fn handle_drags(old: &diacraft_doc::Sheet, new: &diacraft_doc::Sheet, route: bool, steps: &mut u64) -> Option<Vec<(usize, f64)>> {
    // A handle's drag changes the cached value of a modifier's formula and not its formula: found by the number, before the sheets are compared.
    let modifiers = super::modifier_changes(old, new, steps);
    if super::sheets_same(old, new, route, steps) && modifiers.is_empty() {
        return None;
    }
    Some(modifiers)
}

/// The style sheet the shape's links name, when the links changed from one style sheet to another.
pub(super) fn linked_parent(old: &diacraft_doc::Sheet, new: &diacraft_doc::Sheet) -> Result<Option<u32>, &'static str> {
    // The three links name one style sheet or they do not: a shape whose links were one style and are another is written as another parent of its automatic style;
    // any other change of the links is refused.
    let mut parent: Option<u32> = None;
    if old.links != new.links {
        let one = |l: &diacraft_doc::Links| {
            let (line, fill, text) = (l.line.unwrap_or(0), l.fill.unwrap_or(0), l.text.unwrap_or(0));
            (line == fill && fill == text).then_some(line)
        };
        match (one(&old.links), one(&new.links)) {
            (Some(was), Some(now)) => parent = (was != now).then_some(now),
            _ => return Err(WORDS_LINKS),
        }
    }
    Ok(parent)
}

/// The sections of a sheet besides a connector's route.
pub(super) fn kept_sections(sheet: &diacraft_doc::Sheet, route: bool) -> Vec<&Arc<diacraft_doc::Section>> {
    let in_route = |s: &diacraft_doc::Section| route && s.name.as_str() == "Geometry" && s.ix == Some(ROUTE_SECTION);
    sheet.sections.iter().filter(|s| !in_route(s)).collect()
}

/// The sections of another name that the file's markup does not say, carried by the extension.
pub(super) fn carried_sections(
    ka: &[&Arc<diacraft_doc::Section>],
    kb: &[&Arc<diacraft_doc::Section>],
    followed: Followed,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    // What the file's markup does not say is carried by the extension: a changed section of another name is carried whole, and so is a `User` section that
    // differs in more than a modifier's value, and a `Control` section that no modifier follows.
    let special = SPECIAL_SECTIONS;
    let (oa, ob) = (of(ka, &special, false), of(kb, &special, false));
    if !same_all(followed, &oa, &ob, steps) {
        section_delta_into(&oa, &ob, followed, delta, steps);
    }
}

/// The title and the description of the shape, in the file's own markup.
pub(super) fn title_and_description(
    ka: &[&Arc<diacraft_doc::Section>],
    kb: &[&Arc<diacraft_doc::Section>],
    followed: Followed,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    // The title and the description, in the form the files hold, are the file's own markup (`svg:title`, `svg:desc`): they are no tier 2, and an edit of one is written as its element.
    let (ua, ub) = (of(ka, &["User"], true), of(kb, &["User"], true));
    let (fa, fb) = (splice::shapes::alt::without_standard_rows(&ua), splice::shapes::alt::without_standard_rows(&ub));
    // (A value that moved is a change too, but the modifiers' and equations' are the element's own, and the title's and the description's are their elements'.)
    let same = fa.len() == fb.len() && fa.iter().zip(&fb).all(|(x, y)| user_same_but_values(x, y, steps) && !section_moved(followed, x, y));
    if !same {
        // Carried whole, the title and the description among its rows (the reader reconciles them with their elements).
        section_delta_into(&ua, &ub, followed, delta, steps);
    }
}

/// What a save writes of the title and the description of the shape `new`. **A shape with a master carries the row too**: a text that says what its master's says is the shape's own by its data
/// alone (`read::kept::master_alt`). A group's own rows are DiaCraft's document file's, and the elements of its members are theirs: no element of a group is written from its rows.
pub(super) fn alt_edit(old: &diacraft_doc::Shape, new: &diacraft_doc::Shape, delta: &mut Option<Tier2Delta>) -> Option<splice::shapes::alt::AltEdit> {
    if !new.children.is_empty() {
        return None;
    }
    let edit = splice::shapes::alt::edit_of(&old.sheet, &new.sheet)?;
    let user = new.sheet.section(&diacraft_doc::SectionKey::new(diacraft_doc::alt_text::SECTION, None));
    if let Some(user) = user.filter(|_| new.master.is_some() || new.master_shape.is_some()) {
        let sections = &mut delta.get_or_insert_with(Tier2Delta::default).sections;
        if !sections.iter().any(|s| s.name == user.name && s.ix == user.ix) {
            sections.push(Arc::clone(user));
        }
    }
    Some(edit)
}

/// The text's rows that hold a formula, carried whole while one of them does.
pub(super) fn text_rows(
    ka: &[&Arc<diacraft_doc::Section>],
    kb: &[&Arc<diacraft_doc::Section>],
    new: &diacraft_doc::Sheet,
    followed: Followed,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    // **The text's rows that hold a formula ride in DiaCraft's data**: the retext writes each run's and paragraph's style with the value a formula was worked out to
    // (`runs::Rows::of_values`), and the markup cannot say the formula, so the rows are carried whole while one of them holds one.
    let (ta, tb) = (of(ka, &["Character", "Paragraph"], true), of(kb, &["Character", "Paragraph"], true));
    if text_rows_ride(new, steps) && !same_all(followed, &ta, &tb, steps) {
        section_delta_into(&ta, &tb, followed, delta, steps);
    }
}

/// The handle sections that no modifier follows, carried by the extension.
pub(super) fn control_sections(
    ka: &[&Arc<diacraft_doc::Section>],
    kb: &[&Arc<diacraft_doc::Section>],
    modifiers: &[(usize, f64)],
    followed: Followed,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    let (ca, cb) = (of(ka, &[crate::sections::CONTROL], true), of(kb, &[crate::sections::CONTROL], true));
    if !same_all(followed, &ca, &cb, steps) && modifiers.is_empty() {
        section_delta_into(&ca, &cb, followed, delta, steps);
    }
}

/// Whether the outline's sections changed.
pub(super) fn outline_changed(ka: &[&Arc<diacraft_doc::Section>], kb: &[&Arc<diacraft_doc::Section>], followed: Followed, steps: &mut u64) -> bool {
    let (ga, gb) = (of(ka, &["Geometry"], true), of(kb, &["Geometry"], true));
    !same_all(followed, &ga, &gb, steps)
}

/// The style and carried edits of every cell of the two sheets.
pub(super) fn cell_changes(old: &diacraft_doc::Sheet, new: &diacraft_doc::Sheet, edit: &mut StyleEdit, delta: &mut Tier2Delta, steps: &mut u64) {
    let names: std::collections::BTreeSet<&diacraft_doc::CellName> = old.cells.keys().chain(new.cells.keys()).collect();
    let followed = Followed::of_shape(new, steps);
    for name in names {
        if POSE_CELLS.contains(&name.as_str()) {
            pose_cell_change(old, new, name, delta);
        } else {
            style_cell_change(old, new, name, followed, edit, delta, steps);
        }
    }
}

/// The carried change of a pose cell, when its value is the frame's and its rest is carried.
fn pose_cell_change(old: &diacraft_doc::Sheet, new: &diacraft_doc::Sheet, name: &diacraft_doc::CellName, delta: &mut Tier2Delta) {
    // A change of a pose cell's value is the frame's, written natively; a change of its formula, error, attributes or content is carried.
    match (old.cells.get(name), new.cells.get(name)) {
        (Some(a), Some(b)) if a.formula.text() != b.formula.text() || a.error != b.error || a.raw != b.raw || a.extra != b.extra => {
            delta.cells.insert(name.clone(), b.clone());
        }
        // The place of the pin edited as a constant: the markup cannot say it, and it is carried (a move or a resize that leaves the place is the frame's).
        (Some(_), Some(b)) if PIN_PLACES.contains(&name.as_str()) && pin_place_edited(old, new, name.as_str()) => {
            delta.cells.insert(name.clone(), b.clone());
        }
        (None, Some(b)) => {
            delta.cells.insert(name.clone(), b.clone());
        }
        (Some(_), None) => delta.removed_cells.push(name.as_str().to_owned()),
        _ => {}
    }
}

/// The style edit or carried change of a cell that is not a pose cell.
fn style_cell_change(
    old: &diacraft_doc::Sheet,
    new: &diacraft_doc::Sheet,
    name: &diacraft_doc::CellName,
    followed: Followed,
    edit: &mut StyleEdit,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    let (was, now) = (old.cells.get(name), new.cells.get(name));
    if let (Some(a), Some(b)) = (was, now)
        && super::cell_same(a, b)
        && !inherited_style_moved(name.as_str(), a, b)
        && !cell_moved(followed, false, a, b)
    {
        return;
    }
    // A gradient that is not enabled writes no attribute, and a cell that is 0 is the same as one that is not there (a fill turned to none reads
    // back with no such cell, where the model made of a solid fill had it at 0).
    let off = |c: Option<&diacraft_doc::Cell>| c.is_none_or(|c| c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0));
    if name.as_str() == "FillGradientEnabled" && off(was) && off(now) {
        return;
    }
    *steps = steps.saturating_add(1);
    let Some(cell) = static_cell(name.as_str()) else {
        // A cell no attribute of the file stands for is carried by the extension.
        carry(delta, name, now);
        return;
    };
    // The custom end (254) is drawn as number 4's marker and its cell is carried: the reader rebuilds 4 from the marker.
    if let Some(c) = now.filter(|c| styling::stylemap::is_custom_end(cell, c)) {
        carry(delta, name, Some(c));
        edit.changes.push((cell, Some(CellVal::stand_in())));
        return;
    }
    // A style cell held as an inherited one is written, so that another program draws its value, and carried, so that the file read again holds it inherited.
    if let Some(c) = now.filter(|c| c.formula == diacraft_doc::FormulaSlot::Inherit)
        && let Some(value) = CellVal::cached(c)
    {
        edit.changes.push((cell, Some(value)));
        carry(delta, name, Some(c));
        return;
    }
    match now.map(CellVal::of).transpose() {
        Ok(value) => edit.changes.push((cell, value)),
        // A style cell that holds a formula is carried; the attribute the file has is its last value written.
        Err(_) => carry(delta, name, now),
    }
}

/// The margins of a changed box, and the inherited padding values the reader rebuilds.
pub(super) fn margins(new: &diacraft_doc::Sheet, edit: &mut StyleEdit, delta: &mut Tier2Delta) {
    if edit.changes.iter().any(|(c, _)| MARGINS.iter().any(|(m, _)| m == c)) {
        for (cell, _) in MARGINS {
            let Some(c) = static_cell(cell) else { continue };
            let margin = new.cells.get(cell);
            match margin.map(CellVal::of).transpose() {
                Ok(v) => edit.margins.push((c, v)),
                Err(_) => {
                    carry(delta, &diacraft_doc::CellName::new(cell), margin);
                    // Rebuilding the four paddings also rewrites unchanged inherited siblings. Draw their cached lengths and carry the inherited cells.
                    if let Some(value) = margin.filter(|m| m.formula == diacraft_doc::FormulaSlot::Inherit).and_then(CellVal::cached)
                        && value.number.is_some()
                    {
                        edit.margins.push((c, Some(value)));
                    }
                }
            }
        }
    }
}

/// The style cells of a change the attributes cannot say, carried instead as a group.
pub(super) fn carry_unwritten(new: &diacraft_doc::Sheet, edit: &mut StyleEdit, delta: &mut Tier2Delta) {
    // A change the attributes cannot say is carried instead, and the style cells that go with it are not written either, as a group.
    loop {
        let failed = edit.changes.iter().find(|(cell, value)| ops_for(cell, value.as_ref(), edit).is_err()).map(|(cell, _)| *cell);
        let Some(bad) = failed else { break };
        let group: &[&str] = if MARGINS.iter().any(|(m, _)| *m == bad) {
            &["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"]
        } else if styling::stylemap::ARROW_CELLS.contains(&bad) {
            &styling::stylemap::ARROW_CELLS
        } else {
            &[]
        };
        let gone: Vec<&'static str> = edit.changes.iter().map(|(c, _)| *c).filter(|c| *c == bad || group.contains(c)).collect();
        edit.changes.retain(|(c, _)| !gone.contains(c));
        if group.contains(&"TopMargin") {
            edit.margins.clear();
        }
        for name in gone {
            carry(delta, &diacraft_doc::CellName::new(name), new.cells.get(name));
        }
    }
}

/// The inherited style cells that are written as attributes.
pub(super) fn inherited_written(new: &diacraft_doc::Sheet, edit: &StyleEdit) -> Vec<diacraft_doc::CellName> {
    // The inherited style cells that are written as attributes: the ones no attribute could say were taken out of the edit above, and are carried alone.
    edit.changes
        .iter()
        .map(|change| diacraft_doc::CellName::new(change.0))
        .filter(|name| {
            crate::ext::fingerprint::is_fingerprinted_cell(name.as_str())
                && new.cells.get(name).is_some_and(|c| c.formula == diacraft_doc::FormulaSlot::Inherit)
        })
        .collect()
}
