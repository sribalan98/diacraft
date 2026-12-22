//! A sheet: the elements of its sections, gathered and put together as the model holds them.
//!
//! A section may stand in a sheet twice, once in the core vocabulary and once in an extension's, which holds what a later edition added. So a sheet is
//! gathered first, the core elements and then the extensions', and built from what was gathered. The shared reader of both package formats makes each
//! cell, so the budgets and the prices of a read are the ones every format has.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Keying, MAX_CELLS_PER_CONTAINER, MAX_ROWS_PER_SECTION, MAX_SECTIONS_PER_SHEET, Row, Section, Sheet, keying};
use diacraft_sheetxml::model::cost::push_bytes;
use diacraft_sheetxml::price::{POINTER_BYTES, ROW_BYTES, SECTION_BYTES, arc_str, raw_attr_bytes};
use diacraft_sheetxml::{Cx, LimitError, LimitKind};

use crate::error::Error;
use crate::ns::{Scope, Space};
use crate::reader::Reader;
use crate::report::{CELL_LEFT_OUT, ELEMENT_UNKNOWN, ROW_REPEATED, SECTION_LEFT_OUT, STYLE_LINK_INVALID};
use crate::sections::{Holds, geometry_cell, geometry_row, geometry_row_cell, is_legacy_char_cell, lists, row_cell, section};
use crate::values::{flag, same_value, says_nothing, whole};

/// The most geometry sections one sheet has.
const MAX_GEOMETRY: usize = 230;

/// A place past which a name is looked for in a table and not in the list: the index lists fewer cells in any one section.
const SHORT_LIST: usize = 32;

/// The elements that stand under a sheet and are read by its owner, or mean nothing there.
const OWNERS: [&str; 6] = ["Text", "Data1", "Data2", "Data3", "ForeignData", "Shapes"];

/// The cells of one place, in the order met.
#[derive(Default)]
struct Cells<'t> {
    list: Vec<(Cow<'t, str>, &'t El)>,
    index: HashMap<Cow<'t, str>, usize>,
}

/// What names a row in its section.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Key<'t> {
    Named(Cow<'t, str>),
    Ix(u32),
}

/// One row as the file has it.
struct RowSource<'t> {
    key: Key<'t>,
    local_name: Option<&'t str>,
    kind: Option<&'static str>,
    del: bool,
    cells: Cells<'t>,
}

/// The rows of one section, found by their keys.
#[derive(Default)]
struct Rows<'t> {
    list: Vec<RowSource<'t>>,
    index: HashMap<Key<'t>, usize>,
    /// The rows met so far, the repeated ones too: what a row with no index takes as its own.
    met: [u32; 2],
}

/// Where a row stands: how its section's rows are named, the index of the first, its type, and what the summary calls the section.
struct RowPlace<'s> {
    keying: Keying,
    first: u32,
    kind: Option<&'static str>,
    label: &'s str,
}

/// One geometry section as the file has it.
struct Geometry<'t> {
    ix: u32,
    del: bool,
    cells: Cells<'t>,
    rows: Rows<'t>,
}

/// Everything the elements of one sheet hold.
#[derive(Default)]
struct Gathered<'t> {
    direct: Cells<'t>,
    geometry: Vec<Geometry<'t>>,
    /// The other sections, each where the first of its rows stood.
    sections: Vec<(&'static str, Rows<'t>)>,
    met: [u32; 2],
}

/// The rows a sheet has of the sections its text's markers name, and the cells the ends of a connection ask for.
#[derive(Clone, Debug, Default)]
pub(crate) struct SheetRows {
    pub character: Box<[u32]>,
    pub paragraph: Box<[u32]>,
    pub tabs: Box<[u32]>,
    pub field: Box<[u32]>,
}

impl<'t> Cells<'t> {
    fn place(&self, name: &str) -> Option<usize> {
        if self.list.len() <= SHORT_LIST { self.list.iter().position(|(held, _)| held == name) } else { self.index.get(name).copied() }
    }

