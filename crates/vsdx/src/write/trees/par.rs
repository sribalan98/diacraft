//! The patch of the parts of pages and masters on more than one thread: what an edit that touched the shapes of several pages costs is the patch of each page's tree, which are
//! independent of one another, so they are made together and put in the plan in the order the pages have. See [`crate::write::write_with_threads`].

use diacraft_doc::{Connects, ShapeList};
use diacraft_opc::xml::{El, Node};

use super::build::{self, connects_el, shapes_el};
use crate::ns::Scope;
use crate::write::{R, WriteError, trees::patch};

/// The most bytes that the trees of the page and master parts being patched at once may take together: a tree of a part is many times its bytes (a read of the file holds the same), and a save
/// that patches the three pages of a drawing at once holds three. A part charged more than this is patched when no other is.
const REWRITE_WINDOW: usize = 640 << 20;

/// What a tree of a part is charged, in bytes of tree for each byte of the part: measured on pages of the reader's own diagram shapes (a part of 6.6 MB took 66 MB of tree and its bytes).
const TREE_PER_PART_BYTE: usize = 10;

/// A page or master part to patch: its name, what its root must be, and the shapes and connects it had and has. What `Plan::rewrite_all` runs: a function of these and of the bytes of the part,
/// so that it may run on any thread.
pub(in crate::write) struct Rewrite<'r> {
    pub(in crate::write) part: String,
    pub(in crate::write) root: &'static str,
    pub(in crate::write) shapes: (&'r ShapeList, &'r ShapeList),
    pub(in crate::write) connects: (&'r Connects, &'r Connects),
    /// The new shapes name relationships the save made in the part's relationships (pictures new to the page: `page_rows::Plan::dress_new_pictures`): their `Rel`s need the prefix `r`.
    pub(in crate::write) rels_made: bool,
}

impl Rewrite<'_> {
    /// The bytes of tree that patching a part of `bytes` bytes holds, for the window of the patches in flight.
    pub(in crate::write) fn charge(&self, bytes: usize) -> usize {
        bytes.saturating_mul(TREE_PER_PART_BYTE)
    }

    /// The part patched at the shapes and connects that differ: the tree of `bytes`, with the shapes and the connects changed as [`patch`] changes them, written again.
    pub(in crate::write) fn run(&self, bytes: &[u8]) -> R<Vec<u8>> {
        crate::fault::strike_rewrite(self.root);
        let (part, root, shapes) = (self.part.as_str(), self.root, self.shapes);
        // A derived record is no element of the part: the part had none for it and is given none.
        let written = (self.connects.0.written(), self.connects.1.written());
        let connects = (&written.0, &written.1);
        let (mut tree, _room) = build::open_tree(part, Some(bytes), root, "a page or master part is not in the file")?;
        let sc = Scope::empty().enter(&tree.root);
        // A `Rel` the save writes names its relationship by the prefix `r`: a root that binds none is given the binding, and one that binds it elsewhere has each `Rel` declare its own
        // (`build::ForeignR`), as a part the writer makes does.
        let foreign_r = tree.root.attr("xmlns:r").is_some_and(|uri| uri != crate::ns::NS_REL);
        if self.rels_made && tree.root.attr("xmlns:r").is_none() {
            tree.root.attrs.push(("xmlns:r".to_owned(), crate::ns::NS_REL.to_owned()));
        }
        let _r = build::ForeignR::enter_foreign(self.rels_made && foreign_r);
        let prefix = tree.root.prefix().to_owned();
        let find = |root: &El, local: &str| root.children.iter().position(|n| matches!(n, Node::El(e) if sc.enter(e).is(e, local)));
        match find(&tree.root, "Shapes") {
            Some(at) => {
                if let Some(Node::El(el)) = tree.root.children.get_mut(at) {
                    let esc = sc.enter(el);
                    patch::patch_shapes(el, &esc, shapes.0, shapes.1)?;
                }
            }
            None => {
                if !shapes.0.is_empty() {
                    return Err(WriteError::Mismatch("a part lacks the shapes the model was read from"));
                }
                if !shapes.1.is_empty() {
                    // Every shape here is new to the part: one that shows a picture no relationship names is refused, as `patch_shapes` refuses it (written here, it lost its picture).
                    for shape in shapes.1.iter() {
                        patch::refuse_a_new_picture(shape)?;
                    }
                    let mut made = shapes_el(shapes.1, 0)?;
                    build::with_prefix(&mut made, &prefix);
                    tree.root.children.insert(0, Node::El(made));
                }
            }
        }
        match find(&tree.root, "Connects") {
            Some(at) => {
                if let Some(Node::El(el)) = tree.root.children.get_mut(at) {
                    let esc = sc.enter(el);
                    patch::patch_connects(el, &esc, connects.0, connects.1)?;
                }
            }
            None => {
                if !connects.0.is_empty() {
                    return Err(WriteError::Mismatch("a part lacks the connects the model was read from"));
                }
                if !connects.1.is_empty() {
                    let mut made = connects_el(connects.1);
                    build::with_prefix(&mut made, &prefix);
                    tree.root.children.push(Node::El(made));
                }
            }
        }
        tree.bytes(part)
    }
}

/// The parts of `work` (a job and the bytes of its part) patched on up to `threads` threads, in the order of `work`: the first that failed is the error, and a worker that panicked is
/// [`WriteError::Worker`] in its place. The trees in flight are held to [`REWRITE_WINDOW`].
pub(in crate::write) fn patch_together(threads: usize, work: &[(&Rewrite<'_>, &[u8])]) -> R<Vec<Vec<u8>>> {
    let mut tasks: Vec<diacraft_container::par::Ordered<'_, R<Vec<u8>>>> = Vec::new();
    tasks.try_reserve_exact(work.len()).map_err(|_| WriteError::Limit("the parts to patch do not fit in memory"))?;
    for &(job, bytes) in work {
        tasks.push(diacraft_container::par::Ordered { charge: job.charge(bytes.len()), task: Box::new(move || job.run(bytes)) });
    }
    let mut outs: Vec<Vec<u8>> = Vec::new();
    outs.try_reserve_exact(work.len()).map_err(|_| WriteError::Limit("the parts to patch do not fit in memory"))?;
    for result in diacraft_container::par::run_ordered(threads, REWRITE_WINDOW, tasks) {
        outs.push(result.map_err(|_| WriteError::Worker("patched a page or master part"))??);
    }
    Ok(outs)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/trees/par/tests.rs"]
mod tests;
