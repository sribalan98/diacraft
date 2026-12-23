//! The phases in which a data graphic definition is written into its master.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Master, Shape, ShapeList};

use super::super::definition::{Definition, Item, ItemType, Position};
use super::super::{callout, place};
use super::{
    COLOR_ITEM_PREFIX, Frame, HORIZONTAL_ROW, Held, ITEM_ID_ROW, Plan, Rows, colour_suffix, constant, in_our_form, is_border, new_member, only_top,
    set_user, suffixes_of, used_suffixes,
};
use crate::draw::Problem;
use crate::stencil::Units;

/// The old members of a replaced definition that are not an item's, the places items held, and the old border.
pub(super) struct KeptMembers {
    pub(super) item_places: HashSet<usize>,
    pub(super) strays: Vec<Arc<Shape>>,
    pub(super) old_border: Option<Arc<Shape>>,
}

/// What the suffixes and the dropped colour rows of a written definition are.
pub(super) struct Suffixes {
    pub(super) used: HashSet<u32>,
    pub(super) dropped_colour_rows: HashSet<String>,
}

/// The members built for the items that draw, and those whose own place stays as read.
pub(super) struct BuiltMembers {
    pub(super) members: Vec<(Position, Shape)>,
    pub(super) as_read: HashSet<u32>,
}

/// The old members that are no item's: kept, but the borders, which are made again.
pub(super) fn kept_members(plan: &Plan<'_>, old_members: &[Arc<Shape>]) -> KeptMembers {
    let item_places: HashSet<usize> =
        plan.old.map_or_else(HashSet::new, |o| o.held.iter().filter_map(|h| if let Held::Member(at) = h { Some(*at) } else { None }).collect());
    let strays: Vec<Arc<Shape>> =
        old_members.iter().enumerate().filter(|(at, m)| !item_places.contains(at) && !is_border(m)).map(|(_, m)| Arc::clone(m)).collect();
    let old_border = old_members.iter().find(|m| is_border(m)).cloned();
    KeptMembers { item_places, strays, old_border }
}

/// The suffixes taken: by the other data graphics, by the members kept, and by what is no item.
pub(super) fn taken_suffixes(
    doc: &Document,
    master: &Master,
    plan: &Plan<'_>,
    old_members: &[Arc<Shape>],
    strays: &[Arc<Shape>],
    top: &Shape,
) -> Suffixes {
    let definition = plan.definition;
    let mut used = used_suffixes(doc, master.id);
    used.extend(strays.iter().flat_map(|m| suffixes_of(m)));
    for i in 0..definition.items.len() {
        if let Some((_, Held::Member(at))) = plan.was(i)
            && plan.stays(i)
            && let Some(member) = old_members.get(*at)
        {
            used.extend(suffixes_of(member));
        }
    }
    let dropped_colour_rows: HashSet<String> = plan.old.map_or_else(HashSet::new, |o| {
        o.held
            .iter()
            .enumerate()
            .filter_map(|(at, h)| {
                let Held::TheirColour(name) = h else { return None };
                let kept = (0..definition.items.len()).any(|i| plan.origins.get(i) == Some(&Some(at)) && plan.stays(i));
                (!kept).then(|| name.clone())
            })
            .collect()
    });
    used.extend(Rows::of(&top.sheet).starting(COLOR_ITEM_PREFIX).filter(|n| !dropped_colour_rows.contains(*n)).filter_map(colour_suffix));
    Suffixes { used, dropped_colour_rows }
}

/// For each member, whether its item has an own position, which the reference's pins say by the cells they refer to.
pub(super) fn member_owns(definition: &Definition) -> Vec<bool> {
    definition.items.iter().filter(|i| i.kind != ItemType::ColorByValue).map(|i| !i.use_default_position).collect()
}

