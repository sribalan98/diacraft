//! The phases of classifying one shape's change against its baseline.

mod frame_and_flip;
mod last_break;
mod route_change;

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType};

use super::{
    END_PAIRS, Flip, FrameChange, GlueTo, Home, Node, Pair, PointsEdit, ShapeDiff, WORDS_END_FORMULA, WORDS_GROUP_NAME, WORDS_GROUP_PIN,
    connection_rows_ride, glued_onto_new, points_edit, with_segment_flips,
};
use crate::ext::fingerprint::{plain_of, text_fp};
use crate::ext::line_place::LinePlace;
use crate::ext::payload::Glue;
use crate::write::elements::own::{self, PageTurn};
use crate::write::elements::picture_words;
use crate::write::markup::lengths::same;
use crate::write::paragraphs::text::{MEMORY_WORDS, TextEdit, text_edit_in_markup};
use crate::write::splice::shapes::alt::AltEdit;
use crate::write::splice::shapes::extrude::ExtrusionEdit;
use crate::write::splice::shapes::route::Route;
use crate::write::styling::stylemap::StyleEdit;
use crate::write::{WriteError, WriteWork, elements, splice, styling};
pub(super) use frame_and_flip::frame_and_flip;
pub(super) use route_change::{route_change, route_rows};

/// The words of the refusal of a shape of the file that is now a group.
const WORDS_INTO_GROUP: &str = "a change of a shape of the file into a group (a data graphic given to it, or Convert to Group, makes it one)";

/// What `own::shape_change` says of a shape.
pub(super) struct ShapeEdits {
    pub(super) style: Option<StyleEdit>,
    pub(super) text: Option<TextEdit>,
    pub(super) geo: Option<own::GeoEdit>,
    pub(super) delta: Option<own::Tier2Delta>,
    pub(super) alt: Option<AltEdit>,
}

/// What the save does to the shape's extrusion, with the cells it shows it by.
pub(super) struct Extrusion {
    pub(super) edit: Option<ExtrusionEdit>,
    pub(super) shown: Arc<diacraft_doc::Sheet>,
    pub(super) shown_before: Arc<diacraft_doc::Sheet>,
    pub(super) inherited: bool,
}

/// The pieces of a classified shape, before the tier 2 edit is made.
pub(super) struct ShapeParts {
    pub(super) one_d: bool,
    pub(super) connector: bool,
    pub(super) group: bool,
    pub(super) frame: FrameChange,
    pub(super) route: Option<Route>,
    pub(super) file_route: Option<Vec<(f64, f64)>>,
    pub(super) style: Option<StyleEdit>,
    pub(super) text: Option<TextEdit>,
    pub(super) geo: Option<own::GeoEdit>,
    pub(super) alt: Option<AltEdit>,
    pub(super) tier2: Option<own::Tier2Edit>,
    pub(super) glue_rows: Option<PointsEdit>,
    pub(super) flip: Option<Flip>,
    pub(super) extrusion: Option<ExtrusionEdit>,
    pub(super) shown: Arc<diacraft_doc::Sheet>,
    pub(super) shown_before: Arc<diacraft_doc::Sheet>,
    pub(super) inherited: bool,
    pub(super) delta: Option<own::Tier2Delta>,
    pub(super) onto: Vec<Glue>,
    pub(super) rebuilt: Vec<&'static str>,
    pub(super) shadow: bool,
    pub(super) fixed_unglued: bool,
}