    fn push(&mut self, name: Cow<'t, str>, el: &'t El) {
        if self.list.len() == SHORT_LIST {
            self.index = self.list.iter().enumerate().map(|(at, (held, _))| (held.clone(), at)).collect();
        }
        if self.list.len() >= SHORT_LIST {
            self.index.insert(name.clone(), self.list.len());
        }
        self.list.push((name, el));
    }
}

impl<'t> Reader<'_> {
    /// Reads the sections of `el`, a sheet element, as the model's sheet with its links to styles. What stands under it and is no section is the owner's.
    pub(crate) fn sheet(&mut self, el: &'t El, sc: &Scope) -> Result<(Sheet, SheetRows), Error> {
        let mut gathered = Gathered::default();
        for space in [Space::Core, Space::Extension] {
            for child in el.elements() {
                let (inside, found) = crate::ns::enter(sc, child)?;
                if found == space {
                    self.gather(&mut gathered, child, &inside, space == Space::Extension)?;
                } else if found == Space::Foreign && space == Space::Core {
                    self.notes.note(ELEMENT_UNKNOWN, child.local());
                }
            }
        }
        self.build(&gathered, el)
    }

    /// Takes one section element into `into`. `later` says that it is an extension's, which adds to what the core elements hold.
    fn gather(&mut self, into: &mut Gathered<'t>, el: &'t El, sc: &Scope, later: bool) -> Result<(), Error> {
        let name = el.local();
        let Some(holds) = section(name) else {
            if later || !OWNERS.contains(&name) {
                self.notes.note(ELEMENT_UNKNOWN, name);
            }
            return Ok(());
        };
        if later && el.elements().next().is_none() {
            self.notes.note(ELEMENT_UNKNOWN, name);
            return Ok(());
        }
        match holds {
            Holds::Cells(groups) => {
                self.gather_cells(&mut into.direct, el, sc, later, |cell| lists(groups, cell).then_some(cell))?;
            }
            Holds::LeftOut => self.notes.note(SECTION_LEFT_OUT, name),
            Holds::Geometry => self.gather_geometry(into, el, sc, later)?,
            Holds::Row(section) => {
                let at = match into.sections.iter().position(|(held, _)| *held == section) {
                    Some(at) => at,
                    None => {
                        into.sections.push((section, Rows::default()));
                        into.sections.len().saturating_sub(1)
                    }
                };
                let Some((_, rows)) = into.sections.get_mut(at) else { return Ok(()) };
                let place = RowPlace { keying: keying(section), first: 0, kind: None, label: name };
                let Some(row) = self.row_for(rows, el, &place, later) else { return Ok(()) };
                if row.del {
                    return Ok(());
                }
                if section == "Tabs" {
                    self.gather_tabs(&mut row.cells, el, sc, later)?;
                } else {
                    self.gather_cells(&mut row.cells, el, sc, later, |cell| row_cell(name, section, cell))?;
                }
            }
        }
        Ok(())
    }

