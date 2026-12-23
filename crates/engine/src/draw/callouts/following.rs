//! What goes along with the shapes a command moves: the callouts tied to them, the members of a container and the items of a list (`docs/commands/containers.md`
//!). **One walk finds them, each once.** How far each goes depends on who asks:
//!
//! * a layout carries them whole ([`followers`]);
//! * a move that a person or a program asks for carries a member of a container only on the axes its own `LockMoveX` and `LockMoveY` leave free, and never farther than the container went
//!   ([`followers_held`]; `docs/commands/shapes.md`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Shape, ShapeRef, SheetRef};
use diacraft_sort::SharedSort as _;

use super::{MAX_FOLLOWING, callouts_named, subtree_links};
use crate::draw::Problem;
use crate::draw::container::{Holders, list_items};
use crate::draw::move_lock::{MoveLock, left_of};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan::{scan, scan_every};
use crate::draw::ties::{IN_CONTAINER, IN_LIST, LIST_MEMBERS, MEMBERS, ON_EDGE, Ties};

/// The shapes that go along with a move that a person or a program asks for.
pub(crate) struct Following {
    /// Each with where it is and the distance it goes on the page, which its locks may have cut short.
    pub(crate) shapes: Vec<(u32, ShapeRef, P)>,
    /// The locks that hold each of them, in the same order: the cells of a held axis are not written.
    pub(crate) locks: Vec<MoveLock>,
}

/// How a shape goes along with another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Link {
    /// A callout, with the shape it is tied to.
    Callout,
    /// A member, with its container.
    Member,
    /// An item, with the list that lays it out.
    Item,
}

/// What led to a shape that goes along.
#[derive(Clone, Copy, Debug)]
struct Lead {
    /// How far the shapes named take it on the page.
    d: P,
    /// The shape that goes along and led to it, `None` when a shape named did.
    by: Option<u32>,
    link: Link,
    /// Whether it goes whole whatever its locks: a lane that is named is put in its place by its flowchart after the move, with what it holds.
    whole: bool,
}

/// Where the distance of a shape that goes along comes from.
#[derive(Clone, Copy, Debug)]
enum Source {
    /// The shapes named give it.
    Named(P),
    /// It is that of another shape that goes along, by its place among them.
    Along(usize),
}

/// A shape that goes along: its `ID`, where it is and what led to it.
type Found = (u32, ShapeRef, Lead);

/// What the shapes moved start the walk with: every shape inside them, and what the ties of each name.
type Start = (HashSet<u32>, Vec<(u32, Lead)>);

/// The callouts, members and items that follow the shapes moved, each with where it is and the distance of the shape it follows (the page's drawing units): those tied to a shape moved or to a shape inside
/// one, and theirs, but not one that moves already (named, or inside a shape that is). `moved` are the shapes named, **each with where it is**, which the caller has found already: a follower is found with the
/// one walk of the page that every round costs, never by a search from the top of the page for each (a shape a file ties thousands of callouts to would cost a walk each). A shape inside a
/// shape moved that is moved itself is carried by both, and its callouts go by the sum. Empty, with no walk of the page, when none of the shapes holds a tie. Each shape is looked at once,
/// whatever the nesting. **No lock is read**: this is the move of a layout.
pub(crate) fn followers(doc: &Document, page: u32, moved: &[(u32, ShapeRef, P)]) -> Result<Vec<(u32, ShapeRef, P)>, Problem> {
    let found = walk(doc, page, moved, &HashSet::new())?;
    let shapes: Vec<(u32, ShapeRef, P)> = found.into_iter().map(|(id, at, lead)| (id, at, lead.d)).collect();
    refuse_locked_layer(doc, page, &shapes)?;
    Ok(shapes)
}

/// [`followers`] for a move that a person or a program asks for: a member of a container goes only along the axes its own move locks leave free, and what follows it goes the distance it
/// went. The shapes `left` are passed over (a move leaves them where they are, `shapes::move_shapes_leaving`): none of them is among the followers, and what follows them is not followed through them (it
/// follows still when another shape that moves leads to it).
pub(crate) fn followers_held(doc: &Document, page: u32, moved: &[(u32, ShapeRef, P)], left: &HashSet<u32>) -> Result<Following, Problem> {
    let following = hold(doc, page, &totals(moved), walk(doc, page, moved, left)?)?;
    refuse_locked_layer(doc, page, &following.shapes)?;
    Ok(following)
}