/// What differs between the shape and its baseline, before the phases below.
pub(super) fn shape_edits(pair: &Pair<'_>, connector: bool, work: &mut WriteWork) -> Result<ShapeEdits, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // A data graphic given to a shape, or Convert to Group, makes a group of it: the refusal names that, not the cells the change brings with it.
    if b.kind != d.kind && d.kind == ShapeType::Group {
        return Err(WriteError::Unsupported(WORDS_INTO_GROUP));
    }
    let palette = |index: i64| pair.fills.palette(index);
    let room = work.memory_room;
    let mut edits = match own::shape_change(b, d, connector, &palette, &mut work.cells_compared, &mut work.memory_room) {
        own::ShapeChange::Same => ShapeEdits { style: None, text: None, geo: None, delta: None, alt: None },
        own::ShapeChange::Edit { style, text, geo, delta, alt } => ShapeEdits { style, text, geo, delta, alt },
        own::ShapeChange::Refuse(words) => return Err(WriteError::Unsupported(words)),
        own::ShapeChange::Memory => return Err(memory_limit(work)),
    };
    keep_label_turn(pair, &mut edits.delta);
    if words_in_data_only(pair) {
        edits.text = words_for_markup(pair, edits.text, &palette, work)?;
    } else {
        edits.text = last_break::in_markup(pair, edits.text, &palette, room, work)?;
    }
    Ok(edits)
}

/// The turn of a connector's label (`TxtAngle`), or that there is none, rides in DiaCraft's data when the connector is put into a group or taken out of one. The reader gives
/// a connector at the top of a page that has none a turn that keeps its label level and one in a group none, and neither to a connector whose style carries data.
fn keep_label_turn(pair: &Pair<'_>, delta: &mut Option<own::Tier2Delta>) {
    let d = pair.doc.shape;
    if !pair.moved || d.text.is_none() || d.sheet.cell("BeginX").is_none() {
        return;
    }
    let delta = delta.get_or_insert_with(Default::default);
    match d.sheet.cells.get_key_value("TxtAngle") {
        Some((name, cell)) => {
            delta.cells.insert(name.clone(), cell.clone());
        }
        None => delta.removed_cells.push("TxtAngle".to_owned()),
    }
}

/// The characters of the text of `shape`, with what each field shows.
fn words_of(shape: &Shape) -> String {
    shape.text.as_deref().map(plain_of).unwrap_or_default()
}

/// Whether the file's markup holds none of the characters the shape was read with: they are in DiaCraft's data alone, as a hidden text is written.
/// A group's words are its face's, which is written whole.
fn words_in_data_only(pair: &Pair<'_>) -> bool {
    !own::is_group(pair.doc.shape)
        && pair.natives.as_ref().is_some_and(|natives| natives.text == Some(text_fp("")))
        && !words_of(pair.base.shape).is_empty()
}

/// What the save writes in the markup of such a shape: nothing while it is hidden (the data follows the model), its words from empty once the save shows it again
/// or changes them, and else what the change of the shape asks (`asked`). A save that does neither leaves the markup as the file has it.
fn words_for_markup(
    pair: &Pair<'_>,
    asked: Option<TextEdit>,
    palette: &dyn Fn(i64) -> Option<String>,
    work: &mut WriteWork,
) -> Result<Option<TextEdit>, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let hide = |shape: &Shape| own::cell_number(&shape.sheet, "HideText");
    if work.hidden_text.contains(&(pair.page.id, d.id)) || hide(d).is_some_and(|hide| hide != 0.0) {
        return Ok(None);
    }
    if b.text == d.text && hide(b) == hide(d) {
        return Ok(asked);
    }
    if words_of(d).is_empty() {
        return Ok(None);
    }
    let mut empty = b.clone();
    empty.text = None;
    text_edit_in_markup(&empty, d, palette, (&mut work.cells_compared, &mut work.memory_room), false)
        .map_err(|words| if words == MEMORY_WORDS { memory_limit(work) } else { WriteError::Unsupported(words) })
}

/// The refusal of a save that would hold more than it may.
fn memory_limit(work: &WriteWork) -> WriteError {
    WriteError::Limit { what: "bytes of memory a save holds (the model and the file read again beside it)", max: work.memory_cap }
}

