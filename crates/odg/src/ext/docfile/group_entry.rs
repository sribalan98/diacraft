//! What the document file says of one group: its `ID` when it keeps one, its links to a master (a group dropped from a master of several shapes is an instance of it, and a group inside one stands for a shape of it), and the cells, whole sections and removals that are put over what the markup gave.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::Shape;

use super::names::Gone;

/// The attributes a group's entry is found by.
pub(super) const KEY: [&str; 4] = ["page", "page-nth", "name", "nth"];

/// The attribute of a group's entry that says what became of the words of its master, and its one value ([`GroupEntry::no_words`]).
pub(super) const ATTR_WORDS: &str = "words";
pub(super) const NO_WORDS: &str = "none";

/// What the document file says of one group: its `ID` when it keeps one, its links to a master (a group dropped from a master of several shapes is an instance
/// of it, and a group inside one stands for a shape of it), and the cells, whole sections and removals that are put over what the markup gave.
pub(crate) struct GroupEntry {
    pub id: Option<u32>,
    /// The name the group was given, when the file holds it under another: the entry is found by the one the file has.
    pub given: Option<Arc<str>>,
    pub master: Option<u32>,
    pub master_shape: Option<u32>,
    /// Whether the group took the words of its master away: it shows none, and has a text of its own that is empty.
    pub no_words: bool,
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
    /// Where the ends of a group that is a one-dimensional shape are in the group's own frame, and what each is glued to (item 5).
    pub ends: Option<crate::write::elements::groups::KeptEnds>,
    pub connects: Vec<crate::ext::payload::Glue>,
    /// The deleted-member markers of the group, each with how many member shapes come before it.
    pub markers: Vec<(u32, Arc<Shape>)>,
}

/// Which groups of a page DiaCraft's document file carries data for ([`super::groups_needing_a_key`]).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct GroupKeys {
    /// The `ID`s of the groups that [`super::group_entries_of`] makes an entry for, or the item of their VSDX data: **a group with data of its own** (a cell or a section the file's markup does not give
    /// a group, on the model path), a link to a master, or an `ID` that another shape names.
    pub ids: HashSet<u32>,
    /// Those among them whose entry holds data or a link to a master: a save refuses such an entry for a group whose name is not its own, and keeps any other by the group's place.
    pub data: HashSet<u32>,
    /// The steps the walk took.
    pub steps: u64,
    /// The walk was asked for more steps than the room it was given, and stopped: `ids` is then not all of them.
    pub over: bool,
}

impl GroupEntry {
    /// Whether the entry holds nothing but the VSDX data of a group (it was made for an item and no entry of the file's own named the group): an item whose group is gone is dropped silently.
    pub(crate) fn is_item_only(&self) -> bool {
        !self.entry
    }
}

/// Whether an element this build made for a group is the group's `group` entry, and not the item of its VSDX data, which [`super::group_entries_of`] makes beside it.
pub(crate) fn is_group_entry(entry: &El) -> bool {
    entry.name.ends_with(":group")
}

/// The entry of a group with its key and its `ID`, and nothing else of it.
pub(super) fn number_alone(entry: &El) -> El {
    let attrs = entry.attrs.iter().filter(|(key, _)| KEY.contains(&key.as_str()) || key == "id").cloned().collect();
    El { name: entry.name.clone(), attrs, children: Vec::new() }
}