/// The shapes that go along with `shape`, one of the page's own list, when it is moved, as [`followers`] finds them, for one shape and with no walk of the page. A layout asks it of every shape
/// it would move, to leave out the ones that move with another (`relayout/scope.rs`).
pub(crate) fn follow_of(doc: &Document, page: u32, shape: &Shape) -> Result<Vec<u32>, Problem> {
    match Ties::of_shape(shape) {
        Some(ties) => Ok(follows(doc, page, shape, &ties, false)?.into_iter().map(|(id, _)| id).collect()),
        None => Ok(Vec::new()),
    }
}

/// What goes along with a shape that is moved: its callouts and, when it is a container, its members and its list's items (**one walk for both**, so a callout tied to a member follows
/// the container too and no shape is looked at twice). The members are those of a plain list of ties ([`Ties::lists_members`]: a formula with anything else in it is not read as a container's), at most
/// what a formula is read as naming ([`MAX_TIE_MARKS`](super::MAX_TIE_MARKS)), and all that follow one edit are bounded by [`MAX_FOLLOWING`]. A list's items are the ones tied both ways, as the
/// layout reads them: a name the list does not get back is no item and stays where it is. The ties of a container `inside` a group rest: its callouts alone follow.
fn follows(doc: &Document, page: u32, shape: &Shape, ties: &Ties, inside: bool) -> Result<Vec<(u32, Link)>, Problem> {
    let id = shape.id;
    let mut named: Vec<(u32, Link)> = callouts_named(id, ties)?.into_iter().map(|c| (c, Link::Callout)).collect();
    if ties.holds_parts() && !inside {
        // A container's members, and a list's (a frame that moves takes its lists, and a list takes its lanes). A list's items are read again only where it names any.
        named.extend(ties.ids(MEMBERS).into_iter().filter(|m| *m != id).map(|m| (m, Link::Member)));
        if ties.has_code(LIST_MEMBERS) {
            named.extend(list_items(doc, page, id)?.into_iter().map(|item| (item, Link::Item)));
        }
    }
    Ok(named)
}

/// The shapes of `found` (each with its place), the outermost only, in document order: a shape inside another of them is reached from it. A shape's members follow it directly in document order, so the last
/// shape kept is the only one that can hold the next.
fn outermost_of(mut found: Vec<(u32, ShapeRef)>) -> Vec<(u32, ShapeRef)> {
    found.shared_sort_by(|a, b| a.1.path.cmp(&b.1.path));
    let mut kept: Vec<(u32, ShapeRef)> = Vec::with_capacity(found.len());
    for (id, at) in found {
        if kept.last().is_some_and(|(_, last)| at.path.len() > last.path.len() && at.path.starts_with(&last.path)) {
            continue;
        }
        kept.push((id, at));
    }
    kept
}

/// How far each shape named goes: a shape named twice moves twice.
fn totals(moved: &[(u32, ShapeRef, P)]) -> HashMap<u32, P> {
    let mut named: HashMap<u32, P> = HashMap::with_capacity(moved.len());
    for (id, _, d) in moved {
        let total = named.entry(*id).or_insert((0.0, 0.0));
        *total = (total.0 + d.0, total.1 + d.1);
    }
    named
}

/// The shapes that go along with the shapes `moved`, each with what led to it, but not the shapes `left`.
fn walk(doc: &Document, page: u32, moved: &[(u32, ShapeRef, P)], left: &HashSet<u32>) -> Result<Vec<Found>, Problem> {
    let named = totals(moved);
    let mut visits = MAX_SHAPES_PER_PAGE;
    // A shape that a container holds, or a callout is tied to, is asked for once, whatever the number of the shapes that name it.
    let mut queued: HashSet<u32> = HashSet::new();
    let (mut seen, mut wanted) = from_named(doc, page, moved, &named, (&mut visits, &mut queued))?;
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    seen.extend(named.keys().copied());
    let mut out: Vec<Found> = Vec::new();
    // Every shape of the page by its `ID`, made once, when a second round is needed (a container in a container, a callout of a callout): a walk of the page for each round would cost the depth of the nesting
    // times the page. Each round adds a shape not seen before, so the rounds end within [`MAX_FOLLOWING`].
    let mut every: Option<HashMap<u32, ShapeRef>> = None;
    for round in 0..=MAX_FOLLOWING {
        wanted.retain(|(c, _)| seen.insert(*c));
        if wanted.is_empty() {
            break;
        }
        if out.len().saturating_add(wanted.len()) > MAX_FOLLOWING {
            return Err(Problem::failed(format!("more than {MAX_FOLLOWING} callouts and members would follow the shapes moved")));
        }
        let first;
        let found: &HashMap<u32, ShapeRef> = if round == 0 {
            let ids: HashSet<u32> = wanted.iter().map(|(c, _)| *c).collect();
            first = scan(doc, page, &ids)?.found;
            &first
        } else {
            if every.is_none() {
                every = Some(scan_every(doc, page)?);
            }
            let Some(all) = every.as_ref() else { break };
            all
        };
        let mut next: Vec<(u32, Lead)> = Vec::new();
        for (c, lead) in wanted {
            if left.contains(&c) {
                continue;
            }
            let Some(at) = found.get(&c) else { continue };
            let Some(shape) = doc.shape(at) else { continue };
            out.push((c, at.clone(), lead));
            // What follows a callout or a member follows too: its callouts, and its members if it is a container.
            let (mut more, mut ignore) = (Vec::new(), HashSet::new());
            subtree_links(shape, &mut visits, &mut ignore, &mut more, |s, t| follows(doc, page, s, t, at.path.len() > 1 || s.id != c))?;
            next.extend(more.into_iter().filter(|(m, _)| queued.insert(*m)).map(|(m, link)| (m, Lead { by: Some(c), link, ..lead })));
        }
        wanted = next;
    }
    Ok(out)
}

