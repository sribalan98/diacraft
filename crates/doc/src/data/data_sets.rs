//! Data sets: the tables a drawing imports from local files and links to its shapes (part A).
//!
//! **A data set is a snapshot stored in the drawing**, shown with the source file absent; the link runs one way, from the file to the
//! drawing. Ids are never given again: neither [`DataSets::next_id`] nor [`DataSet::next_row_id`] moves back. [`DataSets`] holds
//! each [`DataSet`] behind an `Arc` and its rows in a [`SharedVec`](crate::SharedVec), so a clone takes a count and an edit of a setting copies no
//! row, and a map from shape to row links a shape to at most one row of a set. [`WindowState`] is view state, changed as no
//! undo step. A set read from a `.vsdx` keeps what no field says ([`FileRecord`], [`SetsRecord`]) for its save, and one
//! DiaCraft cannot read in full is [`ReadOnly`]. The caps ([`MAX_DATA_SETS`] and its kin) hold at each door: [`DataSets::add`]
//! is the import's, [`DataSet::new`] and [`DataSets::from_parts`] are a file reader's.

mod column;
mod column_type;
mod connection;
mod data_set;
mod key_value;
mod link_replace;
mod markup;
mod read_only;
mod settings;
mod source_kind;

pub use column::{Column, DEFAULT_COLUMN_WIDTH};
pub use column_type::ColumnType;
pub use connection::Connection;
pub use data_set::{DataSet, LinkRule, LinkTarget};
pub use key_value::KeyValue;
pub use link_replace::LinkReplace;
pub use markup::{DataRecord, RecordMarkup};
pub use read_only::ReadOnly;
pub use settings::{OPTION_KEY_FIXED, OPTION_NO_COPIED_LINKS, OPTION_NOT_IN_WINDOW, Settings};
pub use source_kind::SourceKind;

use crate::sheet::raw::{Passthrough, RawAttrs};
use crate::{TextProblem, check_text, page_name_key};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Most data sets a drawing holds.
pub const MAX_DATA_SETS: usize = 64;

/// Most data connections a connections list holds, and the most connections no data set names that a drawing keeps.
pub const MAX_DATA_CONNECTIONS: usize = 1_024;

/// Most columns a data set holds.
pub const MAX_DATA_COLUMNS: usize = 256;

/// Most rows a data set holds.
pub const MAX_DATA_ROWS: usize = 16_384;

/// Most shapes one row links to.
pub const MAX_ROW_LINKS: usize = 4_096;

/// Most shapes one command links, unlinks or creates: as many as any command names, so that a selection is taken whole.
pub const MAX_SHAPES_PER_DATA_COMMAND: usize = crate::MAX_SHAPES_NAMED;

/// Most pairs one run of Link Data matches by, and a data set keeps (project rule).
pub const MAX_LINK_RULES: usize = 8;

/// Least and most pixels the commands make a column wide; a width a file holds is kept as it is.
pub const MIN_COLUMN_WIDTH: u32 = 16;
pub const MAX_COLUMN_WIDTH: u32 = 2_000;

