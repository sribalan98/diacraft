//! The shape data sets in a save: the part
//! `crate::shape_data_sets` reads.
//!
//! A save into a file writes the part only when the model's sets differ from the baseline's. A file that has the part gets the element of the sets
//! replaced where it is, each set and the change log the edit did not touch as the file had them, and the rest of the part as it was; a file that has
//! none gets the part, its `Solution` row (and the solutions index), its relationship and its content type, in the form R27 gives DiaCraft's own. A
//! model with no sets at all (an undo took the first set back) takes the element out, and a part left holding nothing goes with its row; a drawing
//! whose last set was deleted keeps the element with an empty list. A part the reader did not read (not XML, another shape, past a cap) is
//! never written over: the sets are not saved, with a warning. The model writer (`from_model/`) writes the part from the model when the reader rebuilt
//! it, and from the bytes it holds otherwise, with the element replaced when the sets differ.

use diacraft_doc::{Document, Part, ShapeDataSets};
use diacraft_opc::name::{fold, resolve};
use diacraft_opc::xml::{El, Node};
use std::sync::Arc;

use super::diacraft::{Held, holds_nothing};
use crate::limits::Limits;
use crate::ns::{Scope, ScopeExt};
use crate::parts::shape_data_sets::{SOLUTION_NAME, changed_element, element_at, part_root, sets_of};
use crate::write::from_model::held::{self, Body, Book, Entry};
use crate::write::trees::build::{self, PartRoom};
use crate::write::trees::parts::{CT_SOLUTION, Tree};
use crate::write::{Plan, R, WriteError};

/// Why the sets of a file whose own were not read are not written over.
const UNREAD: &str = "the file's shape data sets were not read, and are left as they are";

/// The refusal of a shape data sets part past the cap of a part.
const TOO_LARGE: &str = "the shape data sets would make a part larger than DiaCraft reads";

impl Plan<'_> {
    /// The model's shape data sets against the baseline's: see the module documentation.
    pub(in crate::write) fn shape_data_sets(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        if base.shape_data_sets == doc.shape_data_sets {
            return Ok(());
        }
        match self.held_solution(SOLUTION_NAME) {
            Held::Part { index, rel_id, part } => self.patch_shape_data_sets(&index, &rel_id, &part),
            Held::None(index) => {
                if doc.shape_data_sets.is_empty() {
                    return Ok(());
                }
                self.add_shape_data_sets(index)
            }
            Held::Unusable(why) => {
                if !doc.shape_data_sets.is_empty() {
                    self.sets_not_saved(&why);
                }
                Ok(())
            }
        }
    }

    /// Says in a warning that the shape data sets were not written, and why.
    fn sets_not_saved(&mut self, why: &str) {
        self.warnings.push(format!("the shape data sets were not saved: {why}"));
    }

    /// The part the file has for the sets, made to say the model's.
    fn patch_shape_data_sets(&mut self, index: &str, rel_id: &str, part: &str) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        let wanted = !doc.shape_data_sets.is_empty();
        let Some(bytes) = self.bytes_of(part) else { return Err(WriteError::Mismatch("the shape data sets part is not in the file")) };
        let (mut tree, at, held) = match open_part(part, bytes) {
            Ok(opened) => opened,
            Err(why) => {
                if wanted {
                    self.sets_not_saved(why);
                }
                return Ok(());
            }
        };
        // Sets the file holds that the drawing it was read as does not are sets the reader did not keep, and are not the writer's to replace.
        if (base.shape_data_sets.is_empty() && !held.is_empty()) || sets_unread(doc) {
            if wanted {
                self.sets_not_saved(UNREAD);
            }
            return Ok(());
        }
        let out = if wanted {
            let (out, left) = changed_part(part, tree, at, &held, &doc.shape_data_sets)?;
            if left > 0 {
                self.warnings.push(undeclared_words(left));
            }
            out
        } else {
            if at < tree.root.children.len() {
                tree.root.children.remove(at);
            }
            if holds_nothing(&tree.root) {
                self.edited = true;
                return self.remove_solution(index, rel_id, part, SOLUTION_NAME);
            }
            tree.drop_declaration();
            tree.bytes(part)?
        };
        self.edited = true;
        self.set_part(part, out, None);
        Ok(())
    }

    /// Makes the part: the solutions index if the file has none, the row for the sets in it, and the part with its relationship and its type.
    fn add_shape_data_sets(&mut self, index: Option<String>) -> R<()> {
        // The part first, so that one too large is refused before the index is touched.
        let mut tree = Tree::bare(part_root(&self.doc.shape_data_sets.to_element()));
        let left = settle_prefixes(&mut tree.root, 0);
        let bytes = build::within(tree.bytes("the shape data sets part")?, Limits::default().max_solution_part_bytes, TOO_LARGE)?;
        let Some(part) = self.solution_part_name(index.as_deref()) else {
            self.sets_not_saved("the file has no free name for the part");
            return Ok(());
        };
        let (index, rel_id) = self.link_solution(index, &part)?;
        self.add_solution_row(&index, rel_id, SOLUTION_NAME)?;
        self.edited = true;
        self.set_part(&part, bytes, Some(CT_SOLUTION));
        if left > 0 {
            self.warnings.push(undeclared_words(left));
        }
        Ok(())
    }
}