/// The fill and line decisions of a changed style.
pub(super) fn decide_style(
    pair: &Pair<'_>,
    style: Option<StyleEdit>,
    delta: &mut Option<own::Tier2Delta>,
    work: &mut WriteWork,
) -> Option<StyleEdit> {
    let d = pair.doc.shape;
    // A fill colour set, or a gradient turned off, states `draw:fill` as the model's fill pattern says (class F4).
    style.and_then(|mut edit| {
        own::decide_fill(&mut edit, &d.sheet, |cell| pair.fills.number(&d.sheet, cell, &mut work.cells_compared));
        keep_gradient(pair, &mut edit, delta, work);
        // The numbers a line end's attributes are worked out from, the shape's own or its line style's.
        own::decide_line_end(&mut edit, &d.sheet, |cell| pair.fills.line_number(&d.sheet, cell, &mut work.cells_compared));
        (!edit.is_empty()).then_some(edit)
    })
}

/// A fill pattern of 1 typed over a gradient that the model still has changes nothing that is drawn, and `draw:fill="solid"` would take the gradient off:
/// the style keeps its fill, and the cell rides in DiaCraft's data.
fn keep_gradient(pair: &Pair<'_>, edit: &mut StyleEdit, delta: &mut Option<own::Tier2Delta>, work: &mut WriteWork) {
    let d = pair.doc.shape;
    let typed = edit.changes.iter().position(|(c, v)| *c == "FillPattern" && v.as_ref().is_some_and(|v| v.number == Some(1.0)));
    let Some(at) = typed.filter(|_| edit.fx.is_none()) else { return };
    let held = d.sheet.cell("FillGradientEnabled").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    let gradient = held.or_else(|| pair.fills.number(&d.sheet, "FillGradientEnabled", &mut work.cells_compared));
    if gradient.is_some_and(|n| n != 0.0) {
        edit.changes.remove(at);
        let name = diacraft_doc::CellName::new("FillPattern");
        own::carry(delta.get_or_insert_default(), &name, d.sheet.cells.get(&name));
    }
}

/// The shadow as the shape shows it now, and the style edit it makes.
pub(super) fn shown_shadow(pair: &Pair<'_>, style: Option<StyleEdit>) -> (bool, Option<StyleEdit>) {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // **A changed shadow is written as the shape shows it now**, after its master, its style sheet and its page's default. A group's shadow is not the element's.
    let shadow = !own::is_group(d) && styling::shadow::differs(&b.sheet, &d.sheet);
    let style = match shadow.then(|| pair.places.at(pair.page, d.id)).flatten() {
        Some(at) => {
            let shown = styling::shadow::shown(pair.resolver, &at, &d.sheet);
            let mut edit = style.unwrap_or_default();
            styling::shadow::edit(&b.sheet, &shown, &mut edit);
            (!edit.is_empty()).then_some(edit)
        }
        None => style,
    };
    (shadow, style)
}

/// Whether a formula, an error or an attribute of an end cell of a connector is not the baseline's: what makes the page's connections asked whether an element glues the end ([`Pair::glued`]).
pub(super) fn end_cells_differ(base: &diacraft_doc::Shape, doc: &diacraft_doc::Shape) -> bool {
    base.sheet.cell("ShapeRouteStyle").is_some() && !own::pose_extras_same(&base.sheet, &doc.sheet, END_PAIRS.iter().flatten())
}

/// Refuses an end formula set beside a glue that is as it was.
pub(super) fn check_end_formula(pair: &Pair<'_>, connector: bool) -> Result<(), WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // The formula of a connector's end cell is the glue's: it changes when the glue does, and then the connection says so. A formula set on an end with the glue as it was is not written (the file
    // would rebuild the end from its glue), so it is refused in words and not dropped. **An end is judged by its own glue**: the other end of a connector whose one end was glued anew keeps the
    // rule. An end that no element glues (it is free, or a guide holds it) has the formula the model gives it, which is DiaCraft's data ([`rebuilt_ends`]).
    if connector {
        let held: Vec<&&'static str> = END_PAIRS
            .iter()
            .zip(pair.glue.iter().zip(pair.glued))
            .filter(|(_, (glue, glued))| glue.is_none() && *glued)
            .flat_map(|(cells, _)| cells.iter())
            .collect();
        if !own::pose_extras_same(&b.sheet, &d.sheet, held) {
            return Err(WriteError::Unsupported(WORDS_END_FORMULA));
        }
    }
    Ok(())
}