    /// The row `el` is, made in `rows` or found there: an extension's element adds to the row of the same key, and a core row whose key is taken is left out.
    fn row_for<'r>(&mut self, rows: &'r mut Rows<'t>, el: &'t El, place: &RowPlace<'_>, later: bool) -> Option<&'r mut RowSource<'t>> {
        let met = rows.met.get_mut(usize::from(later))?;
        let before = *met;
        *met = met.saturating_add(1);
        if let Some(ix) = el.attr("IX").filter(|ix| whole(ix).is_none()) {
            self.notes.bad_value("IX", ix);
        }
        let (key, local_name) = row_key(el, place.keying, before, place.first);
        if let Some(at) = rows.index.get(&key).copied() {
            if later {
                return rows.list.get_mut(at);
            }
            self.notes.note(ROW_REPEATED, place.label);
            return None;
        }
        rows.index.insert(key.clone(), rows.list.len());
        rows.list.push(RowSource { key, local_name, kind: place.kind, del: flag(el, "Del"), cells: Cells::default() });
        rows.list.last_mut()
    }

    /// The geometry section `el` is, with its own cells and its rows.
    fn gather_geometry(&mut self, into: &mut Gathered<'t>, el: &'t El, sc: &Scope, later: bool) -> Result<(), Error> {
        let Some(met) = into.met.get_mut(usize::from(later)) else { return Ok(()) };
        let before = *met;
        *met = met.saturating_add(1);
        let ix = el.attr("IX").and_then(whole).unwrap_or(before);
        let held = if later { into.geometry.iter().position(|geometry| geometry.ix == ix) } else { None };
        let at = match held {
            Some(at) => at,
            None if into.geometry.len() >= MAX_GEOMETRY => {
                self.notes.note(SECTION_LEFT_OUT, el.local());
                return Ok(());
            }
            None => {
                into.geometry.push(Geometry { ix, del: flag(el, "Del"), cells: Cells::default(), rows: Rows::default() });
                into.geometry.len().saturating_sub(1)
            }
        };
        let Some(geometry) = into.geometry.get_mut(at) else { return Ok(()) };
        // What a deleted section holds, and what is in that, means nothing.
        if geometry.del {
            return Ok(());
        }
        for child in el.elements() {
            let Some((inside, _)) = self.known(sc, child)? else { continue };
            let name = child.local();
            if let Some(kind) = geometry_row(name) {
                let place = RowPlace { keying: Keying::Indexed, first: 1, kind: Some(kind), label: el.local() };
                let Some(row) = self.row_for(&mut geometry.rows, child, &place, later) else { continue };
                if !row.del {
                    self.gather_cells(&mut row.cells, child, &inside, later, |cell| geometry_row_cell(cell).then_some(cell))?;
                }
            } else if !geometry_cell(name) {
                self.notes.note(CELL_LEFT_OUT, name);
            } else if self.is_cell(child, &inside)? {
                self.put(&mut geometry.cells, Cow::Borrowed(name), child, later);
            }
        }
        Ok(())
    }

    /// The cells of `el`, under the names `named` gives them: `None` for a cell the index does not list there, which is counted, but for a legacy cell of a
    /// `Char` row that says nothing.
    fn gather_cells(
        &mut self,
        into: &mut Cells<'t>,
        el: &'t El,
        sc: &Scope,
        later: bool,
        named: impl Fn(&'t str) -> Option<&'t str>,
    ) -> Result<(), Error> {
        for child in el.elements() {
            let Some((inside, _)) = self.known(sc, child)? else { continue };
            if !self.is_cell(child, &inside)? {
                continue;
            }
            match named(child.local()) {
                Some(name) => self.put(into, Cow::Borrowed(name), child, later),
                None if is_legacy_char_cell(el.local(), child.local()) && says_nothing(child, child.local()) => {}
                None => self.notes.note(CELL_LEFT_OUT, child.local()),
            }
        }
        Ok(())
    }

    /// The tab stops of a `Tabs` row: each `Tab` element holds the two cells the model numbers by its index.
    fn gather_tabs(&mut self, into: &mut Cells<'t>, el: &'t El, sc: &Scope, later: bool) -> Result<(), Error> {
        let mut before = 0u32;
        for child in el.elements() {
            let Some((inside, _)) = self.known(sc, child)? else { continue };
            if !child.is("Tab") {
                self.notes.note(CELL_LEFT_OUT, child.local());
                continue;
            }
            let ix = child.attr("IX").and_then(whole).unwrap_or(before);
            before = before.saturating_add(1);
            if flag(child, "Del") {
                continue;
            }
            for stop in child.elements() {
                let Some((within, _)) = self.known(&inside, stop)? else { continue };
                if !self.is_cell(stop, &within)? {
                    continue;
                }
                match tab_cell(stop.local(), ix) {
                    Some(name) => self.put(into, Cow::Owned(name), stop, later),
                    None => self.notes.note(CELL_LEFT_OUT, stop.local()),
                }
            }
            if into.list.len() > MAX_CELLS_PER_CONTAINER {
                return Err(LimitError { kind: LimitKind::CellsInOnePlace, max: MAX_CELLS_PER_CONTAINER as u64 }.into());
            }
        }
        Ok(())
    }

    /// Puts one cell in its place. The first of a name is the cell, but for an extension's that says the same value: it has the formula an older edition
    /// could not read.
    fn put(&mut self, into: &mut Cells<'t>, name: Cow<'t, str>, el: &'t El, later: bool) {
        let Some(at) = into.place(&name) else {
            into.push(name, el);
            return;
        };
        if !later {
            self.notes.note(CELL_LEFT_OUT, el.local());
        } else if let Some((held, source)) = into.list.get_mut(at)
            && same_value(source, el, held)
        {
            *source = el;
        }
    }

    /// The model's sheet from what was gathered of the element `el`.
    fn build(&mut self, gathered: &Gathered<'t>, el: &El) -> Result<(Sheet, SheetRows), Error> {
        let mut sheet = Sheet::default();
        sheet.links.line = self.style_link(el, "LineStyle");
        sheet.links.fill = self.style_link(el, "FillStyle");
        sheet.links.text = self.style_link(el, "TextStyle");
        self.cells_into(&mut sheet.cells, &gathered.direct, None)?;
        for geometry in &gathered.geometry {
            let mut section = self.new_section("Geometry", Some(geometry.ix), sheet.sections.len())?;
            section.del = geometry.del;
            self.cells_into(&mut section.cells, &geometry.cells, Some("Geometry"))?;
            self.rows_into(&mut section, &geometry.rows, "Geometry")?;
            sheet.sections.push(Arc::new(section));
        }
        let mut rows_of = SheetRows::default();
        for (name, rows) in gathered.sections.iter().filter(|(_, rows)| !rows.list.is_empty()) {
            let mut section = self.new_section(name, None, sheet.sections.len())?;
            self.rows_into(&mut section, rows, name)?;
            match *name {
                "Character" => rows_of.character = indices(&section),
                "Paragraph" => rows_of.paragraph = indices(&section),
                "Tabs" => rows_of.tabs = indices(&section),
                "Field" => rows_of.field = indices(&section),
                _ => {}
            }
            sheet.sections.push(Arc::new(section));
        }
        Ok((sheet, rows_of))
    }

    /// An empty section, paid for with its place in a sheet that holds `before`.
    fn new_section(&mut self, name: &str, ix: Option<u32>, before: usize) -> Result<Section, Error> {
        if before >= MAX_SECTIONS_PER_SHEET {
            return Err(LimitError { kind: LimitKind::SectionsInASheet, max: MAX_SECTIONS_PER_SHEET as u64 }.into());
        }
        self.sheets.take_items(1)?;
        self.sheets.take_bytes(SECTION_BYTES.saturating_add(push_bytes(before, POINTER_BYTES)))?;
        Ok(Section::new(name, ix))
    }

    fn rows_into(&mut self, section: &mut Section, rows: &Rows<'t>, name: &str) -> Result<(), Error> {
        for source in &rows.list {
            if section.rows.len() >= MAX_ROWS_PER_SECTION {
                return Err(LimitError { kind: LimitKind::RowsInASection, max: MAX_ROWS_PER_SECTION as u64 }.into());
            }
            let mut row = Row { del: source.del, ..Row::default() };
            let mut bytes = ROW_BYTES.saturating_add(push_bytes(section.rows.len(), POINTER_BYTES));
            match &source.key {
                Key::Named(name) => {
                    if name.len() > diacraft_doc::MAX_NAME_BYTES {
                        return Err(LimitError { kind: LimitKind::NameBytes, max: diacraft_doc::MAX_NAME_BYTES as u64 }.into());
                    }
                    bytes = bytes.saturating_add(arc_str(name.len()));
                    row.name = Some(Arc::from(name.as_ref()));
                }
                Key::Ix(ix) => row.ix = Some(*ix),
            }
            if let Some(local) = source.local_name {
                bytes = bytes.saturating_add(arc_str(local.len()));
                row.local_name = Some(Arc::from(local));
            }
            self.sheets.take_items(1)?;
            self.sheets.take_bytes(bytes)?;
            row.row_type = source.kind.map(|kind| self.row_type(kind));
            self.cells_into(&mut row.cells, &source.cells, Some(name))?;
            section.rows.push(Arc::new(row));
        }
        Ok(())
    }

    fn cells_into(&mut self, into: &mut diacraft_doc::Cells, from: &Cells<'t>, section: Option<&str>) -> Result<(), Error> {
        for (name, el) in &from.list {
            let (value, formula) = self.model_cell(el, section, name);
            let written = [("V", value.as_deref()), ("F", formula), ("U", el.attr("Unit")), ("E", el.attr("Err"))];
            let mut attributes: Vec<(&str, &str)> = Vec::with_capacity(written.len());
            attributes.extend(written.iter().filter_map(|(name, value)| value.map(|value| (*name, value))));
            self.sheets.put_cell_attrs(&mut Cx::new(&mut self.quiet, ""), into, name, &attributes)?;
        }
        Ok(())
    }

    /// The link `name` of a sheet element to a style: one that names none is reset to style 0 and counted.
    pub(crate) fn style_link(&mut self, el: &El, name: &str) -> Option<u32> {
        let written = el.attr(name)?;
        match whole(written).filter(|id| self.styles.contains(id)) {
            Some(id) => Some(id),
            None => {
                let value: String = written.chars().take(40).collect();
                self.notes.note(STYLE_LINK_INVALID, &format!("{name}={value}"));
                Some(0)
            }
        }
    }

    /// Keeps the attributes `names` of `el` as the model keeps an attribute it has no field for.
    pub(crate) fn keep_attributes(&mut self, el: &El, names: &[&str], into: &mut diacraft_doc::RawAttrs) -> Result<(), Error> {
        for (at, name) in names.iter().enumerate() {
            if let Some(value) = el.attr(name) {
                self.sheets.take_items(1)?;
                self.sheets.take_bytes(raw_attr_bytes(at, name.len(), value.len()))?;
                into.push(name, value);
            }
        }
        Ok(())
    }
}

