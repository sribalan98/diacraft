//! Pass 1 of reading a page: the shape walk, the group bindings, the taken ids and the numbering.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::El;

use super::{
    Cx, Kindof, Met, Numbered, Placed, connector_seen, face_of_element, glue_flipped, holds_shapes, lists_own_glue, placed_by_data, shape_kind,
    style_dia,
};
use crate::error::{LimitKind, OdgError};
use crate::ext::docfile::{Binding, PageGroups};
use crate::read::Reader;
use crate::read::values::names::{Names, Ns};

/// What the walk of a page's shape elements finds.
pub(super) struct Walked<'t> {
    pub(super) order: Vec<Met<'t>>,
    pub(super) group_names: HashMap<&'t str, u32>,
    pub(super) by_name: HashMap<&'t str, usize>,
    pub(super) flipped: HashSet<usize>,
    pub(super) own: HashSet<usize>,
    pub(super) seen: Vec<super::super::onto::Seen<'t>>,
    pub(super) placed: HashMap<usize, Placed>,
    pub(super) terms: usize,
    faced: HashSet<usize>,
}

/// One step of the walk's stack: an element, whether its parent is modelled and the group it is a member of, or the namespace mark to leave.
enum Step<'e> {
    Enter(&'e El, bool, Option<usize>),
    Leave(usize),
}

/// The children of `el` as steps, in document order.
fn children<'t>(el: &'t El, modelled: bool, parent: Option<usize>) -> Vec<Step<'t>> {
    let mut kids: Vec<Step<'t>> = el.elements().map(|k| Step::Enter(k, modelled, parent)).collect();
    kids.reverse();
    kids
}

/// Every drawing shape element of the page, in pre-order, with the `ID` it asks for, its kind and, for a group, its name and number.
pub(super) fn walk_page<'t>(r: &mut Reader, cx: &Cx<'_>, names: &mut Names<'t>, page: &'t El) -> Result<Walked<'t>, OdgError> {
    // The walk keeps its own stack of (element, declarations to undo): no input makes it recurse.
    let mut state = Walked {
        order: Vec::new(),
        group_names: HashMap::new(),
        by_name: HashMap::new(),
        flipped: HashSet::new(),
        own: HashSet::new(),
        seen: Vec::new(),
        placed: HashMap::new(),
        terms: 0,
        faced: HashSet::new(),
    };
    let mut stack: Vec<Step<'t>> = children(page, true, None);
    while let Some(step) = stack.pop() {
        match step {
            Step::Leave(n) => names.leave(n),
            Step::Enter(el, parent_modelled, parent) => {
                enter_element(r, cx, names, el, (parent_modelled, parent), &mut state, &mut stack)?;
            }
        }
    }
    Ok(state)
}

/// One shape element's entry in the walk's order.
fn enter_element<'t>(
    r: &mut Reader,
    cx: &Cx<'_>,
    names: &mut Names<'t>,
    el: &'t El,
    (parent_modelled, parent): (bool, Option<usize>),
    state: &mut Walked<'t>,
    stack: &mut Vec<Step<'t>>,
) -> Result<(), OdgError> {
    r.saw_element();
    let mark = names.enter(el);
    let Some(kind) = shape_kind(names, el) else {
        names.leave(mark);
        return Ok(());
    };
    let most = r.limits.max_shapes_per_page.min(diacraft_doc::MAX_SHAPES_PER_PAGE);
    if state.order.len() >= most {
        return Err(OdgError::Limit { kind: LimitKind::ShapesInAPage, max: most as u64 });
    }
    let attrs = names.attrs(el);
    let key = el as *const El as usize;
    let modelled = parent_modelled && !matches!(kind, Kindof::Kept(_));
    if kind == Kindof::Connector && modelled {
        state.seen.push(connector_seen(names, el, key, &attrs));
    }
    if let Some(id) = attrs.peek(Ns::Xml, "id").or_else(|| attrs.peek(Ns::Draw, "id")) {
        state.by_name.entry(id).or_insert(key);
        // Only a shape a connector can name is asked how its glue points are numbered.
        if modelled && glue_flipped(r, cx, names, el, kind, &attrs, &mut state.terms) {
            state.flipped.insert(key);
        }
        if modelled && let Some(found) = placed_by_data(r, cx, names, el, kind, &attrs, &mut state.terms)? {
            state.placed.insert(key, found);
        }
    }
    // A group's own style carries none of DiaCraft's data: its `ID` is what the document file says of it, when it says anything, and that is told once
    // the walk has counted the groups of each name.
    let (id, group, marked) = if kind == Kindof::Group {
        let name = attrs.peek(Ns::Draw, "name").unwrap_or_default();
        let count = state.group_names.entry(name).or_insert(0);
        *count = count.saturating_add(1);
        (None, Some((name, *count)), None)
    } else {
        let (id, glue_own, marked) = style_dia(r, cx, &attrs);
        if glue_own && lists_own_glue(kind) && modelled {
            state.own.insert(key);
        }
        (id, None, marked)
    };
    // A group's face: the first marked custom shape of a modelled group.
    let face = face_of_element(r, marked, (kind, modelled, parent), &mut state.faced);
    let name = attrs.peek(Ns::Draw, "name");
    let at = state.order.len();
    state.order.push(Met {
        key,
        id: id.filter(|_| face.is_none()),
        kind,
        modelled: modelled && face.is_none(),
        group,
        bound: Binding::No,
        parent,
        name,
        face,
    });
    stack.push(Step::Leave(mark));
    if holds_shapes(kind) {
        // A group's children are its members; what a wrapper holds is no member of anything the model holds.
        stack.extend(children(el, modelled, (kind == Kindof::Group).then_some(at)));
    }
    Ok(())
}

