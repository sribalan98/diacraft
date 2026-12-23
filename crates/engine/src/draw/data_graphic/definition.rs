//! Data graphic definitions: a drawing holds data graphics by name, each an ordered list of items (`data_graphic.define`, `data_graphic.edit`,
//! `data_graphic.item`, `data_graphic.item_delete`, `data_graphic.item_move`).
//! The rules are in `docs/commands/data.md` "Data graphic definitions". What a
//! definition draws on a shape is not made here.
//!
//! A definition is a hidden master of the drawing whose page sheet says `visDGNextItemID`, with one top group holding a member for each item that
//! draws, a copy of its style master ([`super::style_master`]) with `saved.rs`'s rows; a shape names it by `USE` in `User.visDGDisplayFormat`
//! (`page.rs`). An item keeps its number; the list's order is the members' saved order reversed, the Color by Value items first, and a
//! page's members follow it ([`saved_members`]). At most 32 items, 256 colour assignments, five icon rules, 64 details and 1,000 definitions.

mod coloring_method;
mod horizontal;
mod item;
mod item_type;
mod operand_kind;
mod operator;
mod position;
mod rule;
mod vertical;

pub use coloring_method::ColoringMethod;
pub use horizontal::Horizontal;
pub use item::{Assignment, Item, Matches, RULES, default_details, initial_rules, rule_rows};
pub use item_type::{ItemType, detail_choices};
pub use operand_kind::OperandKind;
pub use operator::Operator;
pub use position::Position;
pub use rule::{Operand, Rule};
pub use vertical::Vertical;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_NAME_CHARS, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Master, RawAttrs, Shape};

use super::{page, saved, style_master};
use crate::draw::Problem;
use crate::stencil::{prefix_key, renewed};

/// The most items of one definition.
pub const MAX_ITEMS: usize = 32;
/// The most colour assignments of one Color by Value item.
pub const MAX_ASSIGNMENTS: usize = 256;
/// The most definitions of one drawing.
pub const MAX_DEFINITIONS: usize = 1_000;
/// The most details of one item.
pub(crate) const MAX_DETAILS: usize = 64;
/// The most characters of an item's data field.
pub const MAX_FIELD_CHARS: usize = 1_024;
/// The most characters of a detail's value, an operand, a value of a colour assignment or a tag.
pub const MAX_VALUE_CHARS: usize = 1_024;
/// The most characters of a detail's name.
pub const MAX_DETAIL_NAME_CHARS: usize = MAX_NAME_CHARS;

/// What `MasterType` says of a data graphic as the reference saves it.
const MASTER_TYPE: &str = "2";

/// The 18 icon sets of the reference.
const ICON_STYLES: [&str; 18] = [
    "Boxes",
    "Colored shapes",
    "Directions",
    "Faces",
    "Filled circles",
    "Flags",
    "Icon set 1",
    "Icon set 2",
    "Icon set 3",
    "Icon set 4",
    "Lights",
    "Ratings",
    "Status icons",
    "Traffic signal 1",
    "Traffic signal 2",
    "Traffic signal 3",
    "Trend arrows 1",
    "Trend arrows 2",
];

/// A data graphic definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub name: String,
    /// Hidden from the gallery.
    pub hidden: bool,
    /// Show border around items at default position.
    pub show_border: bool,
    /// Hide shape text when data graphic is applied.
    pub hides_text: bool,
    pub default_position: Position,
    /// In the order they are drawn.
    pub items: Vec<Item>,
}

/// A member of a definition master.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    /// The item it draws, by its place in [`Definition::items`]; `None` for the border member.
    pub item: Option<usize>,
    /// The `ID` of the master of the item's style: the one the member's `visDGUseMaster` names, else the style's. `None` for the border, and where the drawing has no master of the style.
    pub style_master: Option<u32>,
}

/// A shape of a page that says it has a data graphic definition, and the definition's name: empty where the drawing has none that the shape names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    pub shape: u32,
    pub definition: String,
}

impl Definition {
    /// A definition called `name` with no item and every setting off.
    pub fn new(name: &str) -> Definition {
        Definition {
            name: name.to_owned(),
            hidden: false,
            show_border: false,
            hides_text: false,
            default_position: Position::default(),
            items: Vec::new(),
        }
    }