/// The first round of [`walk`]: every shape inside the shapes `moved`, and what the ties of each name, each once (`queued`).
fn from_named(
    doc: &Document,
    page: u32,
    moved: &[(u32, ShapeRef, P)],
    named: &HashMap<u32, P>,
    (visits, queued): (&mut usize, &mut HashSet<u32>),
) -> Result<Start, Problem> {
    let mut first: HashSet<u32> = HashSet::with_capacity(moved.len());
    let roots = outermost_of(moved.iter().filter(|(id, _, _)| first.insert(*id)).map(|(id, at, _)| (*id, at.clone())).collect());
    let mut inside: HashSet<u32> = HashSet::new();
    let mut wanted: Vec<(u32, Lead)> = Vec::new();
    for (_, at) in &roots {
        let Some(root) = doc.shape(at) else { continue };
        let mut whole = false;
        // Depth first, each shape with the distance it has gone: the sum of the shapes moved on the way down to it and itself.
        let mut stack: Vec<(&Shape, P)> = vec![(root, (0.0, 0.0))];
        while let Some((shape, carried)) = stack.pop() {
            if *visits == 0 {
                return Err(Problem::failed(format!(
                    "the callouts of the shapes cannot be found: they reach more than {MAX_SHAPES_PER_PAGE} shapes"
                )));
            }
            *visits -= 1;
            inside.insert(shape.id);
            let own = named.get(&shape.id).copied().unwrap_or((0.0, 0.0));
            let gone = (carried.0 + own.0, carried.1 + own.1);
            if let Some(ties) = Ties::of_shape(shape) {
                let top = std::ptr::eq(shape, Arc::as_ptr(root));
                if top {
                    whole = ties.has_code(IN_LIST);
                }
                let nested = at.path.len() > 1 || !top;
                let found = follows(doc, page, shape, &ties, nested)?;
                wanted.extend(found.into_iter().filter(|(c, _)| queued.insert(*c)).map(|(c, link)| (c, Lead { d: gone, by: None, link, whole })));
            }
            stack.extend(shape.children.iter().rev().map(|c| (&**c, gone)));
        }
    }
    Ok((inside, wanted))
}

/// A shape on a locked layer is not moved by what it follows either: the move is refused in words that name the layer.
fn refuse_locked_layer(doc: &Document, page: u32, shapes: &[(u32, ShapeRef, P)]) -> Result<(), Problem> {
    let moving = shapes.iter().filter(|(_, _, d)| *d != (0.0, 0.0)).filter_map(|(id, at, _)| doc.shape(at).map(|s| (*id, at.clone(), &**s)));
    crate::draw::layers::refuse_locked_followers(doc, page, moving, "moved")
}

// ---- how far each goes under the locks ----------------------------------------------------------------------------------------------------------------------------------------------------------------

