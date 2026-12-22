//! What of a drawing the spelling check reads, and in what order: the pages, the shapes of each and whether each is read.
//!
//! **The order** is the foreground pages and then the background pages, each in the drawing's order, and on a page the shapes from back to front, a group before its members,
//! depth first. Masters are not read. **A shape is not read** when its `NoProofing` or its `HideText` is on, or when every layer it lists is hidden. **A shape is read and
//! not edited** when its `LockTextEdit` is on, or when a layer it lists is locked.

use std::collections::HashMap;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Resolver, ShapeRef, SheetRef};

use crate::draw::Reader;
use crate::draw::layers::{Layer, MemberBudget, read_layers, shape_layers_worked, standing_of};
use crate::draw::worked::Worked;

/// A shape of a page.
#[derive(Clone, Debug)]
pub(crate) struct Step {
    pub at: ShapeRef,
    pub id: u32,
    /// How many shapes of the same `ID` come before it on the page (a file may hold an `ID` twice).
    pub nth: u32,
}

/// Whether a shape that is read may be edited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Standing {
    /// `LockTextEdit` is on.
    pub text_locked: bool,
    /// A layer it lists is locked.
    pub layer_locked: bool,
}

/// One drawing being read: the resolver and the layer tables are made once for the call.
pub(crate) struct Reading<'a> {
    doc: &'a Document,
    pub res: Resolver<'a>,
    reader: Reader<'a>,
    worked: Worked<'a>,
    layers: HashMap<u32, Vec<Layer>>,
    budget: MemberBudget,
}

impl<'a> Reading<'a> {
    pub(crate) fn new(doc: &'a Document) -> Reading<'a> {
        Reading {
            doc,
            res: Resolver::new(doc),
            reader: Reader::new(doc),
            worked: Worked::new(doc),
            layers: HashMap::new(),
            budget: MemberBudget::default(),
        }
    }

    fn on(&self, sheet: &SheetRef, cell: &str) -> bool {
        let value = self.reader.number(sheet, cell);
        value != 0.0 && !value.is_nan()
    }

    /// Whether the shape at `at` of `page` is read, and whether it may be edited; `None` for one that is not read.
    pub(crate) fn standing(&mut self, page: u32, at: &ShapeRef) -> Option<Standing> {
        let sheet = SheetRef::Shape(at.clone());
        if self.on(&sheet, "NoProofing") || self.on(&sheet, "HideText") {
            return None;
        }
        let shape = self.doc.shape(at)?;
        let table = self.layers.entry(page).or_insert_with(|| read_layers(self.doc, page).unwrap_or_default());
        let list = if table.is_empty() {
            Vec::new()
        } else {
            // A list past the budget reads as no list: the shape is read.
            shape_layers_worked(&self.worked, || sheet.clone(), shape, &mut self.budget).unwrap_or_default()
        };
        let by_ix: HashMap<u32, &Layer> = table.iter().filter(|layer| list.contains(&layer.ix)).map(|layer| (layer.ix, layer)).collect();
        let layers = standing_of(&list, &by_ix);
        if layers.hidden {
            return None;
        }
        Some(Standing { text_locked: self.on(&sheet, "LockTextEdit"), layer_locked: layers.locked })
    }
}

/// The pages in the order the check walks them.
pub(crate) fn page_order(doc: &Document) -> Vec<u32> {
    let mut pages: Vec<u32> = doc.pages.iter().filter(|page| !page.background).map(|page| page.id).collect();
    pages.extend(doc.pages.iter().filter(|page| page.background).map(|page| page.id));
    pages
}

/// The shapes of `page` in reading order. A deleted member's marker is no shape.
pub(crate) fn page_shapes(doc: &Document, page: u32) -> Vec<Step> {
    let owner = Owner::Page(page);
    let mut out = Vec::new();
    let mut seen: HashMap<u32, u32> = HashMap::new();
    let Some(top) = doc.shapes_of(owner) else { return out };
    // An explicit stack, so that a deep nesting cannot overflow: the members of a shape go on it in reverse, to come off back to front.
    let mut stack: Vec<(ShapeRef, _)> = Vec::new();
    for (index, shape) in top.iter().enumerate().rev() {
        if let Ok(index) = u32::try_from(index) {
            stack.push((ShapeRef::top(owner, index), shape));
        }
    }
    while let Some((at, shape)) = stack.pop() {
        if shape.del {
            continue;
        }
        let nth = seen.entry(shape.id).or_insert(0);
        out.push(Step { at: at.clone(), id: shape.id, nth: *nth });
        *nth = nth.saturating_add(1);
        if at.path.len() >= MAX_SHAPE_DEPTH {
            continue;
        }
        for (index, child) in shape.children.iter().enumerate().rev() {
            if let Ok(index) = u32::try_from(index) {
                stack.push((at.child(index), child));
            }
        }
    }
    out
}