/// The cells of the ends of a connector whose glue the model changed (`glue`: the begin's, then the end's) that the file's glue rebuilds, so that nothing of them is carried: for an end
/// glued to a connection point, a cell holding the formula the reader gives an end glued there ([`crate::read::glue_formula`]); for an end glued to the whole of a shape or to nothing,
/// a plain value; in either case with no error, no attribute of its own and no content beside the value. A cell that is otherwise (a formula of the person's own) is carried as before.
fn rebuilt_end_cells(sheet: &diacraft_doc::Sheet, glue: &[Option<Option<GlueTo>>; 2]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (cells, now) in END_PAIRS.iter().zip(glue) {
        let Some(now) = now else { continue };
        for name in cells {
            let Some(cell) = sheet.cell(name) else { continue };
            let plain = cell.error.is_none() && cell.raw.is_empty() && cell.extra.is_none();
            let formula_ok = match now {
                Some(GlueTo { target, part, .. }) if *part >= 100 => {
                    cell.formula.text() == Some(crate::read::glue_formula(*target, *part - 100).as_str())
                }
                _ => matches!(cell.formula, diacraft_doc::FormulaSlot::Absent),
            };
            if plain && formula_ok {
                out.push(*name);
            }
        }
    }
    out
}

/// The cells the file's glue rebuilds, the glue onto new shapes, and the delta without the rebuilt cells.
pub(super) fn rebuilt_ends(
    pair: &Pair<'_>,
    connector: bool,
    delta: Option<own::Tier2Delta>,
) -> (Vec<&'static str>, Vec<Glue>, Option<own::Tier2Delta>) {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if !connector {
        return (Vec::new(), Vec::new(), delta);
    }
    // An end no element glues whose formula changed is one whose glue went, whatever held it: a plain place is the element's, and a formula rides in DiaCraft's data.
    let changed = |cells: &[&'static str; 2]| !own::pose_extras_same(&b.sheet, &d.sheet, cells);
    let mut ends = pair.glue;
    for ((end, glued), cells) in ends.iter_mut().zip(pair.glued).zip(&END_PAIRS) {
        if !glued && changed(cells) {
            *end = Some(None);
        }
    }
    // **What the file's glue rebuilds is not carried**: the cells of an end that is glued to a point by the formula the reader gives it, or glued to no point (or to none)
    // and a plain place, are what the reader makes of the glue and the end's place written in the file. A copy in DiaCraft's extension would name a shape by the `ID` it has in the
    // session, which the file may number otherwise, so it is left out of what an edit carries and out of what the style carried before.
    let rebuilt: Vec<&'static str> = rebuilt_end_cells(&d.sheet, &ends);
    let mut carried = delta.unwrap_or_default();
    for (cells, glued) in END_PAIRS.iter().zip(pair.glued) {
        for name in cells.iter().filter(|name| !glued && !rebuilt.contains(name) && !own::pose_extras_same(&b.sheet, &d.sheet, [*name])) {
            let key = diacraft_doc::CellName::new(name);
            own::carry(&mut carried, &key, d.sheet.cells.get(&key));
        }
    }
    for name in &rebuilt {
        carried.cells.remove(*name);
        carried.removed_cells.retain(|n| n != name);
    }
    (rebuilt, glued_onto_new(pair), (!carried.is_empty()).then_some(carried))
}

