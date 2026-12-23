//! The phases of merging DiaCraft's extension data into a shape's style.

use std::sync::Arc;

use diacraft_doc::{CellName, Sheet};

use crate::ext::fingerprint::{Key, plain_of, text_fp};
use crate::ext::last_break;
use crate::ext::payload::Tier2;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::elements::own::{Tier2Edit, is_group, names};
use crate::write::styling::shadow as shadow_ops;

use super::{HeldDia, MergedDia, add_edit, follow_fields, follow_model, give_id};

/// What the style carries before the edit, or `None` when there is nothing to write.
pub(super) fn before(
    ed: &mut Editor<'_, '_>,
    held: Option<usize>,
    t: &Tier2Edit,
    shadow: Option<&Sheet>,
) -> Result<Option<Arc<HeldDia>>, WriteError> {
    // A copy holds none of what its style carries: that is the data of the shape it is a copy of, and its `ID`. What it is given is its own: the edit's
    // additions and its own `ID`, in a style of its own (or none, when it adds nothing, so that it no longer repeats the other shape's `ID`).
    let was = if t.copy { Arc::new(HeldDia { pairs: ed.owned_dia(held)?, tier2: Tier2::default(), items: 0 }) } else { ed.held_dia(held)? };
    if was.pairs.is_empty()
        && t.delta.is_empty()
        && !t.stamp
        && t.onto.is_empty()
        && t.line_place.is_none()
        && !t.image_words
        && !t.text_end
        && !crate::write::splice::shapes::extrude::brings_a_record(t)
        && shadow.is_none_or(|markup| !shadow_ops::needs_data(&t.model.sheet, markup))
    {
        return Ok(None);
    }
    Ok(Some(was))
}

/// What tier 3 found stale when the file was read is left out of what the style will carry: the model holds the markup's own reading of it.
pub(super) fn stale(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit) -> Result<(), WriteError> {
    crate::ext::tier3::drop_stale(t1, &t.stale);
    let m = &*t.model;
    // A link to a master that went stale is not written, and the shape's own copies of what it inherited are: they are in no markup.
    if t.stale.contains(&crate::ext::fingerprint::Key::Master) {
        ed.work.charge_steps(m.sheet.sections.len())?;
        crate::ext::tier3::keep_inherited(t1, m);
    }
    Ok(())
}

/// What the style carries follows the model, and what the edit adds follows them both.
pub(super) fn follow(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit, pairs_empty: bool) -> Result<(), WriteError> {
    let (m, d) = (&*t.model, &t.delta);
    // What the style carries follows the model.
    ed.work.charge_steps(t1.cells.len().saturating_add(t1.sections.len()).saturating_add(m.sheet.sections.len()))?;
    follow_model(t1, m);
    // What the edit adds.
    let (put, taken) = (d.cells.len().saturating_add(d.removed_cells.len()), d.sections.len().saturating_add(d.removed_sections.len()));
    ed.work.charge_steps(put.saturating_add(taken).saturating_add(t1.sections.len()).saturating_add(t1.gone.len().saturating_mul(2)))?;
    add_edit(t1, d);
    // A 1-D element whose style carried none of DiaCraft's data was read with the page-level default of its label's angle where it is an ordinary connector, and the
    // reader gives that default to no style that carries data: data made for it now carries the angle the shape holds, so that the label stays as it was read.
    if (t.copy || pairs_empty)
        && m.sheet.cell("BeginX").is_some()
        && let Some(angle) = m.sheet.cells.get("TxtAngle")
        && !t1.cells.contains_key("TxtAngle")
    {
        ed.work.charge_steps(1)?;
        t1.cells.insert(CellName::new("TxtAngle"), angle.clone());
    }
    // The cells of a connector's ends that the file's glue rebuilds are carried by nothing: the model's copy `follow_model` made of one the style held is let go.
    if !t.rebuilt.is_empty() {
        ed.work.charge_steps(t1.cells.len().saturating_add(t1.gone.len()))?;
        t1.cells.retain(|name, _| !t.rebuilt.contains(&name.as_str()));
        t1.gone.retain(|g| !matches!(g, crate::ext::names::Gone::Cell(n) if t.rebuilt.contains(&n.as_str())));
    }
    follow_fields(t1, m, d.fields);
    t1.line_place = t.line_place;
    t1.image_words = t.image_words;
    t1.text_end = t.text_end;
    names::said_by_the_element(t1, d.draw_name.as_deref());
    if d.fields {
        ed.work.charge_steps(1)?;
        names::follow_flags(t1, m);
    }
    Ok(())
}