/// A group finds its entry once every group is counted: by its number among those of its name, or by its name alone when no other group of the page
/// has it (an entry with no `nth`, which binds to no group once others share its name).
pub(super) fn bind_groups(group_names: &HashMap<&str, u32>, groups: &PageGroups, order: &mut [Met<'_>]) -> HashMap<usize, [u32; 4]> {
    let mut sides: HashMap<usize, [u32; 4]> = HashMap::new();
    for met in order {
        let Some((name, nth)) = met.group else { continue };
        let unique = group_names.get(name).is_some_and(|n| *n == 1);
        met.bound = Binding::of(groups, name, nth, unique);
        let entry = met.bound.get(groups, name);
        met.id = entry.and_then(|e| e.id);
        if let Some(found) = entry.and_then(|e| e.sides) {
            sides.insert(met.key, found);
        }
    }
    sides
}

/// The ids the shapes and the document file's entries take, and each id's first shape.
pub(super) fn taken_ids(
    r: &mut Reader,
    order: &[Met<'_>],
    groups: &mut PageGroups,
    group_names: &HashMap<&str, u32>,
) -> (HashSet<u32>, HashMap<u32, usize>) {
    let mut taken: HashSet<u32> = HashSet::new();
    let mut owner: HashMap<u32, usize> = HashMap::new();
    for (at, met) in order.iter().enumerate() {
        if let Some(id) = met.id
            && taken.insert(id)
        {
            owner.insert(id, at);
        }
    }
    // An entry no group takes keeps its `ID` all the same: no other shape is numbered it, so a formula that names it reads no shape and never another one.
    taken.extend(groups.values().filter_map(|e| e.id));
    // An entry with no `nth` that a name several groups have is read for none of them: it is dropped here, and the page says so.
    let held = groups.len();
    groups.retain(|(name, nth), _| nth.is_some() || group_names.get(name.as_str()).is_none_or(|n| *n < 2));
    if groups.len() < held {
        r.warn_once("diacraft_group_name_shared", || {
            "DiaCraft's document file holds data for a group whose name several groups of a page have now (it was copied or renamed in another program): that data is not read".to_owned()
        });
    }
    (taken, owner)
}

/// Each shape's ordinal, `ID`, copy flag, kind, whether the page models it, its group binding and its face.
pub(super) fn assign_ids(r: &mut Reader, order: &[Met<'_>], owner: &HashMap<u32, usize>, taken: &HashSet<u32>) -> HashMap<usize, Numbered> {
    let mut out = HashMap::with_capacity(order.len());
    let mut next = 1u32;
    for (at, met) in order.iter().enumerate() {
        let ordinal = u32::try_from(at + 1).unwrap_or(u32::MAX);
        let own = met.id.filter(|id| owner.get(id) == Some(&at));
        // A shape whose DiaCraft id an earlier shape holds is a copy: it is read from its native markup alone.
        let copy = met.id.is_some() && own.is_none();
        let id = match own {
            Some(id) => id,
            // A group's own figure is no shape of the model, and takes no number.
            None if met.face.is_some() => 0,
            None => {
                if met.id.is_some() {
                    r.warn("diacraft_id_repeated", || "a shape's DiaCraft id is held by an earlier shape too; it is read as a copy".to_owned());
                }
                while taken.contains(&next) {
                    next = next.saturating_add(1);
                }
                let id = next;
                next = next.saturating_add(1);
                id
            }
        };
        out.insert(met.key, Numbered { ordinal, id, copy, kind: met.kind, modelled: met.modelled, bound: met.bound, face: met.face });
    }
    out
}