/// What can be wrong with a data set, a column, a row or a link. Each says the cap or the thing it means, and a call that gets one has changed nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DataSetError {
    #[error("a drawing holds at most {max} data sets", max = MAX_DATA_SETS)]
    TooManySets,
    #[error("a data set holds at most {max} columns", max = MAX_DATA_COLUMNS)]
    TooManyColumns,
    #[error("a data set holds at most {max} rows", max = MAX_DATA_ROWS)]
    TooManyRows,
    #[error("a row links to at most {max} shapes", max = MAX_ROW_LINKS)]
    TooManyLinks,
    #[error("a data set needs at least one column")]
    NoColumns,
    #[error("no data set has id {0}")]
    NoSuchSet(u32),
    #[error("data set {0} is used by more than one data set")]
    DuplicateSet(u32),
    #[error("data set {set} has no row {row}")]
    NoSuchRow { set: u32, row: u32 },
    #[error("row {row} is in the data set more than once")]
    DuplicateRow { row: u32 },
    #[error("data set {set} has no column called \"{column}\"")]
    NoSuchColumn { set: u32, column: String },
    #[error("two columns of the data set are called \"{0}\"")]
    DuplicateColumn(String),
    #[error("a row needs one value for each column")]
    WrongValueCount,
    #[error("the data set's name {0}")]
    BadName(TextProblem),
    #[error("another data set is called \"{0}\" (names are compared without regard to case)")]
    NameTaken(String),
    #[error("the column's name {0}")]
    BadColumnName(TextProblem),
    #[error("another column of this data set is called \"{0}\" (names are compared without regard to case)")]
    ColumnNameTaken(String),
    #[error("a column is from {min} to {max} pixels wide", min = MIN_COLUMN_WIDTH, max = MAX_COLUMN_WIDTH)]
    BadWidth,
    #[error("a column's place is from 0 to {0}")]
    BadPlace(usize),
    #[error("a shape links to one row of a data set once")]
    DuplicateLink,
    #[error("a data set keeps at most {max} pairs of Link Data", max = MAX_LINK_RULES)]
    TooManyRules,
    #[error("no ids are left")]
    IdsExhausted,
    #[error("data set {0} cannot be linked: DiaCraft could not read all of it from its file, so its links can be removed but not made")]
    ReadOnly(u32),
}

/// One row of a data set: an id that no other row of the set ever has, and one value for each column, in the order of [`DataSet::columns`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: u32,
    pub values: Box<[Cell]>,
}

/// How a data set tells its rows apart across refreshes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Key {
    /// By their order in the file: the n-th row is row id n after every refresh.
    #[default]
    RowOrder,
    /// By the values of these columns together, named by identity.
    Columns(Vec<Arc<str>>),
}

/// One link: the row `row` of a data set is joined to the shape `shape` of the page `page`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Link {
    pub row: u32,
    pub page: u32,
    pub shape: u32,
}

/// Why a refresh left a shape in conflict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConflictKind {
    /// The shape's row is gone.
    RowDeleted,
    /// The shape's row can no longer be told apart from another: two rows hold the same key.
    RowRepeated,
}

/// A shape in conflict after a refresh (the file's `RefreshConflict`), kept until it is resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub row: u32,
    pub page: u32,
    pub shape: u32,
    pub kind: ConflictKind,
}

/// Where a data set's rows came from, so that a refresh can read them again. A file is read only by an import and a refresh, never by opening the drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub kind: SourceKind,
    /// The file's path as the person picked it (its name only in the web app).
    pub path: Arc<str>,
    /// For a workbook the worksheet, named range or range (`Sheet1`, a name, `Sheet1!A1:D20`). An import of a workbook always sets it.
    pub selection: Option<Arc<str>>,
    /// Whether `selection` is a defined name of the workbook. When it is not, `selection` is a worksheet's name or a range (`Sheet1!A1:D20`, `'My Sheet'!A1:D20`).
    pub named_range: bool,
    /// Whether the first row holds the headings.
    pub headers: bool,
    /// For a text file, the delimiter and the encoding it was read with.
    pub delimiter: Option<char>,
    pub encoding: Option<Arc<str>>,
    /// The headings, by identity, of the columns Custom Import kept, in the order of the file; `None` when it kept all of them. A refresh keeps the same columns.
    pub columns_kept: Option<Vec<Arc<str>>>,
    /// The rows Custom Import left unticked, one entry for each, empty when it kept every row. An entry holds the texts of the row's key columns in the key's order (a blank cell is
    /// the empty text), or, for a data set keyed by row order, one text with the row's place in the file counted from 1. A refresh leaves the same rows out, and keeps a new row of the file.
    pub rows_left_out: Vec<Vec<Arc<str>>>,
}

/// The sort the window shows a data set in (`SortColumn`, `SortAsc`); a data set with none is in its original order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sort {
    pub set: u32,
    /// The column sorted by, by identity.
    pub column: Arc<str>,
    pub ascending: bool,
}