/// Refuses a group whose own turn is not a number, or whose face and turn cells are refused.
pub(super) fn check_group_turn(pair: &Pair<'_>, group: bool) -> Result<(), WriteError> {
    // A group's own text is written in its face (`face_edit`): `own::shape_change` gives a group no text edit. A turn or a flip of a group of the file is written (the bullet on flips item
    // 5): its members are written by their kinds, as any shape whose page pose changed is, and the group's entry's `turn` follows.
    if group {
        let words = WriteError::Unsupported("a position, size or turn cell that is not a number");
        pair.base.own_turn.ok_or(words.clone())?;
        pair.doc.own_turn.ok_or(words)?;
    }
    Ok(())
}

/// Refuses a change to a group's own data, whose key is its name.
pub(super) fn check_group_key(group: bool, delta: &Option<own::Tier2Delta>) -> Result<(), WriteError> {
    // A group's own data (its cells beyond what the markup says) belongs in DiaCraft's document file, keyed by the page and the group's `draw:name` and number: the file's
    // entries are made from the model, so a change to it is the file's, and no edit of the group's element. **Its name is the key**, and a change to it is not written (the entry is found by it,
    // and the element's `draw:name` is not regenerated for a group): refused in words.
    if group && delta.as_ref().is_some_and(|d| d.fields) {
        return Err(WriteError::Unsupported(WORDS_GROUP_NAME));
    }
    Ok(())
}

/// Refuses a change to the frame cells of a group that is not a move or a resize.
pub(super) fn check_group_frame(pair: &Pair<'_>, group: bool, delta: &Option<own::Tier2Delta>) -> Result<(), WriteError> {
    let b = pair.base.shape;
    // A group's frame cells are what the reader rebuilds from the box of its members: no entry of the document file carries them (`ext::docfile::GROUP_FRAME`), so a change of one that is more
    // than a move or a resize (the place of the pin in the box given as a number, a formula set on a frame cell) would be written nowhere and read back as the box's centre, with the save saying
    // nothing: refused in words, as the turn of a group is. (A turn cell the model gained at 0 is the turn the file's group has: it is no pin, and is not refused here.)
    // **A move carries a formula of the pin with it, as on any other shape**: an undone fit of the page to its drawing brings back the formula that the file saved
    // after the fit holds no more. The frame has moved when its place on the page, its pin less its local pin, is not the file's.
    let place = |sheet: &diacraft_doc::Sheet| {
        let at = |name| own::cell_number(sheet, name).unwrap_or_default();
        [at("PinX") - at("LocPinX"), at("PinY") - at("LocPinY")]
    };
    let carried = group && place(&b.sheet).iter().zip(place(&pair.doc.shape.sheet)).any(|(was, now)| !same(*was, now));
    if group && delta.as_ref().is_some_and(|d| elements::groups::frame_cell_edited(&b.sheet, d, pair.moved, carried)) {
        return Err(WriteError::Unsupported(WORDS_GROUP_PIN));
    }
    Ok(())
}

/// A group's own outline is not an edit of its element.
pub(super) fn group_outline(group: bool, geo: Option<own::GeoEdit>) -> Option<own::GeoEdit> {
    // **A group's own outline is no edit of its element**: a `draw:g` holds no geometry, and the group's `Geometry` sections are its own data, which its entry in
    // DiaCraft's document file carries from the model, as it carries the rest of the group's sections. A resize of a group that draws a figure of its own (a face's disc, a cylinder's body,
    // a ribbon's panel) changes that figure's values, which reached `Editor::outline` with the group's element and were refused there. A modifier's change is left as it was, and its
    // members' outlines are their own elements' edits, as before.
    if group { geo.filter(|g| !g.modifiers.is_empty()).map(|g| own::GeoEdit { outline: false, ..g }) } else { geo }
}