/// The shadow's cells against the shadow the style says now, in place of what the edit and the style carried of them.
pub(super) fn shadow_cells(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit, shadow: Option<&Sheet>) -> Result<(), WriteError> {
    if let Some(markup) = shadow {
        ed.work.charge_steps(t1.cells.len().saturating_add(t1.gone.len()))?;
        shadow_ops::restate(t1, &t.model.sheet, markup);
    }
    Ok(())
}

/// The glue the data carries follows the model and the edit.
pub(super) fn glue(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit) -> Result<(), WriteError> {
    // The ends that lost their glue lose it in the data that carries it, too (a segment the file holds as a polyline).
    t1.connects.retain(|glue| !t.unglued[usize::from(!glue.begin)]);
    // The glue the data carries follows the model: an end that moved is said where it is drawn now (the reader keeps it only while the markup puts the end there), and the glue of an end
    // the model glues to another shape, or no more, goes.
    if let Some(now) = &t.glue_now {
        ed.work.charge_steps(t1.connects.len().saturating_mul(now.len()))?;
        t1.connects.retain_mut(|held| {
            let Some(n) = now.iter().find(|n| n.begin == held.begin && n.to_sheet == held.to_sheet && n.to_part == held.to_part) else {
                return false;
            };
            held.at = n.at;
            true
        });
    }
    // The ends glued anew to a connector the markup cannot say are carried, in place of what the data carried of the end.
    for glue in &t.onto {
        t1.connects.retain(|held| held.begin != glue.begin);
        t1.connects.push(glue.clone());
    }
    Ok(())
}

/// What the data says of an extrusion and its `ID`, restamped for the items and outputs of this save.
pub(super) fn extrude_and_restamp(
    ed: &mut Editor<'_, '_>,
    t1: &mut Tier2,
    t: &Tier2Edit,
    was: &HeldDia,
    shadow: Option<&Sheet>,
) -> Result<Vec<&'static str>, WriteError> {
    // What the data says of an extrusion is whole once it says anything of one, and its record is as this save leaves the extrusion.
    ed.work.charge_steps(crate::extrusion::CELLS.len().saturating_add(t.stale.len()))?;
    let restated = crate::write::splice::shapes::extrude::restate(t1, t);
    ed.work.charge_steps(t1.gone.len())?;
    t1.gone.sort_by_cached_key(crate::ext::names::Gone::token);
    t1.gone.dedup();
    give_id(t1, t.id);
    // A shape something names carries its `ID` whatever else it holds.
    if t.stamp {
        t1.id = Some(t.id);
    }
    // The fingerprints of tier 3 follow the items and the outputs: the file's own where the save leaves an output as it is (a missing one is stamped), made again
    // where the save writes the output from the model, taken out where what it writes is not known.
    let outline = Editor::outline_now(t);
    let natives = names::natives_under(t.natives.clone(), t.delta.draw_name.as_deref());
    crate::ext::tier3::restamp(t1, &was.tier2, natives.as_ref(), outline);
    if let crate::write::elements::own::OutlineWrite::Route(path) = t.outline {
        crate::ext::tier3::stamp_route(t1, path);
    }
    // A data item made by this save has no fingerprint of an outline the read did not make: it is not judged until the next save stamps it.
    if was.tier2.vsdx.is_none() {
        t1.fps.remove(&crate::ext::fingerprint::Key::Vsdx.attr());
    }
    judge_words_of_empty_markup(t1, t);
    // The characters of the markup are the text's without the line break that DiaCraft's data says.
    if let Some(shown) = last_break::shown(t.model.text.as_deref()).filter(|_| t1.text_end) {
        t1.fps.insert(Key::Text.attr(), text_fp(&shown).text());
    }
    if let Some(markup) = shadow {
        ed.work.charge_steps(t1.gone.len())?;
        shadow_ops::stamp(t1, markup);
    }
    Ok(restated)
}

