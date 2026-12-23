//! A data set: a table of a file, kept in the drawing, with its links.

use super::{
    Cell, Column, ColumnType, Conflict, DataSetError, DataSetParts, FileRecord, Key, KeyValue, Link, MAX_COLUMN_WIDTH, MAX_DATA_COLUMNS,
    MAX_DATA_ROWS, MAX_LINK_RULES, MAX_ROW_LINKS, MIN_COLUMN_WIDTH, ReadOnly, Row, Settings, Source,
};
use crate::sheet::shared_vec::SharedVec;
use crate::{check_text, page_name_key};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// What a pair of Link Data compares a column with on a shape.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LinkTarget {
    /// The shape's text.
    Text,
    /// The shape's name.
    Name,
    /// The Shape Data field of this label.
    Field(Arc<str>),
}

/// One pair of Link Data (the file's `AutoLinkComparison`): the value of the column of this identity equals the target of the shape. A data set keeps the pairs of its last run, which
/// Autolink After Refresh uses again.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LinkRule {
    pub column: Arc<str>,
    pub target: LinkTarget,
}

/// A data set: a table of a file, kept in the drawing, with its links.
#[derive(Clone, Debug, PartialEq)]
pub struct DataSet {
    pub(super) id: u32,
    pub(super) name: Arc<str>,
    source: Option<Arc<Source>>,
    columns: Arc<Vec<Column>>,
    pub(super) rows: SharedVec<Arc<Row>>,
    next_row_id: u32,
    key: Key,
    /// The row each linked shape is linked to, by `(page, shape)`.
    pub(super) links: Arc<BTreeMap<(u32, u32), u32>>,
    pub(super) conflicts: Arc<Vec<Conflict>>,
    pub(super) settings: Settings,
    /// The pairs of the last Link Data run, none for a set that had none.
    link_rules: Arc<Vec<LinkRule>>,
    pub(super) read_only: Option<ReadOnly>,
    file: Option<Arc<FileRecord>>,
}

/// A row taken out of a data set, and the shapes `(page, shape)` that were linked to it.
pub(crate) type RemovedRow = (Arc<Row>, Vec<(u32, u32)>);

impl DataSet {
    /// The data set a file's reader makes of `parts`, held to the caps and to the model's rules: at least one column, no two columns of one identity or one field name, rows of one value for
    /// each column with ids that do not repeat, key columns that are columns, links to rows that are there (but for a data set whose rows could not be read), a shape linked once.
    pub fn new(parts: DataSetParts) -> Result<DataSet, DataSetError> {
        let DataSetParts { id, name, source, columns, rows, next_row_id, key, links, conflicts, settings, read_only, file } = parts;
        let rows_read = read_only.is_none_or(ReadOnly::rows_read);
        check_columns(&columns)?;
        if rows.len() > MAX_DATA_ROWS {
            return Err(DataSetError::TooManyRows);
        }
        let mut ids = HashSet::with_capacity(rows.len());
        let mut highest = 0_u32;
        for row in &rows {
            if row.values.len() != columns.len() {
                return Err(DataSetError::WrongValueCount);
            }
            if !ids.insert(row.id) {
                return Err(DataSetError::DuplicateRow { row: row.id });
            }
            highest = highest.max(row.id);
        }
        let above = highest.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        let mut map = BTreeMap::new();
        let mut per_row: HashMap<u32, usize> = HashMap::new();
        for link in links {
            if rows_read && !ids.contains(&link.row) {
                return Err(DataSetError::NoSuchRow { set: id, row: link.row });
            }
            let count = per_row.entry(link.row).or_insert(0);
            *count = count.saturating_add(1);
            if *count > MAX_ROW_LINKS {
                return Err(DataSetError::TooManyLinks);
            }
            if map.insert((link.page, link.shape), link.row).is_some() {
                return Err(DataSetError::DuplicateLink);
            }
        }
        let mut set = DataSet {
            id,
            name,
            source: source.map(Arc::new),
            columns: Arc::new(columns),
            rows: rows.into_iter().map(Arc::new).collect(),
            next_row_id: next_row_id.max(above),
            key: Key::RowOrder,
            links: Arc::new(map),
            conflicts: Arc::new(conflicts),
            settings,
            link_rules: Arc::default(),
            read_only,
            file: file.map(Arc::new),
        };
        set.set_key(key)?;
        Ok(set)
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    /// The name on the data set's tab.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn source(&self) -> Option<&Source> {
        self.source.as_deref()
    }