/// An own position a file gave by the member's place alone stays as read until the item is edited.
pub(super) fn build_members(
    doc: &Document,
    plan: &Plan<'_>,
    old_members: &[Arc<Shape>],
    frame: Frame,
    top_id: u32,
    used: &mut HashSet<u32>,
    next_id: &mut u32,
) -> Result<BuiltMembers, Problem> {
    let definition = plan.definition;
    let mut members: Vec<(Position, Shape)> = Vec::new();
    let mut as_read: HashSet<u32> = HashSet::new();
    for (i, item) in definition.items.iter().enumerate() {
        if item.kind == ItemType::ColorByValue {
            continue;
        }
        let position = item.place(definition.default_position);
        let kept = match plan.was(i) {
            Some((_, Held::Member(at))) if plan.stays(i) => old_members.get(*at),
            _ => None,
        };
        let shape = match kept {
            Some(member) => {
                let mut shape = (**member).clone();
                if Rows::of(&shape.sheet).value(ITEM_ID_ROW) != Some(item.number.to_string().as_str()) {
                    set_user(&mut shape, ITEM_ID_ROW, constant(&item.number.to_string()))?;
                }
                if !item.use_default_position && Rows::of(&shape.sheet).value(HORIZONTAL_ROW).is_none() && !in_our_form(&shape, top_id, position) {
                    as_read.insert(shape.id);
                }
                shape
            }
            None => {
                let style = plan.styles.get(i).copied().flatten().and_then(|id| doc.master(id));
                let Some((style_master, style_top)) = style.and_then(|m| only_top(m).map(|t| (m, t))) else {
                    return Err(Problem::failed("the master of a style of the data graphic is not there"));
                };
                // An item edited keeps the number of its field row where it is free.
                let former = match plan.was(i) {
                    Some((_, Held::Member(at))) => old_members.get(*at).and_then(|m| suffixes_of(m).into_iter().next()),
                    _ => None,
                };
                let style_name = style_master.name_u.as_deref().or(style_master.name.as_deref()).unwrap_or(&item.style);
                // The width of a Text callout that follows the shape, against the top group.
                let wide = callout::follows_shape(item).then(|| {
                    place::callout_width(&format!("Sheet.{top_id}!Width"), frame.size.0, position, callout::least_width(Units::of_drawing(Some(doc))))
                });
                new_member(doc, (style_top, style_name), item, wide.as_ref(), former, used, next_id)?
            }
        };
        members.push((position, shape));
    }
    Ok(BuiltMembers { members, as_read })
}

/// The members are placed again where anything that places one changed; else those that stayed keep their pins.
pub(super) fn place_if_changed(
    top: u32,
    frame: Frame,
    definition: &Definition,
    plan: &Plan<'_>,
    members: &mut [(Position, Shape)],
    owns: &[bool],
    as_read: &HashSet<u32>,
) -> Result<bool, Problem> {
    let placed = |definition: &Definition| -> Vec<(u32, Position)> {
        definition.items.iter().filter(|i| i.kind != ItemType::ColorByValue).map(|i| (i.number, i.place(definition.default_position))).collect()
    };
    let all_kept = definition.items.iter().enumerate().all(|(i, item)| item.kind == ItemType::ColorByValue || plan.stays(i));
    if !all_kept || plan.old.is_none_or(|old| placed(&old.definition) != placed(definition)) {
        super::place_members(top, frame, members, owns, as_read)?;
    }
    Ok(all_kept)
}

/// A move or a setting alone changes no name; a member that comes or goes may.
pub(super) fn name_if_changed(definition: &Definition, members: &mut [(Position, Shape)], all_kept: bool, old_member_count: usize) {
    if !all_kept || members.len() != old_member_count {
        let drawn: Vec<&Item> = definition.items.iter().filter(|i| i.kind != ItemType::ColorByValue).collect();
        super::name_members(members, &drawn);
    }
}

/// What is no item stands first, so that it is read as the last of the list and never takes the number of an item; the items stand in the reverse of the list.
pub(super) fn assemble_members(
    top: &mut Shape,
    definition: &Definition,
    members: Vec<(Position, Shape)>,
    old_border: Option<&Arc<Shape>>,
    next_id: u32,
    strays: Vec<Arc<Shape>>,
) -> Result<(), Problem> {
    let mut children: Vec<Arc<Shape>> = Vec::new();
    children.extend(super::border_of(definition, &members, old_border, next_id)?);
    children.extend(strays);
    children.extend(members.into_iter().rev().map(|(_, shape)| Arc::new(shape)));
    top.edit_members(|list| *list = ShapeList::from_vec(children));
    Ok(())
}