/// How far the shapes `found` go when a person or a program moves the shapes `named` (each with its distance), and the locks that hold them.
fn hold(doc: &Document, page: u32, named: &HashMap<u32, P>, found: Vec<Found>) -> Result<Following, Problem> {
    let reader = Reader::new(doc);
    let mut locks = own_locks(doc, page, &reader, &found)?;
    let mut ways = named.values();
    let one_way = ways.next().is_none_or(|first| ways.all(|d| d == first));
    if one_way && !locks.iter().any(|lock| lock.any()) {
        return Ok(Following { shapes: found.into_iter().map(|(id, at, lead)| (id, at, lead.d)).collect(), locks });
    }
    let places: HashMap<u32, usize> = found.iter().enumerate().map(|(n, (id, ..))| (*id, n)).collect();
    let mut sources: Vec<Source> = Vec::with_capacity(found.len());
    for ((_, at, lead), lock) in found.iter().zip(&mut locks) {
        let (source, item) = source_of(doc, named, &places, at, lead);
        if item {
            *lock = MoveLock::NONE;
        }
        sources.push(source);
    }
    let gone = distances(&reader, &found, &sources, &locks);
    Ok(Following { shapes: found.into_iter().zip(gone).map(|((id, at, _), d)| (id, at, d)).collect(), locks })
}

/// The move locks of each of `found` that is a member of a container. A flowchart's own parts (its lists, lanes and phases) go with their frame, so that it stays whole.
fn own_locks(doc: &Document, page: u32, reader: &Reader<'_>, found: &[Found]) -> Result<Vec<MoveLock>, Problem> {
    let mut locks: Vec<MoveLock> = found
        .iter()
        .map(|(_, at, lead)| match lead.link {
            Link::Member if !lead.whole => MoveLock::of(reader, &SheetRef::Shape(at.clone())),
            _ => MoveLock::NONE,
        })
        .collect();
    if locks.iter().any(|lock| lock.any()) {
        let holders = Holders::read(doc, page)?;
        for ((id, ..), lock) in found.iter().zip(&mut locks) {
            if lock.any() && holders.is_flowchart_part(*id)? {
                *lock = MoveLock::NONE;
            }
        }
    }
    Ok(locks)
}

/// Which shape takes the one at `at` along, and whether it is an item of a list that moves. An item goes with its list, not with the container round it, and a member of a container in a
/// container goes with the inner one, which the walk finds later.
fn source_of(doc: &Document, named: &HashMap<u32, P>, places: &HashMap<u32, usize>, at: &ShapeRef, lead: &Lead) -> (Source, bool) {
    let by = lead.by.and_then(|id| places.get(&id)).copied();
    let found = by.map_or(Source::Named(lead.d), Source::Along);
    let ties = if lead.link == Link::Member { doc.shape(at).and_then(|shape| Ties::of_shape(shape)) } else { None };
    let Some(ties) = ties else { return (found, false) };
    for list in ties.ids(IN_LIST) {
        if let Some(n) = places.get(&list) {
            return (Source::Along(*n), true);
        }
        if let Some(d) = named.get(&list) {
            return (Source::Named(*d), true);
        }
    }
    let holders = std::iter::once(IN_CONTAINER).chain(ON_EDGE).flat_map(|code| ties.ids(code));
    let inner = holders.filter_map(|id| places.get(&id).copied()).chain(by).max();
    (inner.map_or(found, Source::Along), false)
}

/// The distance each of `found` goes: that of its source, held by its own locks. A shape that a file has go along with itself, by way of others, goes as far as the walk found.
fn distances(reader: &Reader<'_>, found: &[Found], sources: &[Source], locks: &[MoveLock]) -> Vec<P> {
    let mut gone: Vec<Option<P>> = vec![None; found.len()];
    let mut on_way: Vec<bool> = vec![false; found.len()];
    for start in 0..found.len() {
        // Up the sources to one whose distance is known, and down again.
        let mut way: Vec<usize> = Vec::new();
        let mut next = start;
        let mut d = loop {
            if let Some(d) = gone.get(next).copied().flatten() {
                break d;
            }
            if let Some(slot) = on_way.get_mut(next) {
                *slot = true;
            }
            way.push(next);
            match sources.get(next) {
                Some(Source::Along(up)) if on_way.get(*up) == Some(&false) => next = *up,
                Some(Source::Named(d)) => break *d,
                _ => break found.get(next).map_or((0.0, 0.0), |(_, _, lead)| lead.d),
            }
        };
        for n in way.into_iter().rev() {
            if let (Some((_, at, _)), Some(lock)) = (found.get(n), locks.get(n)) {
                d = left_of(reader, at, *lock, d);
            }
            if let (Some(slot), Some(on)) = (gone.get_mut(n), on_way.get_mut(n)) {
                (*slot, *on) = (Some(d), false);
            }
        }
    }
    gone.into_iter().map(Option::unwrap_or_default).collect()
}