impl<'a> Book<'a> {
    /// Says in a warning that the shape data sets were not written, and why (as the splice writer does).
    fn shape_data_sets_not_saved(&mut self, why: &str) {
        self.warn(format!("the shape data sets were not saved: {why}"));
    }

    /// The part of the shape data sets, made from the model.
    pub(in crate::write) fn shape_data_sets_tree(&mut self) -> R<Tree> {
        let element = self.doc.shape_data_sets.to_element();
        let _room = PartRoom::enter(0, 0);
        build::take_raw(&element)?;
        let mut tree = Tree::bare(part_root(&element));
        let left = settle_prefixes(&mut tree.root, 0);
        build::within(tree.bytes("the shape data sets part")?, Limits::default().max_solution_part_bytes, TOO_LARGE)?;
        if left > 0 {
            self.warn(undeclared_words(left));
        }
        Ok(tree)
    }

    /// **The shape data sets when the file's solutions index is a held part** (another program's solutions share it, or the sets part holds more than the sets): the part the index's row for
    /// them leads to is written from the model when the reader rebuilt it, or patched when the file has it as a held part and the drawing's sets differ from what it says; a file with no
    /// row for them is given one. A drawing with no sets leaves what the file has. Another program's solutions are never read or changed.
    pub(in crate::write) fn held_shape_data_sets(&mut self, index: &str) -> R<()> {
        if self.doc.shape_data_sets.is_empty() {
            return Ok(());
        }
        let Some(held) = self.held_parts.iter().find(|p| fold(&p.name) == fold(index)).copied() else { return Ok(()) };
        // The index as it is now: the row for DiaCraft may have been added to it.
        let bytes: &[u8] = self.patched.get(&fold(index)).map_or(&held.bytes[..], Vec::as_slice);
        if bytes.len() as u64 > Limits::default().max_small_part_bytes {
            self.shape_data_sets_not_saved("the file's solutions index is larger than DiaCraft reads");
            return Ok(());
        }
        let Ok(tree) = Tree::parse(index, bytes) else {
            self.shape_data_sets_not_saved("the file's solutions index is not XML");
            return Ok(());
        };
        let sc = Scope::empty().enter(&tree.root);
        if !sc.is(&tree.root, "Solutions") {
            self.shape_data_sets_not_saved("the file's solutions index has another root than Solutions");
            return Ok(());
        }
        // The row for the sets, and the relationship it names.
        let row = tree.root.elements().find(|e| sc.enter(e).is(e, "Solution") && e.attr("Name") == Some(SOLUTION_NAME)).map(|row| {
            let rsc = sc.enter(row);
            row.elements().find_map(|e| rsc.enter(e).rel_id(e)).map(str::to_owned)
        });
        match row {
            None => self.add_held_shape_data_sets(index, held, tree),
            Some(None) => {
                self.shape_data_sets_not_saved("the file's solution for them has no relationship");
                Ok(())
            }
            Some(Some(id)) => {
                let leads = held
                    .rels
                    .iter()
                    .find(|r| r.id.eq_ignore_ascii_case(&id) && !r.external)
                    .and_then(|r| resolve(index, &r.target))
                    .map(|n| self.as_held(n));
                match leads.filter(|name| held::plausible(name)) {
                    Some(name) => self.set_shape_data_sets_part(&name),
                    None => {
                        self.shape_data_sets_not_saved("the file's solution for them leads to no part");
                        Ok(())
                    }
                }
            }
        }
    }

    /// A held solutions index with no row for the sets: the row and the relationship to a part of their own are added, and the part is made from the model.
    fn add_held_shape_data_sets(&mut self, index: &str, held: &'a Arc<Part>, tree: Tree) -> R<()> {
        let Some(name) = self.add_held_row(index, held, tree, SOLUTION_NAME)? else {
            self.shape_data_sets_not_saved("the file has no free relationship id for the part");
            return Ok(());
        };
        self.entries.push(Entry { name, ct: CT_SOLUTION.to_owned(), body: Body::ShapeDataSets });
        Ok(())
    }