/// A text that the markup held none of (a hidden one) is judged by what the markup holds after this save: none still, or the words
/// written from empty, whose formatting the file's fingerprint did not count. A group's words are its face's.
fn judge_words_of_empty_markup(t1: &mut Tier2, t: &Tier2Edit) {
    let empty = t.natives.as_ref().is_some_and(|natives| natives.text == Some(text_fp("")));
    let Some(text) = t1.text.as_ref().filter(|_| empty && !is_group(&t.model)) else { return };
    let written = if t.retext { plain_of(text) } else { String::new() };
    t1.fps.insert(Key::Text.attr(), text_fp(&written).text());
    if t.retext {
        t1.fps.remove(&Key::Format.attr());
    }
}

/// The fingerprints that follow the text rows, the inherited cells and the extrusion of this save.
pub(super) fn fingerprints(
    ed: &mut Editor<'_, '_>,
    t1: &mut Tier2,
    t: &Tier2Edit,
    was: &HeldDia,
    restated: &[&'static str],
    page_at: usize,
) -> Result<(), WriteError> {
    let d = &t.delta;
    // **The words the save writes are not those the file's fingerprint of their formatting counted**. Kept, it judged the rows of the text stale at the next read: a formula of
    // a run was lost without a word, or the save was refused as not read back. So it is taken out. Where the file held one, it is made again from what a read of the file this save makes
    // gives, so that a change another program makes later is still seen: the first pass leaves it out (the rows are then taken as they are) and asks for a second, which writes what that
    // read says (`write_counted`), as the model writer does for a new shape's text. Rows the file held no fingerprint for get none, and cost no second pass.
    if t.retext && t1.carries_text_rows() {
        let format = crate::ext::fingerprint::Key::Format.attr();
        t1.fps.remove(&format);
        if was.tier2.fps.contains_key(&format) {
            match ed.work.formats.get(&(page_at, t.id)) {
                Some(made) => {
                    t1.fps.insert(format, made.text());
                }
                None => ed.work.words_unstamped = true,
            }
        }
    }
    // An inherited style cell the save writes is judged by what it writes, so that a value another program changes afterwards stands.
    ed.work.charge_steps(d.inherited_written.len())?;
    for name in &d.inherited_written {
        if let Some(shown) = t1.cells.get(name).and_then(|c| c.value.clone()) {
            let written = crate::ext::fingerprint::cell_fp(name.as_str(), Some(&diacraft_doc::Cell::constant(shown)));
            t1.fps.insert(crate::ext::fingerprint::Key::Cell(name.as_str().to_owned()).attr(), written.text());
        }
    }
    crate::write::splice::shapes::extrude::stamp_restated(t1, restated, t.natives.as_ref());
    // The fingerprints of an extrusion this save writes, each for a cell the data carries.
    ed.work.charge_steps(t.extruded.len())?;
    for (cell, fp) in &t.extruded {
        let key = crate::ext::fingerprint::Key::Cell((*cell).to_owned()).attr();
        match fp.filter(|_| t1.cells.contains_key(*cell)) {
            Some(fp) => {
                t1.fps.insert(key, fp.text());
            }
            None => {
                t1.fps.remove(&key);
            }
        }
    }
    Ok(())
}

/// The extension encoded, or `None` when it is what the style carried.
pub(super) fn encoded(ed: &mut Editor<'_, '_>, mut t1: Tier2, t: &Tier2Edit, was: &HeldDia) -> Result<Option<MergedDia>, WriteError> {
    let mut attrs = match crate::ext::payload::encode(&t1) {
        Ok(Some(attrs)) => attrs,
        Ok(None) => return Err(WriteError::Unsupported(crate::write::splice::WORDS_XML_CHAR)),
        Err(words) => return Err(WriteError::Unsupported(words)),
    };
    ed.work.charge_steps(was.pairs.len().saturating_add(attrs.len()))?;
    let mut before = was.pairs.clone();
    before.sort();
    attrs.sort();
    // (Sorted to be compared; written in the order the extension makes them.)
    if before == attrs {
        return Ok(None);
    }
    let Some(written) = crate::ext::payload::encode(&t1).ok().flatten() else { return Ok(None) };
    let d = &t.delta;
    // What the check of the file made compares is what a read gives, where that is not what is written (a member of a turned or flipped group, `Tier2Delta::read_as`).
    if !d.read_as.is_empty() {
        add_edit(&mut t1, &crate::write::elements::own::Tier2Delta { cells: d.read_as.clone(), ..Default::default() });
    }
    Ok(Some((written, t1)))
}
