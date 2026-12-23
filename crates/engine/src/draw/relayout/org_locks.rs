//! What the org chart's page-wide changes ask before they write positions: a locked layer and, for a position they would make again, its `LockDelete`.

use std::collections::HashMap;

use diacraft_doc::Document;

use super::org::Position;
use super::org_group::{self, Form};
use crate::draw::protect::{self, Lock};
use crate::draw::{Problem, delete_shapes, layers};
use crate::stencil::{self, MasterSpec};

/// Refuses, in words, a change that would write one of the shapes `named` of page `page` that is on a locked layer. `of_member` names the group position of each member among
/// them, and the words say so.
pub(super) fn refuse_locked(doc: &Document, page: u32, named: &[u32], of_member: &HashMap<u32, u32>) -> Result<(), Problem> {
    let Some((id, layer)) = layers::first_locked(doc, page, named)? else { return Ok(()) };
    let words = layers::locked_words(id, &layer);
    Err(Problem::bad(match of_member.get(&id) {
        Some(group) => format!("{words} (shape {id} is a member of position {group})"),
        None => words,
    }))
}

/// Deletes the connectors `links`, which a new link of a position takes the place of, once none of them is on a locked layer.
pub(super) fn delete_links(doc: &mut Document, page: u32, links: &[u32]) -> Result<(), Problem> {
    refuse_locked(doc, page, links, &HashMap::new())?;
    if !links.is_empty() {
        delete_shapes(doc, page, links)?;
    }
    Ok(())
}

/// The `ID`s of the positions of `moves` whose master is not the one they wear now: the ones a change would make again.
fn remade_positions(doc: &mut Document, page: u32, moves: &[(Position, &'static MasterSpec)]) -> Result<Vec<u32>, Problem> {
    let units = stencil::Units::of_page(doc, page);
    let mut remade = Vec::new();
    for (position, spec) in moves {
        let master = stencil::ensure_master_in(doc, spec, units)?;
        if doc.shape(&position.at).and_then(|shape| shape.master) != Some(master) {
            remade.push(position.id);
        }
    }
    Ok(remade)
}

/// Refuses, in words, a change before it makes again any position of `moves` (a position and the master it would take) whose `LockDelete` is on, since its members are deleted
/// and made again. A change that makes none again deletes none and is not refused.
pub(super) fn refuse_remake_deletes(doc: &mut Document, page: u32, moves: &[(Position, &'static MasterSpec)]) -> Result<(), Problem> {
    let remade = remade_positions(doc, page, moves)?;
    let (_, barred) = protect::split_own(doc, page, &remade, Lock::Delete)?;
    if barred.is_empty() { Ok(()) } else { Err(protect::refusal(&barred, "changed")) }
}

/// Refuses, in words, a change of family before it makes again any position of `moves` (a position and the master it would take). The change is refused whole when a position of
/// the chart, or a member of one, is on a locked layer (the layout that follows may move any of them), or when a position it would make again has `LockDelete` on, since its
/// members are deleted and made again. A change that makes none again writes none and is not refused.
pub(super) fn refuse_remake(doc: &mut Document, page: u32, positions: &[Position], moves: &[(Position, &'static MasterSpec)]) -> Result<(), Problem> {
    if remade_positions(doc, page, moves)?.is_empty() {
        return Ok(());
    }
    let mut of_member = HashMap::new();
    let mut named: Vec<u32> = positions.iter().map(|p| p.id).collect();
    for position in positions.iter().filter(|p| org_group::form(doc, &p.at) == Form::Group) {
        for member in &org_group::parts(doc, &position.at).members {
            of_member.insert(member.id, position.id);
            named.push(member.id);
        }
    }
    refuse_locked(doc, page, &named, &of_member)?;
    refuse_remake_deletes(doc, page, moves)
}