/// What the External Data window keeps with the drawing: the order of its tabs (`DataWindowOrder`), the tab in front (`ActiveRecordsetID`) and each data set's sort. An id here may name a data
/// set that is gone (undo can bring it back): [`DataSets::tab_order`], [`DataSets::active`] and [`DataSets::sort_of`] read only what is there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WindowState {
    pub order: Vec<u32>,
    pub active: Option<u32>,
    pub sorts: Vec<Sort>,
    /// "Show this dialog box on file open" of Refresh Data: the window shows that dialog after it opens the drawing. Nothing is read until the person asks.
    pub refresh_on_open: bool,
}

/// What the file a data set was read from holds of it beside the fields of the model, so that a save writes it as it was. A data set made by an import has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileRecord {
    /// The attributes of its `DataRecordSet` that no field holds (`Checksum`, a `ReplaceLinks` that is neither 0 nor 1, and any other), in order.
    pub attrs: RawAttrs,
    /// The elements of its `DataRecordSet` that no field holds.
    pub kept: Passthrough,
    /// The attributes of its `DataColumns` that no field holds.
    pub columns_attrs: RawAttrs,
    /// The connection it names.
    pub connection: Option<Arc<Connection>>,
    /// Its `Command`, as read.
    pub command: Option<Arc<str>>,
    /// The name of the part its rows were read from, and the `Id` of the relationship to it.
    pub part: Option<Arc<str>>,
    pub rel_id: Option<Arc<str>>,
    /// The bytes of that part, kept for a read-only data set, whose rows a save writes as they were.
    pub rowset: Option<Arc<[u8]>>,
    /// What the records inside the data set's element hold that no field of the model says, at most one entry for a record.
    pub records: Vec<RecordMarkup>,
}

/// What the file holds of the list of data sets beside the fields of the model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetsRecord {
    /// The names of the parts the data sets and the connections were read from.
    pub recordsets_part: Option<Arc<str>>,
    pub connections_part: Option<Arc<str>>,
    /// The attributes and elements of `DataRecordSets` that no field holds.
    pub attrs: RawAttrs,
    pub kept: Passthrough,
    /// The same of `DataConnections`.
    pub connections_attrs: RawAttrs,
    pub connections_kept: Passthrough,
    /// The `NextID` of `DataConnections`.
    pub next_connection_id: u32,
    /// The connections no data set names, kept.
    pub unused_connections: Vec<Arc<Connection>>,
}

/// Everything a new data set is made of (an import's). The rows are numbered 1, 2, 3 and so on in the order given.
#[derive(Clone, Debug, Default)]
pub struct NewDataSet {
    /// The name wanted; a name taken already gets ` (2)`, ` (3)` and so on.
    pub name: String,
    pub source: Option<Source>,
    /// Shown left to right in this order.
    pub columns: Vec<Column>,
    /// Each row's values, one for each column.
    pub rows: Vec<Vec<Cell>>,
    pub key: Key,
    pub time_refreshed: Option<Arc<str>>,
}

/// Everything a data set read from a file holds: the ids are the file's.
#[derive(Clone, Debug, Default)]
pub struct DataSetParts {
    pub id: u32,
    pub name: Arc<str>,
    pub source: Option<Source>,
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
    /// The next row id the file keeps; raised past every row's id.
    pub next_row_id: u32,
    pub key: Key,
    pub links: Vec<Link>,
    pub conflicts: Vec<Conflict>,
    pub settings: Settings,
    /// Why DiaCraft cannot change it, for a data set a file's reader could not read in full.
    pub read_only: Option<ReadOnly>,
    /// What the file held of it beside the rest.
    pub file: Option<FileRecord>,
}

/// The data sets of a drawing, in the order they were made, with the next id and the window state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataSets {
    sets: Vec<Arc<DataSet>>,
    /// The next id a data set takes, 0 for a drawing that has made none (the first is 1).
    next_id: u32,
    window: WindowState,
    file: Option<Arc<SetsRecord>>,
}

/// The value of a row in one column: the text of the value in the column's type, or `None` for a blank cell. A value that does not read as the column's type stays as its text.
pub type Cell = Option<Box<str>>;