    /// For every item, and nothing else: the list stays in the order it is in. Edit Data Graphic's draft holds a new item where it was added until the definition is written.
    pub fn follow_defaults(&mut self) {
        let default = self.default_position;
        for item in &mut self.items {
            item.follow_default(default);
        }
    }

    /// For every item, and the order of a list.
    pub fn settle(&mut self) {
        self.follow_defaults();
        // A stable sort: the items that draw stay as they stand.
        self.items.sort_by_key(list_rank);
    }

    /// Whether the definition holds a border member: Show border is on and at least one item that draws stands at the default position. With the setting on and no such
    /// item the setting is saved and no member is.
    pub fn has_border(&self) -> bool {
        self.show_border && self.items.iter().any(|item| item.kind != ItemType::ColorByValue && item.use_default_position)
    }

    /// Moves the item at place `from` of the list to place `to`, both counted from 0 (`data_graphic.item_move`, and the arrows of Edit Data Graphic). The Color by Value items stand first and
    /// draw no member, so a move of one, or past one, changes nothing (DiaCraft's rule for now). → whether the list changed.
    pub fn move_item(&mut self, from: usize, to: usize) -> bool {
        let draws = |at: usize| self.items.get(at).is_some_and(|i| i.kind != ItemType::ColorByValue);
        if !draws(from) || !draws(to) || from == to {
            return false;
        }
        let moved = self.items.remove(from);
        self.items.insert(to.min(self.items.len()), moved);
        true
    }

    /// Whether the two definitions say the same, whatever numbers their items have.
    pub fn same_content(&self, other: &Definition) -> bool {
        self.name == other.name
            && (self.hidden, self.show_border, self.hides_text, self.default_position)
                == (other.hidden, other.show_border, other.hides_text, other.default_position)
            && self.items.len() == other.items.len()
            && self.items.iter().zip(&other.items).all(|(a, b)| a.same_content(b))
    }
}

/// Where an item stands in a list against the others: the Color by Value items first, in the order of their numbers, one that has none yet last of them, then the items that
/// draw in the order they are given.
fn list_rank(item: &Item) -> (bool, u32) {
    match item.kind {
        ItemType::ColorByValue => (false, if item.number == 0 { u32::MAX } else { item.number }),
        _ => (true, 0),
    }
}

// ---- names --------------------------------------------------------------------------------------------------------------------

/// Why `name` cannot name a definition.
pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() || name.chars().count() > MAX_NAME_CHARS {
        return Err(format!("the name of a data graphic is 1 to {MAX_NAME_CHARS} characters"));
    }
    if name.chars().any(is_unwritable) {
        return Err("the name of a data graphic holds no control characters".to_owned());
    }
    Ok(())
}

/// A character no file can hold as it is.
pub(crate) fn is_unwritable(c: char) -> bool {
    c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}')
}

/// Whether two names of data graphics or of styles are the same in any letter case.
pub(super) fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The name of a new data graphic: `Data Graphic` when no master of the drawing has it, then `Data Graphic.<n>` (`numbered`).
pub fn next_name(doc: &Document) -> String {
    let first = "Data Graphic";
    if taken_names(doc).contains(&first.to_lowercase()) { numbered(doc, first) } else { first.to_owned() }
}

/// The names the masters of the drawing hold, in lower case.
fn taken_names(doc: &Document) -> HashSet<String> {
    doc.masters.iter().flat_map(|m| [&m.name, &m.name_u]).flatten().map(|n| n.to_lowercase()).collect()
}

/// `base.<n>`, the reference's `<name>.<ID>` form (shapes follow it): `n` is the number the next master of the drawing is given, or the lowest number above it
/// that makes a name no master has, in any letter case. A data graphic is a master; the number is the new master's own `ID` when the master of its styles are in the drawing already, and is
/// inferred, not read, otherwise.
pub(crate) fn numbered(doc: &Document, base: &str) -> String {
    let taken = taken_names(doc);
    let first = doc.masters.iter().map(|m| m.id).max().map_or(1, |highest| highest.saturating_add(1));
    // At most one try for each name held, and one more.
    let tries = u32::try_from(taken.len()).unwrap_or(u32::MAX).saturating_add(1);
    (0..=tries)
        .map(|step| format!("{base}.{}", first.saturating_add(step)))
        .find(|name| !taken.contains(&name.to_lowercase()))
        .unwrap_or_else(|| format!("{base}.{first}"))
}