/// An outline the file's path does not give back rides in DiaCraft's data.
pub(super) fn carried_outline(
    pair: &Pair<'_>,
    geo: &Option<own::GeoEdit>,
    delta: Option<own::Tier2Delta>,
    work: &mut WriteWork,
) -> Option<own::Tier2Delta> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // **An outline the file's path does not give back rides in DiaCraft's data**: a custom shape's section a formula hides or a coordinate a formula gives is written as the
    // path its values draw, and its sections are carried, formulas and all.
    // Nor can a polygon's or a polyline's points, or a path, say a flag or a formula of their rows. (A segment's frame is carried whole where it is written.)
    let lost = |element: &str| match element {
        "custom-shape" => !elements::geometry::file_outline(&d.sheet).is_ok_and(|(_, reader)| reader),
        "polygon" | "polyline" | "path" => d.sheet.cell("BeginX").is_none() && !elements::geometry::plain_form::plain_form(&d.sheet, element),
        _ => false,
    };
    // (A line with no end is written by where it stands on the page, which is not asked here: its rows ride, as any the path does not give back. An outline the save cannot write is refused there.)
    if geo.as_ref().is_some_and(|g| g.outline) && elements::shapes::AsRead::of(b).is_ok_and(|read| lost(&read.element)) {
        let mut carried = delta.unwrap_or_default();
        own::geometry_into_delta(&b.sheet, &d.sheet, &mut carried, &mut work.cells_compared);
        (!carried.is_empty()).then_some(carried)
    } else {
        delta
    }
}

/// The flips of a line or a connector ride in DiaCraft's data.
pub(super) fn line_flips(pair: &Pair<'_>, one_d: bool, delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // **The flips of a line or a connector are not written** (its ends say where it is): a change of them rides in DiaCraft's data, which the reader gives back (the bullet on flips, item 4).
    if one_d { with_segment_flips(&b.sheet, &d.sheet, delta) } else { delta }
}

/// Whether a fixed-route segment lost an end's glue.
pub(super) fn fixed_unglued(pair: &Pair<'_>) -> bool {
    let b = pair.base.shape;
    // A segment of the fixed geometry's route style (16) that lost an end's glue is a change even when no cell of it did (the shape it was glued to was deleted: the end keeps the place it had):
    // the file may hold it as a polyline, whose glue DiaCraft's data carries, and that edit takes it out (`Tier2Edit::unglued`). For any other it is an edit that writes nothing.
    pair.glue.iter().any(|end| matches!(end, Some(None))) && b.sheet.cell("ShapeRouteStyle").and_then(|c| c.value.as_ref()?.number()) == Some(16.0)
}

/// The connection points the model changed, as glue points of the file.
pub(super) fn changed_glue_rows(pair: &Pair<'_>, (one_d, connector, group): (bool, bool, bool), work: &mut WriteWork) -> Option<PointsEdit> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // The connection points the model changed, as glue points of the file.
    // (A connector's points are carried in DiaCraft's data, LibreOffice dropping the glue points of a `draw:connector`; a `draw:line` keeps them.)
    if group || (one_d && connector) {
        None
    } else {
        points_edit((b, pair.base.own_turn.unwrap_or(PageTurn::NONE)), (d, pair.doc.own_turn.unwrap_or(PageTurn::NONE)), &mut work.cells_compared)
    }
}

/// The connection rows of a shape whose pose changed ride in DiaCraft's data.
pub(super) fn connection_rows(
    pair: &Pair<'_>,
    (one_d, group): (bool, bool),
    delta: Option<own::Tier2Delta>,
    work: &mut WriteWork,
) -> Option<own::Tier2Delta> {
    let d = pair.doc.shape;
    // **The connection points of a shape whose pose changed ride in DiaCraft's data where its markup would give them back elsewhere** ([`connection_rows_ride`]): the
    // `Connection` section whole, as an edit of a row is carried (the glue rows), so that a read with DiaCraft's data has the rows the session has.
    if !group && !one_d && connection_rows_ride(pair, &mut work.cells_compared) {
        let mut carried = delta.unwrap_or_default();
        for section in d.sheet.sections.iter().filter(|s| s.name.as_str() == "Connection") {
            if !carried.sections.iter().any(|s| s.name == section.name && s.ix == section.ix) {
                carried.sections.push(Arc::clone(section));
            }
        }
        Some(carried)
    } else {
        delta
    }
}

