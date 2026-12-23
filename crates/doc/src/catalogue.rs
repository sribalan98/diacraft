//! What the batch specs say about each cell, as data: its class, which decides the sheets it is looked for on, the kind of
//! value that gives its default, and the formula a few cells read when they are missing.
//!
//! The table in [`table`] comes from the specification's cell tables and the batches' "At a glance" tables, but for the batches
//! names. Nothing here is a closed list: a cell no batch lists is [`CellClass::Unlisted`], and kept and
//! resolved all the same. A listed cell has the kind its batch's Type gives, whatever else the batch says of how it reads (the page layout's eight
//! spacing cells are `vScalar` there and [`ValueKind::Scalar`] here), and a default a batch sets by project rule
//! is no kind but the reader's to apply, as `render` does. Names match exactly, in case (`pinx` is not `PinX`), as a file's cells are
//! read; **a formula's reference names a cell without regard to case** ([`direct_cell_spelling`]).

mod cell_class;
mod cell_info;

pub(crate) mod display;
mod table;
pub(crate) mod write_order;

pub use cell_class::{CellClass, Family};
pub use cell_info::CellInfo;
pub use display::{
    DISPLAY_ORDER, DisplaySection, SECTION_SPELLINGS, SectionKind, SectionRules, SheetKind, display_group, display_section, ix_to_row_number,
    next_row_number, row_number_to_ix, section_spelling,
};

pub(crate) use cell_class::DirectEntry;

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::{CellAddr, ValueKind};

/// The names of the 17 predefined sections, which are `Section` elements in a file.
pub const SECTION_NAMES: [&str; 17] = [
    "Geometry",
    "Connection",
    "Control",
    "Scratch",
    "FillGradient",
    "LineGradient",
    "Character",
    "Paragraph",
    "Tabs",
    "Field",
    "Property",
    "User",
    "Hyperlink",
    "Actions",
    "ActionTag",
    "Layer",
    "Reviewer",
];

pub(crate) struct RowEntry {
    pub section: &'static str,
    pub name: &'static str,
    pub class: CellClass,
    pub kind: ValueKind,
}

/// The names the table lists directly under a sheet, by their lower-case spelling, and the longest of them in bytes. A spelling that two names share (there is none) maps to nothing.
struct Folded {
    by_lower: HashMap<String, Option<&'static str>>,
    longest: usize,
}

/// How the rows of a section are keyed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keying {
    /// By `N`.
    Named,
    /// By `IX`.
    Indexed,
    /// Either: `Connection`, whose rows may be named or not, and any section no spec lists.
    Either,
}

/// What the catalogue says of the cell `name`, directly under a sheet when `section` is `None` and inside a row of the
/// section element `section` otherwise. A cell it does not list is [`CellClass::Unlisted`].
pub fn cell_info(section: Option<&str>, name: &str) -> CellInfo {
    match section {
        None => table::DIRECT
            .binary_search_by(|e| e.name.cmp(name))
            .ok()
            .and_then(|i| table::DIRECT.get(i))
            .map_or(CellInfo::UNLISTED, |e| CellInfo { class: e.class, kind: e.kind, default_formula: e.default_formula, listed: true }),
        Some(section) => row_entry(section, name)
            .or_else(|| (section == "Tabs").then(|| row_entry(section, name.trim_end_matches(|c: char| c.is_ascii_digit()))).flatten())
            .map_or(CellInfo::UNLISTED, |e| CellInfo { class: e.class, kind: e.kind, default_formula: None, listed: true }),
    }
}

fn row_entry(section: &str, name: &str) -> Option<&'static RowEntry> {
    table::ROWS.binary_search_by(|e| (e.section, e.name).cmp(&(section, name))).ok().and_then(|i| table::ROWS.get(i))
}

/// The class of the cells of a section, when every cell the catalogue lists in it has the same one; the class that decides
/// which sheets a whole row is merged from. [`CellClass::Unlisted`] for a section no batch lists.
pub fn section_class(section: &str) -> CellClass {
    section_classes().get(section).copied().unwrap_or(CellClass::Unlisted)
}

