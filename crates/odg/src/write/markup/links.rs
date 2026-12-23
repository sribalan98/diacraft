//! A hyperlink of the file round several shapes, divided where a save needs an element for each: a shape goes, moves and gets a new sister with the hyperlinks round it
//! (`scan::ScanPage::unit`), and two shapes in one hyperlink have one element round both.
//!
//! The part is made again with the hyperlink closed after the one shape and opened again before the next, and the save is made on that part: the shapes keep their numbers, since a
//! hyperlink is no shape. **Only between two shapes that do not both stay as they stand** ([`staying`]): every other hyperlink keeps its bytes. The hyperlink opened again has every
//! attribute of the first but its ids, each of which names one element: the reader gives them to the first shape alone (`read/elements/shapes/links.rs`).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use super::scan::{Scan, ScanLink, ScanPage, ScanShape};
use crate::index::PageSource;
use crate::limits::Limits;
use crate::read::values::names::Ns;
use crate::write::changes::compare::{Anchor, PageDiff};
use crate::write::changes::plan::longest_run;
use crate::write::splice::Splicer;
use crate::write::splice::attrs::TagEdit;
use crate::write::splice::shapes::regroup::{Item, ListAt};
use crate::write::{WriteError, WriteWork};

/// The end tag and the start tag that divide a hyperlink, by its place among the page's.
type Tags = HashMap<u32, (String, String)>;

/// The part `bytes`, scanned as `scan`, with the hyperlinks divided that the changes `diffs` of its pages need divided; `None` when they need none.
pub(in crate::write) fn divide(
    bytes: &[u8],
    scan: &mut Scan,
    diffs: &[&PageDiff],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Option<Vec<u8>>, WriteError> {
    let mut splicer = Splicer::new(bytes);
    for diff in diffs {
        let (PageSource::Page(at) | PageSource::MasterPage(at)) = diff.source;
        let changes = !diff.deleted.is_empty() || !diff.levels.is_empty() || !diff.new.is_empty() || diff.regroup.is_some();
        let Some(page) = scan.pages.get(at).filter(|page| changes && !page.links.is_empty()) else { continue };
        work.charge_steps(page.shapes.len().saturating_mul(2))?;
        let next = staying(page, diff);
        let mut tags = Tags::new();
        // The last shape met in each list, by the element that holds the list.
        let mut before: HashMap<u32, u32> = HashMap::new();
        for (i, shape) in page.shapes.iter().enumerate() {
            let ord = u32::try_from(i.saturating_add(1)).unwrap_or(u32::MAX);
            let Some(prior) = before.insert(shape.parent, ord) else { continue };
            if shape.link.is_none() || (next.get(&prior) == Some(&Some(ord)) && next.contains_key(&ord)) {
                continue;
            }
            let Some(prior) = page.shape(prior) else { continue };
            let (common, own) = shared(page, prior, shape, work)?;
            // Where the last thing of the first shape ends: its own element, or the outermost hyperlink round it alone.
            let end = own.map_or(prior.end, |link| link.end);
            let mut text = String::new();
            for link in &common {
                text.push_str(&tags_of(&mut tags, bytes, (page, *link), (&mut scan.scopes, &mut *work))?.0);
            }
            for link in common.iter().rev() {
                text.push_str(&tags_of(&mut tags, bytes, (page, *link), (&mut scan.scopes, &mut *work))?.1);
            }
            if !text.is_empty() {
                work.charge_copy(text.len(), limits)?;
                splicer.insert(end, text);
            }
        }
    }
    if splicer.edits_len() == 0 { Ok(None) } else { splicer.apply(work, limits).map(Some) }
}

/// The hyperlinks round both `prior` and `shape`, the innermost first, and the outermost of those round `prior` and not `shape`.
fn shared<'p>(
    page: &'p ScanPage,
    prior: &ScanShape,
    shape: &ScanShape,
    work: &mut WriteWork,
) -> Result<(Vec<u32>, Option<&'p ScanLink>), WriteError> {
    let round = |shape: &ScanShape| std::iter::successors(shape.link, move |link| page.link(Some(*link)).and_then(|link| link.outer));
    let here: HashSet<u32> = round(shape).collect();
    let mut own = None;
    let mut common = Vec::new();
    for link in round(prior) {
        if here.contains(&link) {
            common.push(link);
        } else {
            own = page.link(Some(link));
        }
    }
    work.charge_steps(here.len().saturating_add(common.len()))?;
    Ok((common, own))
}