// ---- reading ------------------------------------------------------------------------------------------------------------------

/// Whether a master is a data graphic definition.
pub fn is_definition(master: &Master) -> bool {
    saved::is_definition(master)
}

/// The definition a master is, if it is one.
pub fn read(master: &Master) -> Option<Definition> {
    saved::parse(master).map(|s| s.definition)
}

/// The definitions of a drawing, in the order of its masters: at most [`MAX_DEFINITIONS`].
pub fn definitions(doc: &Document) -> Vec<Definition> {
    doc.masters.iter().filter_map(|m| read(m)).take(MAX_DEFINITIONS).collect()
}

/// Where in the masters the definition called `name` is, in any letter case.
fn index_of(doc: &Document, name: &str) -> Option<usize> {
    doc.masters.iter().position(|m| is_definition(m) && saved::name_of(m).is_some_and(|n| same_name(n, name)))
}

/// The definition called `name`, in any letter case.
pub fn find(doc: &Document, name: &str) -> Option<Definition> {
    index_of(doc, name).and_then(|at| doc.masters.get(at)).and_then(|m| read(m))
}

/// The members of the definition called `name`, in any letter case, **in the order its master saves them**: the border member first when Show border is on, then the items that draw, in the
/// reverse of the list. A shape's members follow these by their order. `None` where the drawing has no such definition.
pub fn saved_members(doc: &Document, name: &str) -> Option<Vec<Member>> {
    let master = index_of(doc, name).and_then(|at| doc.masters.get(at))?;
    let held = saved::parse(master)?;
    let border = held.definition.has_border().then_some(Member { item: None, style_master: None });
    let items = held.definition.items.iter().zip(&held.held).enumerate().rev().filter_map(|(at, (item, place))| {
        let saved::Held::Member(child) = place else { return None };
        let named = held.top.children.get(*child).and_then(|member| saved::used_master(member));
        let style_master = named.and_then(|n| style_master::named(doc, &n)).or_else(|| style_master::find(doc, &item.style));
        Some(Member { item: Some(at), style_master })
    });
    Some(border.into_iter().chain(items).collect())
}

/// The shapes of a page that say they have a definition, in document order; `only` asks for one shape. One walk of the page, no further than [`MAX_SHAPES_PER_PAGE`] shapes.
pub fn hosts_on(doc: &Document, page: u32, only: Option<u32>) -> Result<Vec<Host>, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let known = page::Definitions::of(doc.masters.iter());
    let mut found = Vec::new();
    // The shapes still to look at, the next on top, each with its depth.
    let mut stack: Vec<(usize, &Shape)> = top.iter().map(|s| (0, &**s)).collect();
    stack.reverse();
    let mut visits = 0_usize;
    while let Some((depth, shape)) = stack.pop() {
        visits += 1;
        if visits > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        if only.is_none_or(|id| id == shape.id) && page::is_host(shape) {
            let name = known.named_by(shape).and_then(saved::name_of).unwrap_or_default();
            found.push(Host { shape: shape.id, definition: saved::cut(name, MAX_NAME_CHARS) });
        }
        if depth < MAX_SHAPE_DEPTH {
            let from = stack.len();
            stack.extend(shape.children.iter().map(|c| (depth + 1, &**c)));
            if let Some(tail) = stack.get_mut(from..) {
                tail.reverse();
            }
        }
    }
    Ok(found)
}

// ---- writing ------------------------------------------------------------------------------------------------------------------

/// A `UniqueID` made from `seed` that no master of the drawing has in its first three groups.
pub(super) fn free_guid(doc: &Document, seed: &str) -> String {
    let held: HashSet<String> = doc.masters.iter().filter_map(|m| m.unique_id.as_deref()).map(prefix_key).collect();
    // At most one try for each master held, and one more.
    let tries = u64::try_from(held.len()).unwrap_or(u64::MAX).saturating_add(1);
    (1..=tries).map(|n| renewed(seed, n)).find(|g| !held.contains(&prefix_key(g))).unwrap_or_else(|| renewed(seed, 0))
}

