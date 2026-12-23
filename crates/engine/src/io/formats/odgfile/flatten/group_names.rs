//! The names the groups of a page are written with: a group's data, `ID` and link to a master are found in DiaCraft's document file by the group's `draw:name`, which must be
//! unique among the page's groups.
//!
//! * **A new group with no name** that DiaCraft's document file carries data for is named `Group_<ID>`, in the copy the writer is given.
//! * **A name that several groups share**, one of them new and one of them with such data, stays the first's: the group of the file that has it, or else the first new one from the back. Each other
//!   new group is drawn as `<name>_<ID>`. The drawing and the copy keep the name it was given; the writer is told the one to draw, writes it, and says the given one in the group's entry.
//!
//! Either is `_2`, `_3` and so on when a group of the page has that name already. **A group with no data beside it stays as it is**: a `draw:g` the file had with no name, which only its members fill,
//! is written with none. A group an earlier save drew under another name keeps that name, which the file's index says.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Page, Shape};

use super::{Flattened, PageBasis, Work};

/// The names a save gives the groups of one page, by the group's `ID`.
#[derive(Default)]
pub(super) struct Named {
    /// The groups that had none, for the copy to hold.
    pub(super) unnamed: HashMap<u32, Arc<str>>,
    /// The names to draw groups with whose own another group of the page has.
    pub(super) drawn: Vec<(u32, Arc<str>)>,
}

/// One group of the page: its `ID`, the name the file has for it or would have (empty for none), and whether it is new to the file.
struct Group<'n> {
    id: u32,
    name: &'n str,
    new: bool,
}

/// What the groups that share a name are.
#[derive(Default)]
struct Shared {
    any_new: bool,
    /// One of them needs a key.
    any_key: bool,
    /// Those that came from a file give way as new ones do.
    all: bool,
    first: Option<u32>,
    first_of_file: Option<u32>,
}

impl Shared {
    /// Whether `group`, one of them, is drawn under another name.
    fn moves(&self, group: &Group<'_>) -> bool {
        if self.all {
            return self.first != Some(group.id);
        }
        group.new && self.any_new && self.any_key && self.first_of_file.or(self.first) != Some(group.id)
    }
}

/// The names of the groups of `page` whose new shapes stand at `positions` (each with whether it is a group of the file walked for its new members). `held` says what the file holds of the page, and
/// `flat_file` that it is a flat one, which has no entry to say a given name in: a shared name stays there. Nothing is done for a page with no new group.
///
/// **A drawing saved with no file** may hold groups that came from one, whose names are shared as that file had them. They are the file's, and keep them, unless one of them has data or a link to a
/// master: its entry is refused under a shared name, so the first of them keeps the name and each other is drawn under another, as new ones are.
pub(super) fn of_page(
    page: &Page,
    positions: &[(usize, bool)],
    (held, flat_file): (PageBasis<'_>, bool),
    before: &Flattened,
    work: &mut Work,
) -> Result<Named, String> {
    let mut named = Named::default();
    let no_file = matches!(held, PageBasis::Model);
    let any_new = positions.iter().any(|(p, _)| page.shapes.get(*p).is_some_and(|s| s.has_members()));
    if !any_new && !(no_file && page.shapes.iter().any(|s| s.has_members())) {
        return Ok(named);
    }
    let groups = groups_of(page, positions, held, before, work)?;
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for group in &groups {
        let count = counts.entry(group.name).or_insert(0);
        *count = count.saturating_add(1);
    }
    let shared = |group: &Group<'_>| !flat_file && !group.name.is_empty() && counts.get(group.name).is_some_and(|n| *n > 1);
    if !groups.iter().any(|group| (group.new && group.name.is_empty()) || shared(group)) {
        return Ok(named);
    }
    // Which groups need a key at all. The walk is charged here, in the steps of this copy, and past the room it is refused as any other is.
    let keys = diacraft_odg::groups_needing_a_key(page, work.cap.saturating_sub(work.steps));
    work.tick(keys.steps)?;
    if keys.over {
        work.tick(u64::MAX)?;
    }
    let mut names: HashMap<&str, Shared> = HashMap::new();
    for group in groups.iter().filter(|group| shared(group)) {
        let name = names.entry(group.name).or_default();
        name.any_new |= group.new;
        name.any_key |= keys.ids.contains(&group.id);
        name.all |= no_file && !group.new && keys.data.contains(&group.id);
        name.first.get_or_insert(group.id);
        if !group.new {
            name.first_of_file.get_or_insert(group.id);
        }
    }
    let mut taken: HashSet<String> = HashSet::new();
    for group in &groups {
        let stem = if group.name.is_empty() {
            if !group.new || !keys.ids.contains(&group.id) {
                continue;
            }
            "Group"
        } else {
            if !names.get(group.name).is_some_and(|name| name.moves(group)) {
                continue;
            }
            group.name
        };
        let mut candidate = format!("{stem}_{}", group.id);
        let mut again = 1u32;
        while counts.contains_key(candidate.as_str()) || taken.contains(&candidate) {
            again = again.saturating_add(1);
            candidate = format!("{stem}_{}_{again}", group.id);
        }
        let name: Arc<str> = Arc::from(candidate.as_str());
        taken.insert(candidate);
        if group.name.is_empty() {
            named.unnamed.insert(group.id, name);
        } else {
            named.drawn.push((group.id, name));
        }
    }
    Ok(named)
}

/// Every group of the page in pre-order, back to front, a step for each shape.
fn groups_of<'n>(
    page: &'n Page,
    positions: &[(usize, bool)],
    held: PageBasis<'n>,
    before: &Flattened,
    work: &mut Work,
) -> Result<Vec<Group<'n>>, String> {
    let starved = || "there is not enough memory to save the new shapes".to_owned();
    let new_tops: HashSet<usize> = positions.iter().filter(|(_, mixed)| !mixed).map(|(p, _)| *p).collect();
    let mut groups: Vec<Group<'n>> = Vec::new();
    // Each with whether it is under a new shape of the top level, and whether it is on the top level itself.
    let mut stack: Vec<(&'n Arc<Shape>, bool, bool)> = Vec::new();
    stack.try_reserve(page.shapes.len()).map_err(|_| starved())?;
    stack.extend(page.shapes.iter().enumerate().rev().map(|(at, s)| (s, new_tops.contains(&at), true)));
    while let Some((shape, under, top)) = stack.pop() {
        work.tick(1)?;
        if !shape.has_members() {
            continue;
        }
        let own = shape.name_u.as_deref().unwrap_or_default();
        // A group of the file moved into a new group is the file's still, and is never renamed: in a save into the file, a group is new when the file lacks it, or it is a shape of the top level the
        // copy makes. One that an earlier save wrote is the file's too, but is named again when it has no name: the copy made of it now holds the same one.
        let (name, new) = match held {
            PageBasis::Model => (own, under),
            PageBasis::Index(index) => {
                let earlier = before.was_flattened(page.id, shape.id);
                let drawn = index.given().get(&shape.id).filter(|names| *names.given == *own).map(|names| &*names.drawn);
                (drawn.unwrap_or(own), !held.holds(shape) || if own.is_empty() { earlier || (top && under) } else { top && under && !earlier })
            }
        };
        groups.try_reserve(1).map_err(|_| starved())?;
        groups.push(Group { id: shape.id, name, new });
        stack.try_reserve(shape.children.len()).map_err(|_| starved())?;
        stack.extend(shape.children.iter().rev().map(|c| (c, under, false)));
    }
    Ok(groups)
}