    pub fn set_source(&mut self, source: Option<Source>) {
        self.source = source.map(Arc::new);
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    pub fn key(&self) -> &Key {
        &self.key
    }

    /// Why the data set is read only, if it is.
    pub fn read_only(&self) -> Option<ReadOnly> {
        self.read_only
    }

    /// What the file the data set was read from holds of it beside the rest.
    pub fn file_record(&self) -> Option<&FileRecord> {
        self.file.as_deref()
    }

    pub fn set_file_record(&mut self, record: Option<FileRecord>) {
        self.file = record.map(Arc::new);
    }

    /// Sets the key. Its columns must be columns of the set, each once; a key of no column is row order.
    pub fn set_key(&mut self, key: Key) -> Result<(), DataSetError> {
        let key = match key {
            Key::Columns(named) if named.is_empty() => Key::RowOrder,
            Key::Columns(named) => {
                let mut seen = HashSet::with_capacity(named.len().min(MAX_DATA_COLUMNS));
                for identity in &named {
                    self.column_at(identity)?;
                    if !seen.insert(Arc::clone(identity)) {
                        return Err(DataSetError::DuplicateColumn(identity.to_string()));
                    }
                }
                Key::Columns(named)
            }
            Key::RowOrder => Key::RowOrder,
        };
        self.key = key;
        Ok(())
    }

    /// The values of `values` (one for each column) in the key's columns, as keys compare them; `None` for a data set keyed by row order, whose rows are told apart by their place.
    pub fn key_values(&self, values: &[Cell]) -> Option<Vec<KeyValue>> {
        let Key::Columns(named) = &self.key else { return None };
        Some(
            named
                .iter()
                .map(|identity| {
                    let found = self.columns.iter().enumerate().find(|(_, c)| c.identity == *identity);
                    match found {
                        Some((at, column)) => values.get(at).map_or(KeyValue::Blank, |cell| KeyValue::of(column.kind, cell)),
                        None => KeyValue::Blank,
                    }
                })
                .collect(),
        )
    }

    // ------------------------------------------------------------------------------------------------------------ columns

    /// The columns, in the order of each row's values. Their order in the window is [`Column::order`] ([`DataSet::columns_in_window`]).
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// The columns as the window shows them, left to right.
    pub fn columns_in_window(&self) -> Vec<&Column> {
        let mut shown: Vec<&Column> = self.columns.iter().collect();
        // A stable sort: two columns of one place keep the order of the rows' values.
        shown.sort_by_key(|c| c.order);
        shown
    }

    pub fn column(&self, identity: &str) -> Option<&Column> {
        self.columns.iter().find(|c| &*c.identity == identity)
    }

    fn column_at(&self, identity: &str) -> Result<usize, DataSetError> {
        self.columns
            .iter()
            .position(|c| &*c.identity == identity)
            .ok_or_else(|| DataSetError::NoSuchColumn { set: self.id, column: identity.chars().take(64).collect() })
    }

    /// Changes the column `identity` with `change`, and says whether it is another than it was.
    fn change_column(&mut self, identity: &str, change: impl FnOnce(&mut Column)) -> Result<bool, DataSetError> {
        let at = self.column_at(identity)?;
        let Some(before) = self.columns.get(at) else { return Ok(false) };
        let mut after = before.clone();
        change(&mut after);
        if after == *before {
            return Ok(false);
        }
        if let Some(slot) = Arc::make_mut(&mut self.columns).get_mut(at) {
            *slot = after;
        }
        Ok(true)
    }

    /// Gives the column `identity` another display name, which no other column of the set shows, ignoring case.
    pub fn rename_column(&mut self, identity: &str, display_name: &str) -> Result<bool, DataSetError> {
        let at = self.column_at(identity)?;
        check_text(display_name).map_err(DataSetError::BadColumnName)?;
        let wanted = page_name_key(display_name);
        if self.columns.iter().enumerate().any(|(i, c)| i != at && page_name_key(&c.display_name) == wanted) {
            return Err(DataSetError::ColumnNameTaken(display_name.to_owned()));
        }
        self.change_column(identity, |c| c.display_name = Arc::from(display_name))
    }

    /// Gives the column its identity back as its display name (Reset Name).
    pub fn reset_column_name(&mut self, identity: &str) -> Result<bool, DataSetError> {
        self.rename_column(identity, identity)
    }

    pub fn set_column_visible(&mut self, identity: &str, visible: bool) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.visible = visible)
    }

    pub fn set_column_width(&mut self, identity: &str, width: u32) -> Result<bool, DataSetError> {
        if !(MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(&width) {
            return Err(DataSetError::BadWidth);
        }
        self.change_column(identity, |c| c.width = width)
    }

    pub fn set_column_type(&mut self, identity: &str, kind: ColumnType) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.kind = kind)
    }

    /// The unit of a number or a duration column; `None` for a plain number.
    pub fn set_column_unit(&mut self, identity: &str, unit: Option<&str>) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.unit = unit.map(Arc::from))
    }

    /// The currency code of a currency column.
    pub fn set_column_currency(&mut self, identity: &str, currency: Option<&str>) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.currency = currency.map(Arc::from))
    }

    /// The calendar of a date column. Calendar 0 is what a column that holds none has, so giving it that one is no change.
    pub fn set_column_calendar(&mut self, identity: &str, calendar: Option<u32>) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.calendar = calendar.filter(|code| *code != 0 || c.calendar.is_some()))
    }

    /// The `Hyperlink` mark.
    pub fn set_column_hyperlink(&mut self, identity: &str, hyperlink: bool) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.hyperlink = hyperlink)
    }

    /// The language tag of the column, which is the file's `LangID` and is kept with the attributes of the file ([`Column::raw`]); `None` takes it away.
    pub fn set_column_language(&mut self, identity: &str, tag: Option<&str>) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.set_language(tag))
    }

    /// Gives the column another field name, the row a shape linked from now on holds it in, which no other column of the set has, ignoring case (two data sets whose
    /// headings repeat give a shape two fields). The shapes linked already keep their rows: a field is found by its label too. A rename keeps field names
    /// unique by lower case, where [`DataSet::new`], the door of a set read from a file, keeps them unique by their exact text only, so such a set may hold two that
    /// differ in case alone.
    pub fn set_column_field_name(&mut self, identity: &str, field_name: &str) -> Result<bool, DataSetError> {
        let at = self.column_at(identity)?;
        let wanted = field_name.to_lowercase();
        if field_name.is_empty() || self.columns.iter().enumerate().any(|(i, c)| i != at && c.field_name.to_lowercase() == wanted) {
            return Err(DataSetError::DuplicateColumn(field_name.chars().take(64).collect()));
        }
        self.change_column(identity, |c| c.field_name = Arc::from(field_name))
    }

    /// The pairs of the last Link Data run of the set.
    pub fn link_rules(&self) -> &[LinkRule] {
        &self.link_rules
    }

    /// Keeps the pairs of a Link Data run: each names a column of the set, at most [`MAX_LINK_RULES`]. → whether they are other pairs than before.
    pub fn set_link_rules(&mut self, rules: Vec<LinkRule>) -> Result<bool, DataSetError> {
        if rules.len() > MAX_LINK_RULES {
            return Err(DataSetError::TooManyRules);
        }
        for rule in &rules {
            self.column_at(&rule.column)?;
        }
        if *self.link_rules == rules {
            return Ok(false);
        }
        self.link_rules = Arc::new(rules);
        Ok(true)
    }

    /// Moves the column to the place `to` in the window, counted from 0, and numbers the places again.
    pub fn move_column(&mut self, identity: &str, to: usize) -> Result<bool, DataSetError> {
        let moved = self.column_at(identity)?;
        let mut order: Vec<usize> = (0..self.columns.len()).collect();
        order.sort_by_key(|&i| self.columns.get(i).map_or(u32::MAX, |c| c.order));
        if to >= order.len() {
            return Err(DataSetError::BadPlace(order.len().saturating_sub(1)));
        }
        let Some(from) = order.iter().position(|&i| i == moved) else { return Ok(false) };
        if from == to {
            return Ok(false);
        }
        order.remove(from);
        order.insert(to, moved);
        let columns = Arc::make_mut(&mut self.columns);
        for (place, &i) in order.iter().enumerate() {
            if let Some(column) = columns.get_mut(i) {
                column.order = u32::try_from(place).unwrap_or(u32::MAX);
            }
        }
        Ok(true)
    }

    // ------------------------------------------------------------------------------------------------------------ rows

    pub fn rows(&self) -> &SharedVec<Arc<Row>> {
        &self.rows
    }

    pub fn row(&self, id: u32) -> Option<&Arc<Row>> {
        self.rows.iter().find(|r| r.id == id)
    }

    /// The id the next row added takes: higher than that of every row the set has ever held.
    pub fn next_row_id(&self) -> u32 {
        self.next_row_id
    }

    /// Adds a row after the others, with the next row id, and gives that id.
    pub fn add_row(&mut self, values: Vec<Cell>) -> Result<u32, DataSetError> {
        if values.len() != self.columns.len() {
            return Err(DataSetError::WrongValueCount);
        }
        if self.rows.len() >= MAX_DATA_ROWS {
            return Err(DataSetError::TooManyRows);
        }
        let id = self.next_row_id;
        self.next_row_id = id.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        self.rows.push(Arc::new(Row { id, values: values.into_boxed_slice() }));
        Ok(id)
    }

    /// Takes the row out, with its links, which are gone with it: gives the row and the shapes `(page, shape)` that were linked to it. Its id is not given again.
    pub fn remove_row(&mut self, id: u32) -> Option<RemovedRow> {
        let at = self.rows.iter().position(|r| r.id == id)?;
        let row = self.rows.remove(at)?;
        let linked = self.shapes_of_row(id);
        if !linked.is_empty() {
            let links = Arc::make_mut(&mut self.links);
            for shape in &linked {
                links.remove(shape);
            }
        }
        Some((row, linked))
    }

    /// Puts `rows` in place of every row of the set: what a refresh does with the rows a file holds now. A row keeps the id given, which no other row of `rows` has, and the
    /// next row id stays above every id the set has held. The links to rows that are not among them are taken away, and given back. Nothing changes when this fails.
    pub fn replace_rows(&mut self, rows: Vec<Row>) -> Result<Vec<Link>, DataSetError> {
        if rows.len() > MAX_DATA_ROWS {
            return Err(DataSetError::TooManyRows);
        }
        let mut ids = HashSet::with_capacity(rows.len());
        let mut highest = 0_u32;
        for row in &rows {
            if row.values.len() != self.columns.len() {
                return Err(DataSetError::WrongValueCount);
            }
            if !ids.insert(row.id) {
                return Err(DataSetError::DuplicateRow { row: row.id });
            }
            highest = highest.max(row.id);
        }
        let above = highest.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        let gone: Vec<Link> = self.links().filter(|link| !ids.contains(&link.row)).collect();
        if !gone.is_empty() {
            Arc::make_mut(&mut self.links).retain(|_, row| ids.contains(row));
        }
        self.rows = rows.into_iter().map(Arc::new).collect();
        self.next_row_id = self.next_row_id.max(above);
        Ok(gone)
    }

    // ------------------------------------------------------------------------------------------------------------ links

    /// Every link, in the order of the shapes (page, then shape).
    pub fn links(&self) -> impl Iterator<Item = Link> + '_ {
        self.links.iter().map(|(&(page, shape), &row)| Link { row, page, shape })
    }

    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    /// The row the shape is linked to, if it is linked to one.
    pub fn row_of_shape(&self, page: u32, shape: u32) -> Option<u32> {
        self.links.get(&(page, shape)).copied()
    }

    /// The shapes linked to the row, as `(page, shape)`.
    pub fn shapes_of_row(&self, row: u32) -> Vec<(u32, u32)> {
        self.links.iter().filter(|&(_, &r)| r == row).map(|(&at, _)| at).collect()
    }

    /// The shapes of the page `page` that are linked, with their rows, as `(shape, row)` in the order of the shapes.
    pub fn links_on_page(&self, page: u32) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.links.range((page, 0)..=(page, u32::MAX)).map(|(&(_, shape), &row)| (shape, row))
    }

    /// The shapes linked to each row that has one, made in one pass.
    pub fn shapes_by_row(&self) -> HashMap<u32, Vec<(u32, u32)>> {
        let mut by_row: HashMap<u32, Vec<(u32, u32)>> = HashMap::new();
        for (&at, &row) in self.links.iter() {
            by_row.entry(row).or_default().push(at);
        }
        by_row
    }

    /// How many rows have a shape linked to them.
    pub fn linked_row_count(&self) -> usize {
        self.links.values().collect::<HashSet<_>>().len()
    }

    /// Links the shape to the row, in place of the row of this set it was linked to, which it gives, and ends its conflict. Whether it may take that row's place is the caller's question (the set's
    /// [`Settings::replace_links`]). A read-only data set takes no new link.
    pub fn link(&mut self, row: u32, page: u32, shape: u32) -> Result<Option<u32>, DataSetError> {
        let before = self.row_of_shape(page, shape);
        self.link_all(&[Link { row, page, shape }])?;
        Ok(before)
    }

    /// [`DataSet::link`] for many links, made in the order given, with the ids of the rows and the links of each row read once for all of them. The conflicts of the shapes linked, and of those
    /// linked to their row already, are ended. A link the set cannot take (a row that is not there, a row that links all the shapes it may) is passed over, and the first such failure is given
    /// back when the others are made.
    pub fn link_all(&mut self, links: &[Link]) -> Result<(), DataSetError> {
        if self.read_only.is_some() {
            return Err(DataSetError::ReadOnly(self.id));
        }
        crate::work::link_read(self.rows.len() + self.links.len());
        let rows: HashSet<u32> = self.rows.iter().map(|r| r.id).collect();
        let mut held: HashMap<u32, usize> = HashMap::new();
        for &row in self.links.values() {
            *held.entry(row).or_default() += 1;
        }
        let mut linked: HashSet<(u32, u32)> = HashSet::with_capacity(links.len());
        let mut refused = None;
        for &Link { row, page, shape } in links {
            if !rows.contains(&row) {
                refused.get_or_insert(DataSetError::NoSuchRow { set: self.id, row });
                continue;
            }
            let before = self.row_of_shape(page, shape);
            if before != Some(row) {
                if held.get(&row).is_some_and(|&n| n >= MAX_ROW_LINKS) {
                    refused.get_or_insert(DataSetError::TooManyLinks);
                    continue;
                }
                *held.entry(row).or_default() += 1;
                if let Some(n) = before.and_then(|other| held.get_mut(&other)) {
                    *n -= 1;
                }
                Arc::make_mut(&mut self.links).insert((page, shape), row);
            }
            linked.insert((page, shape));
        }
        if self.conflicts.iter().any(|c| linked.contains(&(c.page, c.shape))) {
            Arc::make_mut(&mut self.conflicts).retain(|c| !linked.contains(&(c.page, c.shape)));
        }
        refused.map_or(Ok(()), Err)
    }

    /// Takes the shape's link of this set away, and gives the row it was linked to.
    pub fn unlink(&mut self, page: u32, shape: u32) -> Option<u32> {
        if !self.links.contains_key(&(page, shape)) {
            return None;
        }
        Arc::make_mut(&mut self.links).remove(&(page, shape))
    }

    /// Whether a link or a conflict is of a shape `(page, shape)` that `named` picks.
    pub(super) fn names(&self, named: impl Fn(u32, u32) -> bool) -> bool {
        self.links.keys().any(|&(page, shape)| named(page, shape)) || self.conflicts.iter().any(|c| named(c.page, c.shape))
    }

    // ------------------------------------------------------------------------------------------------------------ conflicts

    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }

    pub fn set_conflicts(&mut self, conflicts: Vec<Conflict>) {
        self.conflicts = Arc::new(conflicts);
    }

    /// Takes the conflict of the shape away, if it has one: it has been resolved. → whether it had one.
    pub fn end_conflict(&mut self, page: u32, shape: u32) -> bool {
        let of_shape = |c: &Conflict| c.page == page && c.shape == shape;
        if !self.conflicts.iter().any(of_shape) {
            return false;
        }
        Arc::make_mut(&mut self.conflicts).retain(|c| !of_shape(c));
        true
    }

    // ------------------------------------------------------------------------------------------------------------ memory

    /// What `self` holds that `other`, a later version of the same data set, does not share: what a step of the history that keeps `self` costs. A rough count of bytes.
    pub fn unshared_bytes(&self, other: Option<&DataSet>) -> u64 {
        let shares = |same: bool, bytes: u64| if same { 0 } else { bytes };
        let columns = (self.columns.len() as u64).saturating_mul(size_of::<Column>() as u64 + 64);
        let rows = || {
            self.rows.iter().fold(0_u64, |sum, row| {
                let cells =
                    row.values.iter().fold(0_u64, |s, c| s.saturating_add(size_of::<Cell>() as u64 + c.as_ref().map_or(0, |t| t.len() as u64)));
                sum.saturating_add(size_of::<Row>() as u64 + cells)
            })
        };
        let links = (self.links.len() as u64).saturating_mul(24);
        let conflicts = (self.conflicts.len() as u64).saturating_mul(size_of::<Conflict>() as u64);
        let record =
            self.file.as_ref().map_or(0, |f| (size_of::<FileRecord>() as u64).saturating_add(f.rowset.as_ref().map_or(0, |b| b.len() as u64)));
        let record_shared = other.is_some_and(|o| match (&self.file, &o.file) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        });
        let rows_shared = other.is_some_and(|o| self.rows.is_same_list_as(&o.rows));
        shares(other.is_some_and(|o| Arc::ptr_eq(&self.columns, &o.columns)), columns)
            .saturating_add(if rows_shared { 0 } else { rows() })
            .saturating_add(shares(other.is_some_and(|o| Arc::ptr_eq(&self.links, &o.links)), links))
            .saturating_add(shares(other.is_some_and(|o| Arc::ptr_eq(&self.conflicts, &o.conflicts)), conflicts))
            .saturating_add(shares(record_shared, record))
            .saturating_add(size_of::<DataSet>() as u64)
    }
}

/// At least one column, at most the cap, identities and field names there and each once. Field names are unique here by their exact text, the rule of a set a
/// file is read into (`Cost` and `cost` are two), where a rename ([`DataSet::set_column_field_name`]) keeps them unique by lower case.
fn check_columns(columns: &[Column]) -> Result<(), DataSetError> {
    if columns.is_empty() {
        return Err(DataSetError::NoColumns);
    }
    if columns.len() > MAX_DATA_COLUMNS {
        return Err(DataSetError::TooManyColumns);
    }
    let mut identities = HashSet::with_capacity(columns.len());
    let mut fields = HashSet::with_capacity(columns.len());
    for column in columns {
        if column.identity.is_empty() || !identities.insert(&*column.identity) {
            return Err(DataSetError::DuplicateColumn(column.identity.chars().take(64).collect()));
        }
        if column.field_name.is_empty() || !fields.insert(&*column.field_name) {
            return Err(DataSetError::DuplicateColumn(column.field_name.chars().take(64).collect()));
        }
    }
    Ok(())
}