/// The number a new master takes: one above the highest.
pub(super) fn next_master_id(doc: &Document) -> Result<u32, Problem> {
    doc.masters
        .iter()
        .map(|m| m.id)
        .max()
        .map_or(Some(1), |highest| highest.checked_add(1))
        .ok_or_else(|| Problem::failed("the drawing has no master number left"))
}

/// The master of the style of each item that draws, made where the drawing has none. A master it makes is kept off the name of the data graphic.
fn styles_of(doc: &mut Document, definition: &Definition) -> Result<Vec<Option<u32>>, Problem> {
    definition
        .items
        .iter()
        .map(|item| match item.kind {
            ItemType::ColorByValue => Ok(None),
            kind => style_master::ensure_beside(doc, kind, &item.style, &definition.name).map(Some),
        })
        .collect()
}

/// Whether two items have the same type and field.
fn same_subject(a: &Item, b: &Item) -> bool {
    a.kind == b.kind && a.field == b.field
}

/// Gives each item of `items` its number. An item that was in `old` keeps the number it had, told by its number, then by what it says, then by its type and field; a new
/// one takes the next. → for each item the one of `old` it was, and the number the next item takes.
fn number_items(items: &mut [Item], old: Option<&saved::Saved<'_>>) -> Result<(Vec<Option<usize>>, u32), Problem> {
    let before: &[Item] = old.map_or(&[][..], |o| o.definition.items.as_slice());
    let mut origins: Vec<Option<usize>> = vec![None; items.len()];
    let mut claimed = vec![false; before.len()];
    for (item, origin) in items.iter().zip(&mut origins) {
        if item.number != 0
            && let Some(at) = before.iter().position(|b| b.number == item.number)
            && let Some(taken) = claimed.get_mut(at)
            && !*taken
        {
            *taken = true;
            *origin = Some(at);
        }
    }
    let ways: [fn(&Item, &Item) -> bool; 2] = [Item::same_content, same_subject];
    for same in ways {
        for (item, origin) in items.iter().zip(&mut origins) {
            if origin.is_some() {
                continue;
            }
            let found = before.iter().zip(&claimed).position(|(b, taken)| !*taken && same(item, b));
            if let Some(at) = found
                && let Some(taken) = claimed.get_mut(at)
            {
                *taken = true;
                *origin = Some(at);
            }
        }
    }
    // Where a definition is replaced, an item's number is the one of the item it was; a new definition keeps the numbers it comes with.
    if old.is_some() {
        for (item, origin) in items.iter_mut().zip(&origins) {
            item.number = origin.and_then(|at| before.get(at)).map_or(0, |b| b.number);
        }
    }
    let highest = items.iter().map(|i| i.number).filter(|n| *n <= saved::MAX_NUMBER).max().unwrap_or(0);
    let mut next = old.map_or(1, |o| o.next).max(highest.saturating_add(1));
    let mut seen = HashSet::new();
    for item in items.iter_mut() {
        if item.number == 0 || item.number > saved::MAX_NUMBER || !seen.insert(item.number) {
            if next > saved::MAX_NUMBER {
                return Err(Problem::failed("the data graphic has no item number left"));
            }
            item.number = next;
            next = next.saturating_add(1);
            seen.insert(item.number);
        }
    }
    Ok((origins, next))
}

/// Puts numbered items in the order of a list, each keeping its origin.
fn in_list_order(items: &mut Vec<Item>, origins: Vec<Option<usize>>) -> Vec<Option<usize>> {
    let mut paired: Vec<(Item, Option<usize>)> = std::mem::take(items).into_iter().zip(origins).collect();
    paired.sort_by_key(|(item, _)| list_rank(item));
    let (ordered, origins) = paired.into_iter().unzip();
    *items = ordered;
    origins
}