    /// The part `name` that the file's row for the sets leads to.
    fn set_shape_data_sets_part(&mut self, name: &str) -> R<()> {
        if sets_unread(self.doc) {
            self.shape_data_sets_not_saved(UNREAD);
            return Ok(());
        }
        let Some(held) = self.held_parts.iter().find(|p| fold(&p.name) == fold(name)).copied() else {
            // The reader rebuilt the part: it held nothing but the sets.
            if !self.claim(name) {
                self.shape_data_sets_not_saved("the file's solution for them leads to another part of the drawing");
                return Ok(());
            }
            self.entries.push(Entry { name: name.to_owned(), ct: CT_SOLUTION.to_owned(), body: Body::ShapeDataSets });
            return Ok(());
        };
        match open_part(name, &held.bytes) {
            Err(why) => self.shape_data_sets_not_saved(why),
            // As the drawing has them: the part is written from its own bytes.
            Ok((_, _, sets)) if sets == *self.doc.shape_data_sets => {}
            Ok((tree, at, sets)) => {
                let (out, left) = changed_part(name, tree, at, &sets, &self.doc.shape_data_sets)?;
                if left > 0 {
                    self.warn(undeclared_words(left));
                }
                self.patched.insert(fold(name), out);
            }
        }
        Ok(())
    }
}

/// A sets part as a writer meets it: its tree, where its element is among the root's children, and the sets it holds. `Err` says why a writer leaves the part as it is.
fn open_part(name: &str, bytes: &[u8]) -> Result<(Tree, usize, ShapeDataSets), &'static str> {
    if bytes.len() as u64 > Limits::default().max_solution_part_bytes {
        return Err("the file's part for them is larger than DiaCraft reads");
    }
    let Ok(tree) = Tree::parse(name, bytes) else { return Err("the file's part for them is not XML") };
    let found = element_at(&tree.root).and_then(|at| match tree.root.children.get(at) {
        Some(Node::El(element)) => sets_of(&tree.root, element).ok().map(|sets| (at, sets)),
        _ => None,
    });
    let Some((at, sets)) = found else { return Err("the file's part for them is not one DiaCraft reads, and is left as it is") };
    Ok((tree, at, sets))
}

/// The bytes of the part `name` whose element at `at`, which reads as `held`, gives way to one that says `new`, and how many of its names [`settle_prefixes`] changed. With no XML declaration,
/// as a solution part is written.
fn changed_part(name: &str, mut tree: Tree, at: usize, held: &ShapeDataSets, new: &ShapeDataSets) -> R<(Vec<u8>, usize)> {
    if let Some(Node::El(old)) = tree.root.children.get(at) {
        let made = changed_element(old, held, new);
        if let Some(slot) = tree.root.children.get_mut(at) {
            *slot = Node::El(made);
        }
    }
    let left = settle_prefixes(&mut tree.root, at);
    tree.drop_declaration();
    Ok((build::within(tree.bytes(name)?, Limits::default().max_solution_part_bytes, TOO_LARGE)?, left))
}

/// Settles the prefixes of the element of the sets, the child `at` of `root`, before its part is written: a reader of namespaces refuses a part that uses a prefix nothing declares, and a drawing
/// from a file of another writer may use one. Such an element takes its local name (the part is read by local names, so it says the same), and such an attribute is left out. → how many names
/// were so changed.
fn settle_prefixes(root: &mut El, at: usize) -> usize {
    let above = Scope::empty().enter(root);
    let Some(Node::El(element)) = root.children.get_mut(at) else { return 0 };
    let mut walk = vec![(element, above)];
    let mut changed = 0usize;
    while let Some((el, above)) = walk.pop() {
        let scope = above.enter(el);
        let nowhere = |name: &str| name.split_once(':').is_some_and(|(prefix, _)| !matches!(prefix, "xml" | "xmlns") && !scope.binds(prefix));
        if nowhere(&el.name)
            && let Some((_, local)) = el.name.rsplit_once(':')
        {
            el.name = local.to_owned();
            changed = changed.saturating_add(1);
        }
        let had = el.attrs.len();
        el.attrs.retain(|(name, _)| !nowhere(name));
        changed = changed.saturating_add(had.saturating_sub(el.attrs.len()));
        walk.extend(el.children.iter_mut().filter_map(|node| match node {
            Node::El(child) => Some((child, scope.clone())),
            _ => None,
        }));
    }
    changed
}

/// What a save says of the `left` names of the shape data sets that [`settle_prefixes`] changed.
fn undeclared_words(left: usize) -> String {
    format!(
        "names in the shape data sets have a prefix that nothing declares ({left} of them): the part a save writes has such an element without the prefix, and leaves such an attribute out"
    )
}

/// Whether the drawing came from a package whose shape data sets the reader did not take.
fn sets_unread(doc: &Document) -> bool {
    doc.vsdx.as_deref().is_some_and(|held| held.shape_data_sets_unread)
}
