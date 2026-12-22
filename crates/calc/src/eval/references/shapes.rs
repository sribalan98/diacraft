//! Finding a shape by `ID` or by name without walking the part for each lookup.
//!
//! A formula's `Sheet.<id>!` and `<name>!` reach a shape of the same page. `Document::find_shape` walks the whole part for each call,
//! which is a quadratic bill for a page of many shapes each naming another, so the evaluator keeps an index per part, built the first
//! time a lookup needs it, with an explicit stack (a part is nested at most [`MAX_SHAPE_DEPTH`](diacraft_doc::MAX_SHAPE_DEPTH) deep, and nothing here recurses).
//!
//! A level of shapes (the top of a part, or the members of a group) is listed once for its names and, in the same pass, for the shapes with no name of their own that are
//! instances of a master: those answer to `<stem>.<ID>`, found in a map of the master's stem and the shape's `ID`.

mod peer_level;
mod places;
mod shape_index;

pub(crate) use peer_level::PeerLevel;
pub(crate) use places::Places;
pub(crate) use shape_index::ShapeIndex;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Master, ShapeList};

/// How many shapes are walked between two charges.
const CHARGE_EVERY: usize = 1024;

/// A charge for work done in lumps: `true` to go on, `false` when the budget is spent and the work ends.
pub(crate) type Charge<'a> = &'a mut dyn FnMut(usize) -> bool;

/// What an instance's master is called in a formula: its `NameU`, or its `Name` when it has no `NameU`, and where that name ends in a point and the master's own `ID`, what stands
/// before the point (`Ring.4` of `ID` 4 is `Ring`). A master's `Name` that differs from its `NameU` is not looked at.
pub fn master_stem(master: &Master) -> Option<Arc<str>> {
    let name = master.name_u.as_ref().or(master.name.as_ref())?;
    let own = format!(".{}", master.id);
    Some(match name.strip_suffix(own.as_str()).filter(|stem| !stem.is_empty()) {
        Some(stem) => Arc::from(stem),
        None => Arc::clone(name),
    })
}

/// Builds the name table of one level of shapes (the top level of a part, or the members of a group). Each shape is a step, charged as
/// [`ShapeIndex::build`] charges; a refused charge ends the walk. `stem_of` gives the stem of a master by its `ID` (see [`master_stem`]); it is asked once for each shape that has
/// no name and a master.
pub(crate) fn peer_names(level: &ShapeList, stem_of: &mut dyn FnMut(u32) -> Option<Arc<str>>, charge: Charge<'_>) -> PeerLevel {
    let mut listed = PeerLevel::default();
    let mut uncharged = 0usize;
    for at in 0..level.len() {
        let Some(shape) = level.get(at) else { continue };
        let Ok(place) = u32::try_from(at) else { break };
        uncharged += 1;
        if uncharged >= CHARGE_EVERY {
            if !charge(uncharged) {
                return listed;
            }
            uncharged = 0;
        }
        if shape.del {
            continue;
        }
        let Some(name) = shape.name_u.clone().or_else(|| shape.name.clone()) else {
            // A shape with neither name is an instance when it names a master; its stem and `ID` find it.
            if let Some(stem) = shape.master.and_then(&mut *stem_of) {
                listed.nameless.entry(stem).or_default().entry(shape.id).or_insert(place);
            }
            continue;
        };
        let names = &mut listed.names;
        match names.get_mut(&name) {
            None => {
                names.insert(name, Places::One(place));
            }
            Some(Places::Many { by_id, .. }) => {
                by_id.entry(shape.id).or_insert(place);
            }
            Some(slot) => {
                // The second shape of this name: the first one's `ID` joins the table, then this one's.
                let Places::One(first) = *slot else { continue };
                let first_id = usize::try_from(first).ok().and_then(|f| level.get(f)).map(|s| s.id);
                let mut by_id = HashMap::new();
                if let Some(id) = first_id {
                    by_id.insert(id, first);
                }
                by_id.entry(shape.id).or_insert(place);
                *slot = Places::Many { first, by_id };
            }
        }
    }
    if uncharged > 0 {
        charge(uncharged);
    }
    listed
}
