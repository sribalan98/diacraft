//! The children of a page or master content part: its shapes, its connects and what its root keeps.

use std::collections::HashSet;

use diacraft_doc::{Connects, Kept, SharedVec};
use diacraft_opc::xml::{El, Node};

use crate::error::VsdxError;
use crate::ns::{Scope, ScopeExt};
use crate::read::held::Derived;
use crate::read::reader::{Parsed, Reader, RelMap};
use crate::read::shape::PartState;

impl Reader<'_> {
    /// The `Parsed` part and the children of `root`: its `Shapes` and `Connects`, and the rest kept around them.
    pub(super) fn content_children(
        &mut self,
        root: &El,
        sc: &Scope,
        name: &str,
        is_master: bool,
        rels: &RelMap,
        root_kept: &mut Kept,
    ) -> Result<(Parsed, Derived, Kept, Kept), VsdxError> {
        let mut ps = PartState { name, is_master, rels, shapes: 0, markers: 0, ids: HashSet::new(), derived: Derived::default() };
        let mut parsed =
            Parsed { shapes: SharedVec::new(), connects: Connects::new(), ext: Vec::new(), shape_count: 0, markers: 0, items: 0, cells: 0 };
        let (mut shapes_seen, mut connects_seen) = (false, false);
        let (mut shapes_kept, mut connects_kept) = (Kept::default(), Kept::default());
        let mut typed = 0usize;
        for node in &root.children {
            let Node::El(child) = node else {
                self.pass_other(&mut root_kept.kept, typed, node)?;
                continue;
            };
            let csc = sc.enter(child);
            if csc.ns_of(child).is_ours() && child.is("Shapes") && !shapes_seen {
                shapes_seen = true;
                let (list, rest) = self.read_shapes(&mut ps, child, &csc, 1, None)?;
                parsed.shapes = list;
                shapes_kept = rest;
                typed += 1;
            } else if csc.ns_of(child).is_ours() && child.is("Connects") && !connects_seen {
                connects_seen = true;
                let (list, rest) = self.read_connects(child, &csc)?;
                parsed.connects = list;
                connects_kept = rest;
                typed += 1;
            } else {
                self.pass_element(&mut root_kept.kept, typed, child)?;
            }
        }
        parsed.shape_count = ps.shapes;
        parsed.markers = ps.markers;
        Ok((parsed, ps.derived, shapes_kept, connects_kept))
    }
}
