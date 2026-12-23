//! Which sheets a commit works out, and the walks over them.

use std::ops::Range;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef, Sheet, SheetRef};

use crate::recalc::{walk_page, walk_sheets};

/// Which sheets a commit works out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every sheet of the document: the document's, the styles', the pages' and masters', and every shape's.
    Document,
    /// The sheet of the page with this `ID` and the shapes of its part, and nothing else. What an edit on that page can have changed, given
    /// that the edit wrote no cell of a master, a style or another page. A frame function reaches no other page; a cell
    /// that names a cell of another page (`Pages[..]`) is read as it is, and worked out by [`crate::commit_changed_across`], which goes after those
    /// (`pages.rs`). A page that is not there gives an empty commit.
    Page(u32),
    /// A part of [`Scope::Page`]: the shapes at the places from `from` to before `to` of the list of the page with the `ID` `page`, each with its members, and with the shape at place 0 the
    /// page's own sheet. Commits of the parts of a page one after another write what one commit of the page writes, and each remembers the cells of its part and what they read, and no more.
    Shapes { page: u32, from: usize, to: usize },
}

impl Scope {
    /// The scope the `SETF` calls of a commit of this one are settled in: a call may write any cell of its page.
    pub(super) fn settling(self) -> Scope {
        match self {
            Scope::Shapes { page, .. } => Scope::Page(page),
            Scope::Document | Scope::Page(_) => self,
        }
    }

    /// Calls `f` with each sheet of the scope.
    pub(super) fn walk(self, doc: &Document, f: &mut dyn FnMut(&SheetRef, &Sheet)) {
        match self {
            Scope::Document => walk_sheets(doc, f),
            Scope::Page(id) => walk_page(doc, id, f),
            Scope::Shapes { page, from, to } => {
                let Some(found) = doc.page(page) else { return };
                if from == 0 {
                    f(&SheetRef::Page(page), &found.sheet);
                }
                walk_places(&found.shapes, from..to, &mut |path, shape| {
                    // A deleted-member marker is no shape: nothing of it is worked out.
                    if !shape.del {
                        f(&SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.to_vec() }), &shape.sheet);
                    }
                });
            }
        }
    }

    /// Calls `f` with each sheet that [`Scope::walk`] names, and with the shape that holds it where it is a shape's: no address is made for each shape, for the estimate reads a shape's text
    /// and nothing of where the shape is.
    pub(super) fn walk_shapes(self, doc: &Document, f: &mut dyn FnMut(&Sheet, Option<&Shape>)) {
        match self {
            Scope::Document => {
                f(&doc.sheet, None);
                for style in doc.styles.iter() {
                    f(&style.sheet, None);
                }
                for page in doc.pages.iter() {
                    f(&page.sheet, None);
                    sheets_of(&page.shapes, 0..page.shapes.len(), f);
                }
                for master in doc.masters.iter() {
                    f(&master.sheet, None);
                    sheets_of(&master.shapes, 0..master.shapes.len(), f);
                }
            }
            Scope::Page(id) => {
                if let Some(page) = doc.page(id) {
                    f(&page.sheet, None);
                    sheets_of(&page.shapes, 0..page.shapes.len(), f);
                }
            }
            Scope::Shapes { page, from, to } => {
                if let Some(page) = doc.page(page) {
                    if from == 0 {
                        f(&page.sheet, None);
                    }
                    sheets_of(&page.shapes, from..to, f);
                }
            }
        }
    }
}

/// Calls `f` with the sheet of each shape at the places `places` of `list` and of each member of them, and with the shape.
fn sheets_of(list: &ShapeList, places: Range<usize>, f: &mut dyn FnMut(&Sheet, Option<&Shape>)) {
    walk_places(list, places, &mut |_, shape| f(&shape.sheet, Some(shape)));
}

/// Calls `f` with the shapes at the places `places` of `list`, each before its members, down to [`MAX_SHAPE_DEPTH`], and with the path of each from the list.
fn walk_places(list: &ShapeList, places: Range<usize>, f: &mut dyn FnMut(&[u32], &Shape)) {
    let mut stack: Vec<(&ShapeList, Range<usize>)> = vec![(list, places.start..places.end.min(list.len()))];
    let mut path: Vec<u32> = Vec::new();
    while let Some((list, left)) = stack.last_mut() {
        let list = *list;
        let Some((shape, place)) = left.next().and_then(|at| list.get(at).zip(u32::try_from(at).ok())) else {
            stack.pop();
            path.pop();
            continue;
        };
        path.push(place);
        f(&path, shape);
        if path.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0..shape.children.len()));
        } else {
            path.pop();
        }
    }
}
