//! What the document file says of one group: its `ID` when it keeps one, its links to a master (a group dropped from a master of several shapes is an instance of it, and a group inside one stands for a shape of it), and the cells, whole sections and removals that are put over what the markup gave.

use super::names::Gone;
use diacraft_doc::Shape;
use std::sync::Arc;

/// What the document file says of one group: its `ID` when it keeps one, its links to a master (a group dropped from a master of several shapes is an instance
/// of it, and a group inside one stands for a shape of it), and the cells, whole sections and removals that are put over what the markup gave.
pub(crate) struct GroupEntry {
    pub id: Option<u32>,
    pub master: Option<u32>,
    pub master_shape: Option<u32>,
    pub cells: diacraft_doc::Cells,
    pub sections: Vec<Arc<diacraft_doc::Section>>,
    pub gone: Vec<Gone>,
    /// The VSDX data the group carries: its shell and the stamp it is judged by.
    pub item: Option<super::super::items::GroupItem>,
    /// Whether a `group` element made the entry; false for one made for an item alone.
    pub entry: bool,
    /// The group's frame that is not the box of its members, which the entry keeps: read back while the box of the members the reader finds is the one it was
    /// written beside.
    pub frame: Option<crate::write::elements::groups::KeptFrame>,
    /// The standard glue id each of the group's first four connection rows is on, when its entry says so (item 5): a connector end that names id *i* of the
    /// group is glued to the row that holds *i* here, and not to row *i* by the fixed map.
    pub sides: Option<[u32; 4]>,
    /// The deleted-member markers of the group, each with how many member shapes come before it.
    pub markers: Vec<(u32, Arc<Shape>)>,
}

impl GroupEntry {
    /// Whether the entry holds nothing but the VSDX data of a group (it was made for an item and no entry of the file's own named the group): an item whose group is gone is dropped silently.
    pub(crate) fn is_item_only(&self) -> bool {
        !self.entry
    }
}