/// The key of a row: a name in a section whose rows have one, else the index written, else the rows before it. `first` is the index a
/// section's first row has.
pub(crate) fn row_key<'t>(el: &'t El, keying: Keying, before: u32, first: u32) -> (Key<'t>, Option<&'t str>) {
    let named = |name: &str| el.attr(name).filter(|value| !value.is_empty());
    let ix = el.attr("IX").and_then(whole);
    if keying != Keying::Indexed {
        let (universal, local) = (named("NameU"), named("Name"));
        if let Some(name) = universal.or(local) {
            return (Key::Named(Cow::Borrowed(name)), local.filter(|local| *local != name));
        }
        // A section whose rows are numbered as well as named keeps the number: its formulas count by it.
        if (ix.is_none() || keying == Keying::Named)
            && let Some(id) = el.attr("ID").and_then(whole)
        {
            return (Key::Named(Cow::Owned(format!("Row_{id}"))), None);
        }
    }
    (Key::Ix(ix.unwrap_or_else(|| before.saturating_add(first))), None)
}

/// The name the model gives the cell `name` of the tab stop `ix`.
pub(crate) fn tab_cell(name: &str, ix: u32) -> Option<String> {
    matches!(name, "Position" | "Alignment").then(|| format!("{name}{ix}"))
}

/// The indices of the rows of a section, in order and each once.
fn indices(section: &Section) -> Box<[u32]> {
    let sorted: BTreeSet<u32> = section.rows.iter().filter(|row| !row.del).filter_map(|row| row.ix).collect();
    sorted.into_iter().collect()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/sheet/tests.rs"]
mod tests;