/// The shape's extrusion and the cells it shows it by, with the delta's side edit.
pub(super) fn extrusion_edit(
    pair: &Pair<'_>,
    (one_d, group): (bool, bool),
    delta: Option<own::Tier2Delta>,
    work: &WriteWork,
) -> (Option<own::Tier2Delta>, Extrusion) {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // **A bevel or a turn is judged by what the shape shows**: its own cells, or its theme's, master's or style sheet's, which can change while no cell of the shape does.
    // A line, a dimension line and a group's face are written with no extrusion: their effect cells are DiaCraft's data only.
    let key = (pair.page.id, pair.doc.id);
    let inherited = work.shown.contains_key(&key);
    let shown = work.shown.get(&key).map_or_else(|| Arc::clone(&d.sheet), Arc::clone);
    let shown_before = work.shown_before.get(&key).map_or_else(|| Arc::clone(&b.sheet), Arc::clone);
    let extrusion = (!one_d && !group).then(|| splice::shapes::extrude::edit_of((&b.sheet, &shown_before), (&d.sheet, &shown))).flatten();
    let delta = splice::shapes::extrude::with_sides(delta, extrusion, b, d);
    (delta, Extrusion { edit: extrusion, shown, shown_before, inherited })
}

/// Whether nothing changed that the save writes.
pub(super) fn unchanged(pair: &Pair<'_>, parts: &ShapeParts) -> bool {
    matches!(parts.frame, FrameChange::None)
        && parts.route.is_none()
        && parts.style.is_none()
        && parts.text.is_none()
        && parts.geo.is_none()
        && parts.delta.is_none()
        && parts.alt.is_none()
        && parts.glue_rows.is_none()
        && !parts.fixed_unglued
        && parts.onto.is_empty()
        // (A place that took the formula of an end is no other place: the formula is taken out of what the style carries.)
        && !(pair.in_file && !parts.rebuilt.is_empty())
        && !pair.stamp
        && !line_place_edited(pair)
        && !words_moved(pair)
        // (A text that only DiaCraft's data holds changes there, with nothing to write in the markup.)
        && !(words_in_data_only(pair) && pair.base.shape.text != pair.doc.shape.text)
        // (The perspective's viewpoint moves with a size, which is a change of the frame above.)
        && matches!(parts.extrusion, None | Some(ExtrusionEdit::Viewpoint))
}

/// The pin and the turn of a line or a connector in a group that its ends do not say, which DiaCraft's data holds; `None` for any other shape.
fn member_line(node: &Node<'_>) -> Option<LinePlace> {
    (own::is_segment(node.shape) && node.home != Home::Page).then(|| LinePlace::of(&node.shape.sheet)).flatten()
}

/// Whether [`member_line`] changed: such a pin was edited, or the line was moved, or put into a group or taken out of one.
fn line_place_edited(pair: &Pair<'_>) -> bool {
    !LinePlace::unchanged(member_line(pair.base), member_line(pair.doc))
}

/// Whether the shape is a picture that was given its first text, or lost its last.
fn words_moved(pair: &Pair<'_>) -> bool {
    picture_words::in_image(pair.base.shape) != picture_words::in_image(pair.doc.shape)
}

