//! The pages a shape may have come from: for each `ForeignData` that names a relationship on a page that has a part, that part, by allocation and by [`Print`]; and for the kept markup of a shape that may name one (`kept.rs`), the same by the allocation of the kept nodes and by the element and the id.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, Page, Placed, RawNode};
use diacraft_opc::name::fold;

use super::{Led, kept};
use crate::write::NameWalk;

/// The pages a shape may have come from: for each `ForeignData` that names a relationship on a page that has a part, that part, by allocation and by [`Print`]; and for the kept markup of a
/// shape that may name one (`kept.rs`), the same by the allocation of the kept nodes and by the element and the id. **A shape has one page by its allocation, and may have several by its looks**:
/// each of those is held ([`Alike`]), since the relationships of two pages may lead one id to two places. **The kept maps share the model's text**: an element is a key once,
/// by its name and the list of its attributes as the model holds them, and each id it may name is an entry of its own map, so nothing of the markup is copied for each id.
#[derive(Default)]
pub(in crate::write) struct Sources {
    by_ptr: HashMap<usize, Arc<str>>,
    /// By what a `ForeignData` looks like, the place in `alike` of the pages that hold one like it.
    by_print: HashMap<Print, usize>,
    kept_by_ptr: HashMap<usize, Arc<str>>,
    /// Each kept element that may name a relationship, by its name and its attributes as the model holds them: its place in `kept_by_id`.
    kept_elements: HashMap<KeptKey, usize>,
    /// For each such element, by each id it may name a relationship by, the place in `alike` of the pages that hold one like it.
    kept_by_id: Vec<HashMap<Arc<str>, usize>>,
    alike: Vec<Alike>,
    /// Each part a page is in, folded, and whether the drawing calls the page by that name too ([`Sources::says`]).
    pages: HashMap<String, bool>,
    /// The picture a `ForeignData` that is read shows, by the folded part of its page and the `Id` it names (the first wins): what a row of that `Id` leads to where the model writer holds none.
    pictures_by_row: HashMap<(String, String), Arc<Media>>,
}

/// The pages that hold what looks like one shape and names one id.
struct Alike {
    /// The parts of the pages, in their order.
    parts: Vec<Arc<str>>,
    /// Where the id leads in them, once a shape has asked.
    led: Option<Led>,
}

/// Where a shape of a page with no part came from.
pub(super) enum Origin {
    /// The page whose part this is: the shape shares what it shows with one of that page's.
    Page(Arc<str>),
    /// A page that holds what looks like it, of the group at this place ([`Sources::part`]).
    Alike(usize),
}

/// What the save into a file keeps between the pages it makes: the pages shapes came from, the relationships of their parts as the file has them, and the parts it made for pictures.
#[derive(Default)]
pub(in crate::write) struct SpliceRows {
    pub(super) sources: Option<Sources>,
    /// The rows of each part a shape came from, as the file has them, by the folded part and then by `Id` (the first row of an `Id`, which is the one the reader takes): each part's
    /// relationships read and put in the map once, so that a shape's row is one look and not a walk of the part's rows.
    pub(super) rels: HashMap<String, HashMap<String, diacraft_opc::Rel>>,
    /// The part each picture is written in, by the picture's allocation.
    pub(super) pictures: HashMap<usize, String>,
    /// The walks up the numbers of the picture parts made, by extension.
    pub(super) walks: HashMap<&'static str, NameWalk>,
    /// The parts that the image rows this save took out led to (`picture_rows.rs`), for the parts that may be loose.
    pub(in crate::write) loose: Vec<String>,
    /// The object frames carried back and the embeddings made for them (`objects.rs`).
    pub(in crate::write) objects: super::super::objects::SpliceObjects,
    /// The frames whose object the file holds, once found (`held_frames.rs`).
    pub(in crate::write) held: Option<super::super::held_frames::HeldFrames>,
}

/// What tells the `ForeignData` of one shape from another's when they are not one allocation: the id it names, the name of its picture's part and its attributes.
type Print = (String, String, Vec<(String, String)>);

/// What a kept element is known by when it is not the very allocation: its name and the list of its attributes, as the model holds them (shared, not copied).
type KeptKey = (Arc<str>, Option<Arc<Vec<(Arc<str>, Arc<str>)>>>);