impl DataSets {
    /// The data sets a file's reader makes: no id twice, at most the cap, `next_id` raised past every set's id.
    pub fn from_parts(sets: Vec<DataSet>, next_id: u32, window: WindowState) -> Result<DataSets, DataSetError> {
        if sets.len() > MAX_DATA_SETS {
            return Err(DataSetError::TooManySets);
        }
        let mut ids = HashSet::with_capacity(sets.len());
        let mut highest = 0_u32;
        for set in &sets {
            if !ids.insert(set.id) {
                return Err(DataSetError::DuplicateSet(set.id));
            }
            highest = highest.max(set.id);
        }
        let above = highest.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        Ok(DataSets { next_id: next_id.max(above), sets: sets.into_iter().map(Arc::new).collect(), window, file: None })
    }

    /// What the file holds of the list beside the data sets.
    pub fn file_record(&self) -> Option<&SetsRecord> {
        self.file.as_deref()
    }

    pub fn set_file_record(&mut self, record: Option<SetsRecord>) {
        self.file = record.map(Arc::new);
    }

    pub fn is_empty(&self) -> bool {
        self.sets.is_empty()
    }

    pub fn len(&self) -> usize {
        self.sets.len()
    }

    /// Whether the drawing has never had a data set and holds nothing a file said of a list of them: nothing to save.
    pub fn is_unused(&self) -> bool {
        self.sets.is_empty() && self.next_id <= 1 && self.window == WindowState::default() && self.file.is_none()
    }

