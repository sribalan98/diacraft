//! The strip's order buttons wait for a shape to move past: with no shape beside the selected ones in the same page or group, no order could change.

use std::collections::HashSet;

use diacraft_engine::doc::{Document, Owner, ShapeList};

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the strip's Bring to Front and Send to Back can change anything, and if not why. The command is the ribbon's, and so is its verdict on a drawing and a selection; the
    /// strip adds that another shape stands in the same page or group as one selected.
    pub(crate) fn mini_order_verdict(&self) -> Result<(), String> {
        self.command_enabled("arrange.order")?;
        let (Some(page), Some(doc)) = (self.ui.edit.selection_page(), self.session().document()) else {
            return Err("nothing is selected".to_owned());
        };
        if has_room_to_move(doc, page, self.ui.edit.selection()) {
            Ok(())
        } else {
            Err("no other shape stands beside the shapes selected on this page or in this group".to_owned())
        }
    }
}

/// Whether, for some shape of `selected` on page `page`, a shape that is not selected stands in the same list: the page's top-level shapes, or the members of the group it is in. A deleted
/// member (a marker the file keeps) is no shape.
fn has_room_to_move(doc: &Document, page: u32, selected: &[u32]) -> bool {
    let Some(top) = doc.shapes_of(Owner::Page(page)) else { return false };
    let selected: HashSet<u32> = selected.iter().copied().collect();
    let mut stack: Vec<&ShapeList> = vec![top];
    while let Some(list) = stack.pop() {
        let (mut has_selected, mut has_other) = (false, false);
        for shape in list.iter() {
            if !shape.del {
                if selected.contains(&shape.id) {
                    has_selected = true;
                } else {
                    has_other = true;
                }
            }
            if has_selected && has_other {
                return true;
            }
            if !shape.children.is_empty() {
                stack.push(&shape.children);
            }
        }
    }
    false
}
