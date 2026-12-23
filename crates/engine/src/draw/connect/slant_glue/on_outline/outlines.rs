//! The outlines of the shapes that legs end on, each read once for a call, all within one page's budget of outline reading ([`Budget::page`]).

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, MAX_SHAPE_DEPTH, ShapeRef, ShapeType, SheetRef};
use kurbo::BezPath;

use super::{Edge, MAX_PIECES};
use crate::draw::Reader;
use crate::draw::obstacle::flags_of;
use crate::snap::geometry::MAX_BOX_MEMBERS;
use crate::snap::{Budget, Purpose, outline_for};

/// `ShapeFixedCode` flag 128: glue to the shape goes to its alignment box, not its outline.
const GLUE_TO_BOX: u8 = 128;

/// The outlines of the shapes that legs end on, each read once for a call, all within one page's budget of outline reading ([`Budget::page`]).
pub(crate) struct Outlines {
    /// By shape `ID`, the paths once read; `None` for a shape that keeps its box.
    held: BTreeMap<u32, Option<Vec<BezPath>>>,
    budget: Budget,
}

impl Outlines {
    /// Reads the outline of shape `id`, at `at`, the first time it is asked for.
    pub(crate) fn read(&mut self, reader: &Reader<'_>, id: u32, at: &ShapeRef) {
        if !self.held.contains_key(&id) {
            let paths = self.outline(reader, at);
            self.held.insert(id, paths);
        }
    }

    /// The outline of the shape at `at` as [`Outlines::read`] reads it, the first time it is asked for: the box for a shape that keeps its box. The shape is held by its `ID`, which
    /// is the one of the shape on the page the call is about.
    pub(crate) fn edge_of(&mut self, reader: &Reader<'_>, at: &ShapeRef) -> Edge<'_> {
        let Some(id) = reader.doc().shape(at).map(|shape| shape.id) else { return Edge::Box };
        self.read(reader, id, at);
        self.edge(id)
    }

    /// The outline of shape `id` as [`Outlines::read`] read it: the box for a shape not read.
    pub(crate) fn edge(&self, id: u32) -> Edge<'_> {
        match self.held.get(&id) {
            Some(Some(paths)) => Edge::Paths(paths),
            _ => Edge::Box,
        }
    }

    /// The paths of the shape at `at` and of its members on the page, in drawing units, as `snap::geometry::path_box` walks a group: a member that paints nothing is left out,
    /// and a picture is its box. `None` for a shape whose `ShapeFixedCode` holds 128, one that draws no path, one whose sections the budget left out, a group of more than
    /// [`MAX_BOX_MEMBERS`] shapes, and an outline of more than [`MAX_PIECES`] pieces.
    fn outline(&mut self, reader: &Reader<'_>, at: &ShapeRef) -> Option<Vec<BezPath>> {
        if flags_of(reader.number(&SheetRef::Shape(at.clone()), "ShapeFixedCode")) & GLUE_TO_BOX != 0 {
            return None;
        }
        let (mut stack, mut seen, mut paths) = (vec![at.clone()], 0_usize, Vec::new());
        while let Some(cur) = stack.pop() {
            seen += 1;
            let shape = reader.doc().shape(&cur);
            if seen > MAX_BOX_MEMBERS {
                return None;
            }
            let Some(shape) = shape.filter(|shape| !shape.del && shape.kind != ShapeType::Guide) else { continue };
            if cur.path.len() < MAX_SHAPE_DEPTH {
                for i in 0..shape.children.len() {
                    let Ok(i) = u32::try_from(i) else { break };
                    let mut path = cur.path.clone();
                    path.push(i);
                    stack.push(ShapeRef { owner: cur.owner, path });
                }
            }
            if shape.kind == ShapeType::Foreign {
                let [a, b, c, d] = reader.corners(&cur);
                let mut frame = BezPath::new();
                frame.move_to(a);
                [b, c, d].into_iter().for_each(|p| frame.line_to(p));
                frame.close_path();
                paths.push(frame);
                continue;
            }
            if paints_nothing(reader, &SheetRef::Shape(cur.clone())) {
                continue;
            }
            // A scale of 1: the paths in the page's drawing units, the frame the boxes and the ends are in.
            let built = outline_for(reader, &cur, 1.0, &mut self.budget, Purpose::Box);
            if built.too_big > 0 {
                return None;
            }
            paths.extend(built.paths);
        }
        let pieces: usize = paths.iter().map(|path| path.elements().len()).sum();
        (pieces > 0 && pieces <= MAX_PIECES).then_some(paths)
    }
}

impl Default for Outlines {
    fn default() -> Outlines {
        Outlines { held: BTreeMap::new(), budget: Budget::page() }
    }
}

/// Whether the shape at `sheet` holds a `LinePattern` and a `FillPattern` of 0, its own or its master's: it draws no line and no fill, as a group's name box, and the page paints
/// nothing of its paths.
fn paints_nothing(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    ["LinePattern", "FillPattern"].iter().all(|name| reader.is_set(sheet, &CellAddr::direct(name)) && reader.number(sheet, name) == 0.0)
}
