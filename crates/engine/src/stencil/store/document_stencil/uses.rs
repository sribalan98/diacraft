//! Who uses each master of a drawing, from one walk.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Master, Shape, ShapeList};

use crate::draw::data_graphic;

use super::{Called, Use, Walk};

/// The most shapes of pages and masters one walk looks at. A drawing past it is counted no further, and a delete says so.
pub(crate) const MAX_SCANNED_SHAPES: usize = 4_000_000;

/// Who uses each master of a drawing, from one walk.
#[derive(Debug, Default)]
pub(crate) struct Uses {
    by_master: HashMap<u32, Use>,
    /// Whether the walk stopped at [`MAX_SCANNED_SHAPES`]: the counts are then short.
    cut: bool,
    /// The stems formulas read a shape by (`Disc.7!`), and whether there were too many to keep.
    pub(super) stems: HashSet<String>,
    pub(super) stems_full: bool,
}

/// Who names a master.
#[derive(Clone, Copy)]
enum Namer {
    Shape,
    Style,
    Page,
    Master,
    Document,
}

impl Uses {
    /// Walks every page, every master and every style of `doc`, counting the users of each master: the instances of it, and every `USE` that names it, in a cell of a shape, a style, a
    /// page or another master, however it is written (in any letter case, by its name or its `UniqueID`, as the whole formula or inside a longer one).
    pub(crate) fn scan(doc: &Document) -> Uses {
        let mut uses = Uses::default();
        let mut walk = Walk::of(doc);
        for page in doc.pages.iter() {
            uses.count(walk.named_by(&page.sheet, None), Namer::Page, &walk);
            if !uses.walk_list(&page.shapes, None, &mut walk) {
                return uses.stopped();
            }
        }
        for master in doc.masters.iter() {
            uses.count(walk.named_by(&master.sheet, Some(master.id)), Namer::Master, &walk);
            if !uses.walk_list(&master.shapes, Some(master.id), &mut walk) {
                return uses.stopped();
            }
        }
        for style in doc.styles.iter() {
            uses.count(walk.named_by(&style.sheet, None), Namer::Style, &walk);
        }
        uses.count(walk.named_by(&doc.sheet, None), Namer::Document, &walk);
        uses.add_graphics(doc, &walk);
        uses.stems = walk.stems;
        uses.stems_full = walk.stems_full;
        uses
    }

    fn stopped(mut self) -> Uses {
        self.cut = true;
        self
    }

    /// Adds one use of each master in `named`, of the kind `by` says. A shape that names a data graphic's definition is a data graphic of it, not a shape.
    fn count(&mut self, named: BTreeMap<u32, Called>, by: Namer, walk: &Walk<'_>) {
        for (id, called) in named {
            let entry = self.by_master.entry(id).or_default();
            entry.by_universal_name |= called.universal;
            entry.by_name |= called.by_name;
            let slot = match by {
                Namer::Shape if walk.definitions.contains(&id) => &mut entry.graphics,
                Namer::Shape => &mut entry.shapes,
                Namer::Style => &mut entry.styles,
                Namer::Page => &mut entry.pages,
                Namer::Master => &mut entry.masters,
                Namer::Document => &mut entry.document,
            };
            *slot = slot.saturating_add(1);
        }
    }

    /// Counts the shapes of `list` and below, iteratively and no deeper than a shape may be. `own` is the master the shapes are part of, which they do not use. → whether the walk ended before the cap.
    fn walk_list(&mut self, list: &ShapeList, own: Option<u32>, walk: &mut Walk<'_>) -> bool {
        let mut stack: Vec<(&ShapeList, usize)> = vec![(list, 0)];
        while let Some(frame) = stack.last_mut() {
            let (list, at) = *frame;
            let Some(shape) = list.get(at) else {
                stack.pop();
                continue;
            };
            frame.1 = at.saturating_add(1);
            if shape.del {
                continue;
            }
            walk.walked = walk.walked.saturating_add(1);
            if walk.walked > MAX_SCANNED_SHAPES {
                return false;
            }
            let mut named = walk.named_by(&shape.sheet, own);
            if let Some(id) = shape.master.filter(|id| Some(*id) != own) {
                named.entry(id).or_default();
            }
            self.count(named, Namer::Shape, walk);
            if stack.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                stack.push((&shape.children, 0));
            }
        }
        true
    }

    /// Makes a master a data graphic's definition used by one graphic at least when the graphic's own rule finds it, which can name a definition where the walk found another master of the name.
    fn add_graphics(&mut self, doc: &Document, walk: &Walk<'_>) {
        if walk.definitions.is_empty() {
            return;
        }
        let on_pages = top_shapes(doc.pages.iter().map(|p| &p.shapes));
        let in_masters = top_shapes(doc.masters.iter().map(|m| &m.shapes));
        for id in data_graphic::definition_masters(doc, &on_pages).into_iter().chain(data_graphic::definition_masters(doc, &in_masters)) {
            let entry = self.by_master.entry(id).or_default();
            entry.graphics = entry.graphics.max(1);
        }
    }

    /// The use of master `id`, or `None` when nothing uses it.
    pub(crate) fn of(&self, id: u32) -> Option<Use> {
        self.by_master.get(&id).copied().filter(Use::is_used)
    }

    /// Whether the walk stopped before the end of the drawing.
    pub(crate) fn is_cut(&self) -> bool {
        self.cut
    }

    /// Whether a formula may read an instance of `master` that has no name of its own by `<stem>.<ID>`: the stem of its `NameU`, else of its `Name`, is one a formula reads a shape
    /// by, or the walk kept too few to say. A new `NameU` would stop the formula reading the instance.
    pub(crate) fn is_read_by_stem(&self, master: &Master) -> bool {
        self.stems_full || diacraft_calc::master_stem(master).is_some_and(|stem| self.stems.contains(&*stem))
    }

    /// Whether a `USE` finds the master `id` by its universal name, whatever else uses it: a new `NameU` would stop it finding the master.
    pub(crate) fn is_named_by_universal_name(&self, id: u32) -> bool {
        self.by_master.get(&id).is_some_and(|u| u.by_universal_name)
    }

    /// Whether a `USE` finds the master `id` by its `Name` and not by its `NameU`: a new `Name` would stop it finding the master.
    pub(crate) fn is_found_by_name_alone(&self, id: u32) -> bool {
        self.by_master.get(&id).is_some_and(|u| u.by_name)
    }
}

/// The shapes of `lists` that are not deleted, without those inside them.
fn top_shapes<'a>(lists: impl Iterator<Item = &'a ShapeList>) -> Vec<Arc<Shape>> {
    lists.flat_map(|list| list.iter().filter(|s| !s.del).cloned()).collect()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/document_stencil/uses/tests.rs"]
mod tests;