/// The tier 2 edit of the shape and the ends of a dimension line.
fn tier2_edit(pair: &Pair<'_>, parts: &mut ShapeParts) -> Option<own::Tier2Edit> {
    let d = pair.doc.shape;
    // Only a shape that carries tier 2 in the file, or whose edit adds some, has the extension looked at: the edit of any other costs what it did.
    // A copy has no tier 2 of its own: an edit that adds some gives it one, and an edit of its style (which names the style of the shape it is a copy of) gives it
    // a style that does not repeat the other shape's `ID` and data.
    let copy_edit = pair.copy && (parts.delta.is_some() || parts.style.is_some() || parts.text.is_some());
    // A shape written again for its flips may carry something the new markup does not say (`write::flip`), which the plan puts in: the edit of its data is there for it. **So does a callout or a
    // 3-D scene that is turned**: its frame is written upright, and the turn is DiaCraft's data.
    let turned_in_data =
        parts.flip.as_ref().is_some_and(Flip::turned) && elements::shapes::AsRead::of(pair.base.shape).is_ok_and(|read| read.turns_in_data());
    let flipped = parts.flip.as_ref().is_some_and(Flip::changed) || turned_in_data;
    // An extrusion written from values the shape takes from elsewhere gives it data, for the record.
    let recorded = parts.inherited && parts.extrusion.is_some();
    let delta = parts.delta.take();
    let onto = std::mem::take(&mut parts.onto);
    let text_end = last_break::is_in_data(pair, parts.text.as_ref());
    let rebuilt = std::mem::take(&mut parts.rebuilt);
    (delta.is_some()
        || pair.in_file
        || copy_edit
        || flipped
        || pair.stamp
        || parts.shadow
        || recorded
        || text_end
        || !onto.is_empty()
        || line_place_edited(pair)
        || words_moved(pair))
    .then(|| own::Tier2Edit {
        id: pair.doc.id,
        copy: pair.copy,
        model: Arc::new(d.clone()),
        delta: delta.unwrap_or_default(),
        stale: pair.stale.to_vec(),
        outline: own::OutlineWrite::of(parts.geo.as_ref()),
        natives: pair.natives.clone(),
        unglued: [false; 2],
        onto,
        glue_now: pair.glue_now.clone(),
        rebuilt,
        line_place: member_line(pair.doc),
        image_words: picture_words::in_image(pair.doc.shape),
        text_end,
        retext: parts.text.is_some(),
        stamp: pair.stamp,
        extruded: Vec::new(),
        record: None,
        shadow: parts.shadow,
    })
}

/// A dimension line written in its other order keeps its ends in DiaCraft's data.
fn dimension_ends(pair: &Pair<'_>, frame: &FrameChange, tier2: &mut Option<own::Tier2Edit>) {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // A dimension line of the page written from its second point to its first holds its ends in DiaCraft's data; one written in their own order holds none (the bullet on flips, item 6).
    // (A member of a group is measured as its markup says, whatever is carried.)
    if let Some(edit) = tier2.as_mut().filter(|_| matches!(frame, FrameChange::Ends(_)) && crate::read::is_dimension_line(&b.sheet)) {
        let other_order = pair.doc.parent.is_none() && own::page_flips(&d.sheet, pair.doc.outer_turn).is_some_and(|(x, y)| x != y);
        for name in END_PAIRS.into_iter().flatten() {
            if other_order {
                let key = diacraft_doc::CellName::new(name);
                own::carry(&mut edit.delta, &key, d.sheet.cells.get(&key));
            } else {
                edit.rebuilt.push(name);
            }
        }
    }
}

/// The finished shape difference.
pub(super) fn finish(pair: &Pair<'_>, mut parts: ShapeParts) -> ShapeDiff {
    parts.tier2 = tier2_edit(pair, &mut parts);
    dimension_ends(pair, &parts.frame, &mut parts.tier2);
    ShapeDiff {
        ord: pair.doc.ord,
        id: pair.doc.id,
        one_d: parts.one_d,
        connector: parts.connector,
        group: parts.group,
        frame: parts.frame,
        route: parts.route,
        file_route: parts.file_route,
        style: parts.style,
        text: parts.text,
        geo: parts.geo,
        alt: parts.alt,
        tier2: parts.tier2,
        turned_glue: None,
        layer: None,
        sheet: Arc::clone(&pair.doc.shape.sheet),
        outer: pair.doc.outer,
        glue_rows: parts.glue_rows,
        flip: parts.flip,
        extrusion: parts.extrusion,
        shown: parts.shown,
        shown_before: parts.shown_before,
        inherited: parts.inherited,
    }
}
