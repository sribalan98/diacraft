//! Joining layers by name: the page's layer that a name stands for, made where the page has none, and the join of a shape dropped from a stencil or from the
//! Document Stencil, and of each of its members, to the layers its master shape lists. A list of layers is not taken from the master,
//! so the drop writes it.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, CellEdit, Document, Resolver, ShapeRef, SheetRef, Value};

use super::rows::row_ix;
use super::{Layer, MAX_LAYERS, MemberBudget, Settings, key, member_text, new_layer, read_layers, shape_layers_worked};
use crate::draw::page::written::write_joined;
use crate::draw::worked::Worked;
use crate::draw::{Problem, below, require_shape_indexed, write_cells};
use crate::text::shown;

/// The most layer names one [`join_named`] call reads: a master names two at most, and a list past this is cut.
const MAX_JOINED_NAMES: usize = 16;

/// The cells of the layers a join made: written, and what reads them is still to be worked out.
pub(super) type Made = Vec<(SheetRef, CellAddr)>;

/// The number of the page's layer that `name` names (the exact name first, then `Name` or `NameUniv` in any letter case), made with a new layer's values where the page has none;
/// the cells of a layer made are added to `made`. `None` where `who` does not join it, with words in `passed` that say why: the layer is locked, or the page takes no
/// layer of that name.
pub(super) fn layer_for(
    doc: &mut Document,
    page: u32,
    table: &mut Vec<Layer>,
    name: &str,
    who: &str,
    made: &mut Made,
    passed: &mut Vec<String>,
) -> Result<Option<u32>, Problem> {
    let name = name.trim();
    let found = table
        .iter()
        .find(|l| l.name == name)
        .or_else(|| table.iter().find(|l| l.name.eq_ignore_ascii_case(name) || l.name_univ.eq_ignore_ascii_case(name)));
    match found {
        Some(layer) if layer.lock => {
            passed.push(format!("layer \"{}\" is locked, and a locked layer takes no new shape: {who} is not on it", shown(&layer.name, 64)))
        }
        Some(layer) => return Ok(Some(layer.ix)),
        None => match new_layer(doc, page, &Settings { name: Some(name.to_owned()), ..Settings::default() }).and_then(|(ix, rows)| {
            let cells: Made = rows.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
            write_cells(doc, rows).map(|()| (ix, cells))
        }) {
            Ok((ix, cells)) => {
                made.extend(cells);
                *table = read_layers(doc, page)?;
                return Ok(Some(ix));
            }
            Err(problem) => passed.push(format!("{who} is not on the layer \"{}\": {}", shown(name, 64), problem.message)),
        },
    }
    Ok(None)
}

/// Puts the shape `id` of `page` on the page's layers named `names`, as well as the layers it is on: what a drop of a master that names layers does.
///
/// * A name is matched with the page's layers in any letter case (the exact name first), by `Name` or `NameUniv`; a layer the page lacks is made with a new layer's values.
/// * A locked layer takes no new member: it is passed over. So is a name a layer cannot have and a layer a full table has no room for.
/// * With nothing to join, nothing is written, so a caller's [`join_active`] still puts a shape with no list on the active layers.
///
/// → words for each name passed over, which a command tells; nothing fails for them. A shape that is not on the page is refused.
pub(crate) fn join_named(doc: &mut Document, page: u32, id: u32, names: &[&str]) -> Result<Vec<String>, Problem> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let at = require_shape_indexed(doc, page, id)?;
    let mut table = read_layers(doc, page)?;
    let mut wanted: BTreeSet<u32> = BTreeSet::new();
    let (mut made, mut passed) = (Made::new(), Vec::new());
    let who = format!("shape {id}");
    for name in names.iter().take(MAX_JOINED_NAMES) {
        wanted.extend(layer_for(doc, page, &mut table, name, &who, &mut made, &mut passed)?);
    }
    if wanted.is_empty() {
        return Ok(passed);
    }
    let Some(shape) = doc.shape(&at) else { return Err(Problem::failed("the shape went away")) };
    let sheet = || SheetRef::Shape(at.clone());
    let held: BTreeSet<u32> = shape_layers_worked(&Worked::new(doc), sheet, shape, &mut MemberBudget::default())?.into_iter().collect();
    let mut writes = Vec::new();
    if shape.sheet.cell("LayerMember").is_none() || !wanted.is_subset(&held) {
        let next: BTreeSet<u32> = held.union(&wanted).copied().collect();
        writes.push((SheetRef::Shape(at), CellAddr::direct("LayerMember"), CellEdit::Value(Value::from_text(&member_text(&next)))));
    }
    write_joined(doc, page, made, writes)?;
    Ok(passed)
}