/// Puts `definition` into the drawing: in place of the one of its name (in any letter case), keeping that one's master and the spelling of its name, or as a new master. The items follow
/// ([`Definition::settle`]) and are numbered, and the masters of their styles are made where the drawing has none. The caller has checked the limits of each item. → whether it
/// replaced one.
pub fn put(doc: &mut Document, mut definition: Definition) -> Result<bool, Problem> {
    check_name(&definition.name).map_err(Problem::bad)?;
    if definition.items.len() > MAX_ITEMS {
        return Err(Problem::bad(format!("a data graphic holds at most {MAX_ITEMS} items")));
    }
    definition.settle();
    if let Some(at) = index_of(doc, &definition.name) {
        let Some(old) = doc.masters.get(at).map(Arc::clone) else { return Err(Problem::failed("the data graphic is not where it was")) };
        if let Some(name) = saved::name_of(&old) {
            definition.name = name.to_owned();
        }
        let held = saved::parse(&old).ok_or_else(|| Problem::failed("the data graphic is not where it was"))?;
        let (origins, next) = number_items(&mut definition.items, Some(&held))?;
        let origins = in_list_order(&mut definition.items, origins);
        let styles = styles_of(doc, &definition)?;
        let mut master = Master::clone(&old);
        saved::write(doc, &mut master, &saved::Plan { definition: &definition, next, old: Some(&held), origins: &origins, styles: &styles })?;
        doc.masters.set(at, Arc::new(master)).map_err(|_| Problem::failed("the data graphic is not where it was"))?;
        return Ok(true);
    }
    if doc.masters.iter().any(|m| [&m.name, &m.name_u].into_iter().flatten().any(|n| same_name(n, &definition.name))) {
        return Err(Problem::failed(format!("the drawing already has a master called `{}`", crate::error::shown(&definition.name))));
    }
    if doc.masters.iter().filter(|m| is_definition(m)).count() >= MAX_DEFINITIONS {
        return Err(Problem::failed(format!("a drawing holds at most {MAX_DEFINITIONS} data graphics")));
    }
    let (origins, next) = number_items(&mut definition.items, None)?;
    let origins = in_list_order(&mut definition.items, origins);
    let styles = styles_of(doc, &definition)?;
    let id = next_master_id(doc)?;
    let unique = free_guid(doc, &format!("data graphic\u{1}{}", definition.name));
    let base = renewed(&format!("data graphic base\u{1}{}", definition.name), 0);
    let mut raw = RawAttrs::new();
    for (key, value) in [
        ("BaseID", base.as_str()),
        ("Hidden", "1"),
        ("MasterType", MASTER_TYPE),
        ("Prompt", ""),
        ("IsCustomName", "1"),
        ("IsCustomNameU", "1"),
        ("IconSize", "0"),
        ("AlignName", "0"),
        ("MatchByName", "0"),
        ("IconUpdate", "0"),
    ] {
        raw.push(key, value);
    }
    let mut master = Master { id, unique_id: Some(Arc::from(unique.as_str())), pattern_flags: Some(0), raw, ..Master::default() };
    saved::write(doc, &mut master, &saved::Plan { definition: &definition, next, old: None, origins: &origins, styles: &styles })?;
    doc.add_master(master)?;
    Ok(false)
}

/// Puts `wanted` into the drawing under its name, or under its name and the lowest number from 2 that is free ("Data - Tasks 2", the form the reference was seen to use), unless the
/// drawing has it under one of those names already. → the name it has.
pub(crate) fn find_or_put(doc: &mut Document, wanted: &Definition) -> Result<String, Problem> {
    let (held, taken) = (definitions(doc), taken_names(doc));
    // At most one try for each name held, and one more.
    for n in 1..=taken.len().saturating_add(1) {
        let name = if n == 1 { wanted.name.clone() } else { format!("{} {n}", wanted.name) };
        if let Some(there) = held.iter().find(|d| same_name(&d.name, &name)) {
            let same = Definition { name: there.name.clone(), ..wanted.clone() };
            if there.same_content(&same) {
                return Ok(same.name);
            }
        } else if !taken.contains(&name.to_lowercase()) {
            put(doc, Definition { name: name.clone(), ..wanted.clone() })?;
            return Ok(name);
        }
    }
    Err(Problem::failed(format!("no name is free for the data graphic `{}`", crate::error::shown(&wanted.name))))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data_graphic/definition/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/data_graphic/definition/kani_proofs.rs"]
mod kani_proofs;