    /// The data sets, in the order they were made.
    pub fn iter(&self) -> std::slice::Iter<'_, Arc<DataSet>> {
        self.sets.iter()
    }

    pub fn get(&self, id: u32) -> Option<&Arc<DataSet>> {
        self.sets.iter().find(|s| s.id == id)
    }

    /// The data set `id`, copied first when an older version of the drawing shares it.
    pub fn get_mut(&mut self, id: u32) -> Option<&mut DataSet> {
        self.sets.iter_mut().find(|s| s.id == id).map(Arc::make_mut)
    }

    /// The id the next data set takes (the file's `NextID`).
    pub fn next_id(&self) -> u32 {
        self.next_id.max(1)
    }

    /// A name no data set has, ignoring case: `wanted`, else `wanted (2)`, `wanted (3)` and so on. A long `wanted` is cut to leave room for the number.
    pub fn free_name(&self, wanted: &str) -> String {
        let taken: HashSet<String> = self.sets.iter().map(|s| page_name_key(&s.name)).collect();
        if !taken.contains(&page_name_key(wanted)) {
            return wanted.to_owned();
        }
        let base: String = wanted.chars().take(crate::MAX_NAME_CHARS.saturating_sub(8)).collect();
        // Among as many numbers as there are names taken and one, one is free.
        (2..=taken.len().saturating_add(2))
            .map(|n| format!("{base} ({n})"))
            .find(|name| !taken.contains(&page_name_key(name)))
            .unwrap_or_else(|| format!("{base} ({})", self.next_id()))
    }

    /// Adds a data set made of `new`, with the next id and a name no other has, and gives its id. The window state is not changed. Nothing changes when this fails.
    pub fn add(&mut self, new: NewDataSet) -> Result<u32, DataSetError> {
        let NewDataSet { name, source, mut columns, rows, key, time_refreshed } = new;
        if self.sets.len() >= MAX_DATA_SETS {
            return Err(DataSetError::TooManySets);
        }
        check_text(&name).map_err(DataSetError::BadName)?;
        if columns.len() > MAX_DATA_COLUMNS {
            return Err(DataSetError::TooManyColumns);
        }
        if rows.len() > MAX_DATA_ROWS {
            return Err(DataSetError::TooManyRows);
        }
        for (place, column) in columns.iter_mut().enumerate() {
            column.order = u32::try_from(place).unwrap_or(u32::MAX);
        }
        let id = self.next_id();
        let next = id.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(at, values)| Row { id: u32::try_from(at.saturating_add(1)).unwrap_or(u32::MAX), values: values.into_boxed_slice() })
            .collect();
        let name = Arc::from(self.free_name(&name));
        let settings = Settings { time_refreshed, ..Settings::default() };
        let set = DataSet::new(DataSetParts { id, name, source, columns, rows, next_row_id: 1, key, settings, ..DataSetParts::default() })?;
        self.sets.push(Arc::new(set));
        self.next_id = next;
        Ok(id)
    }

    /// Takes the data set out with its rows, columns, links and conflicts, and gives it. Its id is not given again. When its tab was in front, the tab to its right comes to the front, or the one to
    /// its left when it was the last; a set the window does not show has no tab.
    pub fn remove(&mut self, id: u32) -> Option<Arc<DataSet>> {
        let at = self.sets.iter().position(|s| s.id == id)?;
        if self.window.active == Some(id) {
            let shown: HashSet<u32> = self.sets.iter().filter(|s| s.settings().shown_in_window()).map(|s| s.id()).collect();
            let order: Vec<u32> = self.tab_order().into_iter().filter(|id| shown.contains(id)).collect();
            let tab = order.iter().position(|&t| t == id);
            let beside = tab.and_then(|t| order.get(t.saturating_add(1)).or_else(|| order.get(t.checked_sub(1)?)));
            self.window.active = beside.copied();
        }
        // The next id stays above the removed set's.
        self.next_id = self.next_id().max(id.saturating_add(1));
        Some(self.sets.remove(at))
    }

    /// Gives the data set another name, which no other has, ignoring case. → whether the name is another.
    pub fn rename(&mut self, id: u32, name: &str) -> Result<bool, DataSetError> {
        if self.get(id).is_none() {
            return Err(DataSetError::NoSuchSet(id));
        }
        check_text(name).map_err(DataSetError::BadName)?;
        let wanted = page_name_key(name);
        if self.sets.iter().any(|s| s.id != id && page_name_key(&s.name) == wanted) {
            return Err(DataSetError::NameTaken(name.to_owned()));
        }
        match self.sets.iter_mut().find(|s| s.id == id) {
            Some(set) if &*set.name != name => {
                Arc::make_mut(set).name = Arc::from(name);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// Whether a data set holds a link or a conflict of a shape of page `page` that `named` picks.
    pub fn names_shapes(&self, page: u32, named: impl Fn(u32) -> bool) -> bool {
        self.sets.iter().any(|set| set.names(|p, s| p == page && named(s)))
    }

    /// Takes away the links and the conflicts of the shapes of page `page` that `gone` picks, from every data set: a shape that goes keeps no link. → whether there was any.
    pub fn forget_shapes(&mut self, page: u32, gone: impl Fn(u32) -> bool) -> bool {
        self.forget(|p, s| p == page && gone(s))
    }

    /// [`DataSets::forget_shapes`] for every shape of a page that goes.
    pub fn forget_page(&mut self, page: u32) -> bool {
        self.forget(|p, _| p == page)
    }

    /// The shapes of page `page` renumbered by `map` (old `ID` to new) keep their links and conflicts under the new ones (Change Shape). → whether there was any.
    pub fn move_shapes(&mut self, page: u32, map: &HashMap<u32, u32>) -> bool {
        let moved = |p: u32, s: u32| p == page && map.contains_key(&s);
        let mut any = false;
        for set in &mut self.sets {
            if !set.names(moved) {
                continue;
            }
            any = true;
            let set = Arc::make_mut(set);
            let links = Arc::make_mut(&mut set.links);
            let was: Vec<(u32, u32)> = links.iter().filter(|&(&(p, s), _)| moved(p, s)).map(|(&(_, s), &row)| (s, row)).collect();
            // All the old keys go before any new one comes: one shape's new `ID` may be another's old one.
            for &(old, _) in &was {
                links.remove(&(page, old));
            }
            for (old, row) in was {
                if let Some(&new) = map.get(&old) {
                    links.insert((page, new), row);
                }
            }
            if set.conflicts.iter().any(|c| moved(c.page, c.shape)) {
                for conflict in Arc::make_mut(&mut set.conflicts) {
                    if conflict.page == page
                        && let Some(&new) = map.get(&conflict.shape)
                    {
                        conflict.shape = new;
                    }
                }
            }
        }
        any
    }

    /// The shapes of page `to`, a copy of page `from`, are linked to the rows their originals are, except in a data set whose links are not copied (option 16). A row that
    /// links as many shapes as it may takes no more. → whether there was any.
    pub fn copy_page_links(&mut self, from: u32, to: u32) -> bool {
        let mut any = false;
        for set in &mut self.sets {
            if set.read_only.is_some() || !set.settings.copies_links() || set.links_on_page(from).next().is_none() {
                continue;
            }
            let originals: Vec<(u32, u32)> = set.links_on_page(from).collect();
            let set = Arc::make_mut(set);
            let rows: HashSet<u32> = set.rows.iter().map(|row| row.id).collect();
            let mut counts: HashMap<u32, usize> = HashMap::new();
            for &row in set.links.values() {
                let count = counts.entry(row).or_insert(0);
                *count = count.saturating_add(1);
            }
            let links = Arc::make_mut(&mut set.links);
            for (shape, row) in originals {
                // A row full already is left as it is, which is no failure of the copy.
                if !rows.contains(&row) {
                    continue;
                }
                let before = links.get(&(to, shape)).copied();
                if before == Some(row) {
                    any = true;
                    continue;
                }
                if counts.get(&row).copied().unwrap_or(0) >= MAX_ROW_LINKS {
                    continue;
                }
                if let Some(old) = before
                    && let Some(count) = counts.get_mut(&old)
                {
                    *count = count.saturating_sub(1);
                }
                links.insert((to, shape), row);
                let count = counts.entry(row).or_insert(0);
                *count = count.saturating_add(1);
                any = true;
            }
        }
        any
    }

    fn forget(&mut self, hit: impl Fn(u32, u32) -> bool + Copy) -> bool {
        let mut any = false;
        for set in &mut self.sets {
            if !set.names(hit) {
                continue;
            }
            any = true;
            let set = Arc::make_mut(set);
            Arc::make_mut(&mut set.links).retain(|&(page, shape), _| !hit(page, shape));
            if set.conflicts.iter().any(|c| hit(c.page, c.shape)) {
                Arc::make_mut(&mut set.conflicts).retain(|c| !hit(c.page, c.shape));
            }
        }
        any
    }

    pub fn window(&self) -> &WindowState {
        &self.window
    }

    pub fn set_window(&mut self, window: WindowState) {
        self.window = window;
    }

    /// The ids of the data sets in the order of the window's tabs: those the window state orders first, the others after them in the order they were made.
    pub fn tab_order(&self) -> Vec<u32> {
        let there: HashSet<u32> = self.sets.iter().map(|s| s.id).collect();
        let mut seen = HashSet::new();
        let ordered = self.window.order.iter().copied().filter(|id| there.contains(id));
        ordered.chain(self.sets.iter().map(|s| s.id)).filter(|id| seen.insert(*id)).collect()
    }

    /// The data set whose tab is in front, if it names one that is there.
    pub fn active(&self) -> Option<u32> {
        self.window.active.filter(|id| self.get(*id).is_some())
    }

    /// The sort the window shows the data set in; `None` for its original order.
    pub fn sort_of(&self, id: u32) -> Option<&Sort> {
        let set = self.get(id)?;
        self.window.sorts.iter().find(|s| s.set == id && set.column(&s.column).is_some())
    }

    /// What `self` holds that `other`, a later version, does not share: what a step of the history that keeps `self` costs.
    pub fn unshared_bytes(&self, other: &DataSets) -> u64 {
        self.sets.iter().fold(0_u64, |sum, set| match other.get(set.id) {
            Some(next) if Arc::ptr_eq(set, next) => sum,
            next => sum.saturating_add(set.unshared_bytes(next.map(Arc::as_ref))),
        })
    }
}