impl Sources {
    /// The shapes of `pages`, each with the part its page is in: one walk of every shape, list by list (the first picture met this way under a row wins).
    pub(super) fn add<'p>(&mut self, pages: impl Iterator<Item = (&'p Page, &'p str)>) {
        for (page, part) in pages {
            let shared: Arc<str> = Arc::from(part);
            let own = page.part_name.as_deref().is_some_and(|name| fold(name) == fold(part));
            self.pages.entry(fold(part)).or_insert(own);
            for (shape, _) in page.shapes.walk().list_by_list() {
                if let Some(foreign) = &shape.foreign
                    && let Some(p) = print(foreign)
                {
                    self.by_ptr.entry(Arc::as_ptr(foreign) as usize).or_insert_with(|| Arc::clone(&shared));
                    let at = *self.by_print.entry(p).or_insert(self.alike.len());
                    join(&mut self.alike, at, &shared);
                    if let (Some(id), Some(media)) = (foreign.rel_id.as_deref(), &foreign.picture) {
                        self.pictures_by_row.entry((fold(part), id.to_owned())).or_insert_with(|| Arc::clone(media));
                    }
                }
                if let Some(list) = shape.passthrough.shared_list() {
                    self.add_kept(list, &shared);
                }
            }
        }
    }

    /// The page `foreign` came from: by its allocation, else by its looks.
    pub(super) fn of(&self, foreign: &Arc<ForeignData>) -> Option<Origin> {
        if let Some(part) = self.by_ptr.get(&(Arc::as_ptr(foreign) as usize)) {
            return Some(Origin::Page(Arc::clone(part)));
        }
        self.by_print.get(&print(foreign)?).copied().map(Origin::Alike)
    }

    /// Whether the part `name` is the one the shapes of the drawing mean by it ([`diacraft_doc::Shape::rel_source`]): `None` when no page is in it, and `Some(false)` when the page in it was given
    /// a name that another page left, which a shape copied from that other page still says.
    pub(super) fn says(&self, name: &str) -> Option<bool> {
        self.pages.get(&fold(name)).copied()
    }

    /// The part of the page `n` of the group `at`.
    pub(super) fn part(&self, at: usize, n: usize) -> Option<Arc<str>> {
        self.alike.get(at)?.parts.get(n).cloned()
    }

    /// Where the id of the group `at` leads, when it was asked before ([`Sources::settle`]).
    pub(super) fn led(&self, at: usize) -> Option<Led> {
        self.alike.get(at)?.led.clone()
    }

    /// Keeps where the id of the group `at` leads, for the next shape that asks.
    pub(super) fn settle(&mut self, at: usize, led: Led) {
        if let Some(group) = self.alike.get_mut(at) {
            group.led = Some(led);
        }
    }

    /// The kept nodes of a shape of a page whose part is `part`: by their allocation, and each element that may name a relationship by its key, with the ids it may name it by.
    fn add_kept(&mut self, list: &Arc<Vec<Placed>>, part: &Arc<str>) {
        let mut named = false;
        for placed in list.iter() {
            let RawNode::Element(el) = &placed.node else { continue };
            let ids = kept::prefixed_ids(el);
            if ids.is_empty() {
                continue;
            }
            named = true;
            // The key is hashed once for the element, whatever the ids it names.
            crate::work::kept_step(1 + el.attrs.len());
            let next = self.kept_by_id.len();
            let at = *self.kept_elements.entry(kept_key(el)).or_insert(next);
            if at == next {
                self.kept_by_id.push(HashMap::new());
            }
            if let Some(by_id) = self.kept_by_id.get_mut(at) {
                for id in ids {
                    crate::work::kept_step(1);
                    let group = *by_id.entry(id).or_insert(self.alike.len());
                    join(&mut self.alike, group, part);
                }
            }
        }
        if named {
            self.kept_by_ptr.entry(Arc::as_ptr(list) as usize).or_insert_with(|| Arc::clone(part));
        }
    }

    /// The picture a `ForeignData` that is read on a page whose part is `part` shows through the row of `Id` `id`.
    pub(super) fn picture_of_row(&self, part: &str, id: &str) -> Option<&Arc<Media>> {
        self.pictures_by_row.get(&(fold(part), id.to_owned()))
    }

    /// The page the kept nodes `list` came from, by their allocation, else by the node at `at` and the id `id`.
    pub(super) fn of_kept(&self, list: &Arc<Vec<Placed>>, at: usize, id: &str) -> Option<Origin> {
        if let Some(part) = self.kept_by_ptr.get(&(Arc::as_ptr(list) as usize)) {
            return Some(Origin::Page(Arc::clone(part)));
        }
        let RawNode::Element(el) = &list.get(at)?.node else { return None };
        crate::work::kept_step(1 + el.attrs.len());
        let n = self.kept_elements.get(&kept_key(el))?;
        self.kept_by_id.get(*n)?.get(id).copied().map(Origin::Alike)
    }
}

/// Puts the page of `part` to the group `at` of `alike`, or begins the group when `at` is the place after the last. A page is walked at one time, so the shapes of it that look alike are one entry.
fn join(alike: &mut Vec<Alike>, at: usize, part: &Arc<str>) {
    match alike.get_mut(at) {
        Some(group) if group.parts.last().is_some_and(|last| Arc::ptr_eq(last, part)) => {}
        Some(group) => group.parts.push(Arc::clone(part)),
        None => alike.push(Alike { parts: vec![Arc::clone(part)], led: None }),
    }
}

fn print(foreign: &ForeignData) -> Option<Print> {
    let id = foreign.rel_id.as_deref()?;
    let picture = foreign.picture.as_ref().map_or_else(String::new, |m| fold(&m.part));
    Some((id.to_owned(), picture, foreign.attrs.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect()))
}

fn kept_key(el: &diacraft_doc::RawElement) -> KeptKey {
    (Arc::clone(&el.name), el.attrs.shared_list().cloned())
}