/// The class of each section whose listed cells share one.
fn section_classes() -> &'static HashMap<&'static str, CellClass> {
    static CLASSES: OnceLock<HashMap<&'static str, CellClass>> = OnceLock::new();
    CLASSES.get_or_init(|| {
        let mut classes: HashMap<&'static str, CellClass> = HashMap::new();
        for entry in table::ROWS {
            classes
                .entry(entry.section)
                .and_modify(|class| {
                    if *class != entry.class {
                        *class = CellClass::Unlisted;
                    }
                })
                .or_insert(entry.class);
        }
        classes
    })
}

/// The catalogue's own copy of a cell name, so that the many cells with a known name share one allocation.
pub(crate) fn known_cell_name(name: &str) -> Option<&'static str> {
    table::NAMES.binary_search(&name).ok().and_then(|i| table::NAMES.get(i)).copied()
}

fn folded_direct_names() -> &'static Folded {
    static FOLDED: OnceLock<Folded> = OnceLock::new();
    FOLDED.get_or_init(|| {
        let mut by_lower: HashMap<String, Option<&'static str>> = HashMap::with_capacity(table::DIRECT.len());
        let mut longest = 0;
        for entry in table::DIRECT {
            longest = longest.max(entry.name.len());
            // A second name with the same spelling in lower case makes the match ambiguous, and no name is matched by it.
            by_lower.entry(entry.name.to_ascii_lowercase()).and_modify(|held| *held = None).or_insert(Some(entry.name));
        }
        Folded { by_lower, longest }
    })
}

/// The cell the table lists directly under a sheet that `name` names **without regard to letter case**: the table's own spelling (`WIDTH` is `Width`), or `None` for a name that is
/// none of them in any case. **A cell named in a formula's reference is the cell in any case** (`WIDTH/1 in*12` read `Width`, observed in the reference application on the project's
/// test PC, 2026-11-27); the names a file holds still match exactly, so a cell written `pinx` in a file is an unknown cell, and a reference to `pinx` reads `PinX`.
/// The exact spelling is one binary search; any other is one lower-casing of a name no longer than the longest the table lists.
pub fn direct_cell_spelling(name: &str) -> Option<&'static str> {
    if let Ok(at) = table::DIRECT.binary_search_by(|entry| entry.name.cmp(name)) {
        return table::DIRECT.get(at).map(|entry| entry.name);
    }
    let folded = folded_direct_names();
    if name.len() > folded.longest {
        return None;
    }
    folded.by_lower.get(name.to_ascii_lowercase().as_str()).copied().flatten()
}

/// How the rows of the section `name` are keyed.
pub fn keying(name: &str) -> Keying {
    match name {
        "User" | "Property" | "Actions" | "Control" | "Hyperlink" | "ActionTag" => Keying::Named,
        "Character" | "Field" | "FillGradient" | "Geometry" | "Layer" | "LineGradient" | "Paragraph" | "Reviewer" | "Scratch" | "Tabs" => {
            Keying::Indexed
        }
        _ => Keying::Either,
    }
}

/// Whether a row that an instance holds of its own carries the type `T` of the master's row it overrides, in the section `name`: the `Geometry` section, whose every row has
/// a `T` in the files of the sample-file run ("Every `Geometry` row has a `T`"), and so has the row of an instance that holds only the cells that differ from the
/// master's. **`Connection` is not one**: its rows hold a `T` in some files and none in others, and "absent on a partial local row" is how the files write the
/// row of an instance, so a row of that section is left as the master's has it. No other section has a row type.
pub(crate) fn rows_inherit_type(name: &str) -> bool {
    name == "Geometry"
}

/// Whether the cell at `addr` is looked for on its own sheet and nowhere else ([`CellClass::LocalOnly`]).
pub(crate) fn local_only(addr: &CellAddr) -> bool {
    cell_info(addr.section.as_ref().map(|k| k.name.as_str()), addr.cell.as_str()).class == CellClass::LocalOnly
}

/// The names of the cells the catalogue lists directly under a sheet, and of those in rows, as `(section, name)`; for tests
/// and tools that check the table against the specs.
pub fn listed_cells() -> impl Iterator<Item = (Option<&'static str>, &'static str, CellClass)> {
    let direct = table::DIRECT.iter().map(|e| (None, e.name, e.class));
    let rows = table::ROWS.iter().map(|e| (Some(e.section), e.name, e.class));
    direct.chain(rows)
}