/// The end tag of the hyperlink `link` of `page`, and its start tag without its ids: made once for a hyperlink, however many shapes are in it.
fn tags_of<'t>(
    tags: &'t mut Tags,
    bytes: &[u8],
    (page, link): (&ScanPage, u32),
    (scopes, work): (&mut super::scan::Scopes, &mut WriteWork),
) -> Result<&'t (String, String), WriteError> {
    match tags.entry(link) {
        Entry::Occupied(made) => Ok(made.into_mut()),
        Entry::Vacant(place) => {
            let at = page.link(Some(link)).ok_or(WriteError::Mismatch("a shape is in a hyperlink the part does not hold"))?;
            let tag = TagEdit::untracked(bytes, at.open, at.scope, work)?;
            let ids: Vec<usize> = [Ns::Xml, Ns::Draw].into_iter().filter_map(|ns| tag.find(scopes, ns, "id", work)).collect();
            let start = tag.without(&ids).ok_or(WriteError::Mismatch("a hyperlink whose start tag is not text"))?;
            let name: String = start.chars().skip(1).take_while(|c| !c.is_ascii_whitespace() && *c != '>' && *c != '/').collect();
            Ok(place.insert((format!("</{name}>"), start)))
        }
    }
}

/// The shapes of the page whose elements stay where they are in the save, each with the shape of the file that comes right after it once the save is done: `None` for a shape that is the last of its
/// list, or that something is put after. The runs are the plan's own (`changes/plan.rs`, `splice/shapes/regroup/lists/phases.rs`).
fn staying(page: &ScanPage, diff: &PageDiff) -> HashMap<u32, Option<u32>> {
    let mut next = HashMap::new();
    if let Some(tree) = &diff.regroup {
        for (at, items) in &tree.lists {
            // What a new group holds moves into it.
            let list = match at {
                ListAt::Page => 0,
                ListAt::File(group) => *group,
                ListAt::New(_) => continue,
            };
            let shapes: Vec<Option<u32>> = items
                .iter()
                .map(|item| match item {
                    Item::File(ord) => Some(*ord),
                    Item::New(_) => None,
                })
                .collect();
            follow(page, (list, &shapes), &mut next);
        }
        return next;
    }
    let deleted: HashSet<u32> = diff.deleted.iter().copied().collect();
    let followed: HashSet<u32> = diff
        .new
        .iter()
        .filter_map(|new| match new.after {
            Anchor::Ord(ord) if new.parent.is_none() => Some(ord),
            _ => None,
        })
        .collect();
    let mut lists: HashMap<u32, Vec<u32>> = HashMap::new();
    for (i, shape) in page.shapes.iter().enumerate() {
        let ord = u32::try_from(i.saturating_add(1)).unwrap_or(u32::MAX);
        if !deleted.contains(&ord) {
            lists.entry(shape.parent).or_default().push(ord);
        }
    }
    for level in &diff.levels {
        lists.insert(level.parent, level.now.clone());
    }
    for (at, list) in &lists {
        let mut shapes: Vec<Option<u32>> = Vec::with_capacity(list.len());
        for ord in list {
            shapes.push(Some(*ord));
            if followed.contains(ord) {
                shapes.push(None);
            }
        }
        follow(page, (*at, &shapes), &mut next);
    }
    next
}

/// Notes in `next` the shapes of the list `at` of the file, `shapes` in the model's order (`None` for a new shape), that stay where they are: a longest run that keeps the file's order. A shape
/// of another list moves here.
fn follow(page: &ScanPage, (at, shapes): (u32, &[Option<u32>]), next: &mut HashMap<u32, Option<u32>>) {
    let is_own = |ord: u32| page.shape(ord).is_some_and(|shape| shape.parent == at);
    let own: Vec<usize> = shapes.iter().flatten().filter(|ord| is_own(**ord)).map(|ord| *ord as usize).collect();
    let run: HashSet<usize> = longest_run(&own).into_iter().collect();
    for (i, shape) in shapes.iter().enumerate() {
        if let Some(ord) = shape.filter(|ord| run.contains(&(*ord as usize))) {
            next.insert(ord, shapes.get(i.saturating_add(1)).copied().flatten());
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/markup/links/tests.rs"]
mod tests;