/// Puts the new instance `id` of `page`, and every shape below it, on the page's layers named as those its master shape lists, in one write → words for what was passed over, one
/// for each name. A shape that has a list of its own keeps it.
pub(crate) fn join_master_layers(doc: &mut Document, page: u32, id: u32) -> Result<Vec<String>, Problem> {
    let asked = listed_by_masters(doc, page, id)?;
    if asked.is_empty() {
        return Ok(Vec::new());
    }
    let mut table = read_layers(doc, page)?;
    let (mut made, mut passed, mut writes) = (Made::new(), Vec::new(), Vec::new());
    // A name passed over once is not asked for again: one word for a locked layer, however many members name it.
    let mut not_joined = BTreeSet::new();
    for (at, names) in asked {
        let mut on = BTreeSet::new();
        for name in names.iter().take(MAX_JOINED_NAMES) {
            if not_joined.contains(name) {
                continue;
            }
            match layer_for(doc, page, &mut table, name, "the new shape", &mut made, &mut passed)? {
                Some(ix) => {
                    on.insert(ix);
                }
                None => {
                    not_joined.insert(name.clone());
                }
            }
        }
        if !on.is_empty() {
            writes.push((SheetRef::Shape(at), CellAddr::direct("LayerMember"), CellEdit::Value(Value::from_text(&member_text(&on)))));
        }
    }
    write_joined(doc, page, made, writes)?;
    Ok(passed)
}

/// For the instance `id` of `page` and every shape below it that has no list of its own: the layers its master shape lists, by the names the master's table gives their numbers.
/// A shape whose master shape lists none, or has no master shape, is left out.
fn listed_by_masters(doc: &Document, page: u32, id: u32) -> Result<Vec<(ShapeRef, Vec<String>)>, Problem> {
    let top = require_shape_indexed(doc, page, id)?;
    let mut shapes = below(doc, &top);
    shapes.insert(0, top);
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let mut budget = MemberBudget::default();
    let mut tables: BTreeMap<u32, BTreeMap<u32, String>> = BTreeMap::new();
    let mut asked = Vec::new();
    for at in shapes {
        if doc.shape(&at).is_none_or(|shape| shape.sheet.cell("LayerMember").is_some()) {
            continue;
        }
        let Ok(Some(step)) = res.master_step(&at) else { continue };
        let Some(of) = doc.shape(&step.shape) else { continue };
        let listed = shape_layers_worked(&worked, || SheetRef::Shape(step.shape.clone()), of, &mut budget)?;
        if listed.is_empty() {
            continue;
        }
        let table = tables.entry(step.master).or_insert_with(|| row_names(&res, &worked, step.master));
        let names: Vec<String> = listed.iter().filter_map(|ix| table.get(ix).cloned()).collect();
        if !names.is_empty() {
            asked.push((at, names));
        }
    }
    Ok(asked)
}

/// The names of the rows of the `Layer` section of master `master`, by row number: `NameUniv`, or `Name` where that is empty.
fn row_names<'a>(res: &Resolver<'a>, worked: &Worked<'a>, master: u32) -> BTreeMap<u32, String> {
    let (sheet, section) = (SheetRef::Master(master), key());
    let Some(Ok(rows)) = res.effective_rows_within(&sheet, &section, MAX_LAYERS) else { return BTreeMap::new() };
    rows.iter()
        .filter_map(|row| {
            let look = worked.row(&sheet, &section, row);
            let name = ["NameUniv", "Name"].into_iter().filter_map(|cell| look.text(cell)).find(|name| !name.trim().is_empty())?;
            Some((row_ix(row)?, name))
        })
        .collect()
}
