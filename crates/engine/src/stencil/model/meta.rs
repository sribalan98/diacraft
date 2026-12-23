//! What a built-in master carries besides its figure: its sizes by the units of the page, its Shape Data, `User` and shortcut-menu rows, its layers,
//! the keys a translation table looks its words up by, and what nobody knows yet.
//!
//! A family writes it ([`crate::stencil::family::Family::catalog`], by the identity of the master), and a master with no entry is built and listed as
//! it was. The rules are in `docs/commands/stencils.md` ("The catalogue of a master", "Stencil families"):
//! ([`MasterSpec::guid_for`]), observed sizes ([`Sizes::Observed`]: sizes that make no variant pair are evidence, which a
//! listing says as `observed`, and no metadata but [`Sizes::Variants`] changes an identity), (README M11).
//! What no
//! source says is listed in words ([`Catalog::unknown`]), and nothing of it is invented.

#![allow(
    dead_code,
    reason = "the vocabulary the families of 0.2.6 are written in, and the data its other owners read (layers, menu effects): a part of it is used when the task that needs it lands"
)]

mod action_row;
mod catalog;
pub(crate) mod renewed;
mod units;

pub use units::Units;

use diacraft_doc::{Cell, CellName, FormulaSlot, Row, SectionKey, Shape, Sheet, Value};

pub(crate) use action_row::ActionRow;

use crate::stencil::dress::{FieldDef, FieldKind};
use crate::stencil::group_master::{self, Factor};
use crate::stencil::look::Flag;
use crate::stencil::{MasterSpec, catalogue, number_text, put};
pub(crate) use catalog::{Catalog, Points};

const MM_PER_INCH: f64 = 25.4;

/// A size in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

/// What a source says of a master's sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Sizes {
    /// Nothing: the master's own size on every page.
    Own,
    /// What is known, one unit or both, which makes no variant: the master's own size drops and its identity is one.
    Observed { us: Option<Size>, metric: Option<Size> },
    /// A US and a metric size, each a variant of its own.
    Variants { us: Size, metric: Size },
}

/// What a `User` row of the catalogue holds.
#[derive(Clone, Copy, Debug)]
pub(crate) enum UserValue {
    /// A string.
    Text(&'static str),
    /// A formula, which the master's build settles. A constant length in it is the family's to scale.
    Formula(&'static str),
    /// The width the master is built at, as a length that follows the drop scale: a default width the source records.
    Width,
    /// The height the master is built at, in the same way.
    Height,
}

/// One `User` row of a master.
#[derive(Clone, Copy, Debug)]
pub(crate) struct UserRow {
    pub name: &'static str,
    pub value: UserValue,
}

/// How a fill pattern covers the fill: the bits of `PatternFlags` beside 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tiling {
    /// The tile repeated (no bit).
    Repeat,
    /// One copy at the centre of the fill (`&H1000`).
    Centre,
    /// One copy stretched to the fill (`&H2000`).
    Stretch,
}

/// How a line pattern covers the line: the bits of `PatternFlags` beside 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineMode {
    /// Tiled and deformed along a curve (no bit).
    Deformed,
    /// Tiled (16).
    Tiled,
    /// Stretched to a whole count (32).
    Stretched,
    /// Annotated (48).
    Annotated,
}

/// A master that is a pattern (ours): what a family declares in its [`Catalog`], and what the master's `PatternFlags` is built from ([`Pattern::flags`]). `scaled` is the
/// bit that scales the pattern with the page's drawing scale (`&H4000` for a fill, 64 for a line).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pattern {
    Fill { tiling: Tiling, scaled: bool },
    Line { mode: LineMode, scaled: bool },
}

impl Pattern {
    /// The `PatternFlags` the master holds (the bits, not MS-VSDX's short table): a fill is 4, with `&H1000` centred,
    /// `&H2000` stretched and `&H4000` scaled; a line is 1, with 16 tiled, 32 stretched, 48 annotated and 64 scaled.
    pub(crate) const fn flags(self) -> u32 {
        match self {
            Pattern::Fill { tiling, scaled } => {
                let mode = match tiling {
                    Tiling::Repeat => 0,
                    Tiling::Centre => 0x1000,
                    Tiling::Stretch => 0x2000,
                };
                4 | mode | if scaled { 0x4000 } else { 0 }
            }
            Pattern::Line { mode, scaled } => {
                let mode = match mode {
                    LineMode::Deformed => 0,
                    LineMode::Tiled => 16,
                    LineMode::Stretched => 32,
                    LineMode::Annotated => 48,
                };
                1 | mode | if scaled { 64 } else { 0 }
            }
        }
    }

    /// The word a listing says for it: `fill` or `line`.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Pattern::Fill { .. } => "fill",
            Pattern::Line { .. } => "line",
        }
    }

    /// The pattern the stencil index writes as `word` (`index/write.rs`): the kind and how it is laid, with `-scaled` after it.
    pub(in crate::stencil) fn of_word(word: &str) -> Option<Pattern> {
        let (word, scaled) = word.strip_suffix("-scaled").map_or((word, false), |rest| (rest, true));
        Some(match word {
            "fill-repeat" => Pattern::Fill { tiling: Tiling::Repeat, scaled },
            "fill-centre" => Pattern::Fill { tiling: Tiling::Centre, scaled },
            "fill-stretch" => Pattern::Fill { tiling: Tiling::Stretch, scaled },
            "line-deformed" => Pattern::Line { mode: LineMode::Deformed, scaled },
            "line-tiled" => Pattern::Line { mode: LineMode::Tiled, scaled },
            "line-stretched" => Pattern::Line { mode: LineMode::Stretched, scaled },
            "line-annotated" => Pattern::Line { mode: LineMode::Annotated, scaled },
            _ => return None,
        })
    }
}

impl MasterSpec {
    /// What the catalogue holds of the master, for the other parts of the engine that act on it (the layers of a drop, the effect of a menu item).
    pub(crate) fn catalog(&self) -> Option<&'static Catalog> {
        catalog_of(self)
    }

    /// What the master is as a pattern, as its family declares it; `None` for a master that is no pattern.
    pub(crate) fn pattern(&self) -> Option<Pattern> {
        match self.record() {
            Some(record) => record.pattern.as_deref().and_then(Pattern::of_word),
            None => catalog_of(self).and_then(|c| c.pattern),
        }
    }

    /// The layers a drop of this master from `stencil` (the home stencil when `None`) puts the shape on: the membership's where it says them, else the master's own.
    pub(crate) fn layers_in(&self, stencil: Option<&str>) -> Vec<&'static str> {
        let membership = stencil.and_then(|id| catalogue::current().membership(id, self.id));
        if let Some(layers) = membership.and_then(|membership| membership.layers) {
            return layers;
        }
        match self.record() {
            Some(record) => record.layers.iter().map(String::as_str).collect(),
            None => catalog_of(self).map_or_else(Vec::new, |c| c.layers.to_vec()),
        }
    }

    /// Whether the master is a pattern and no shape to drop: a hidden master its family declares a fill or line pattern (the garden tiles). A drop of it is refused in
    /// words, and the pattern lists of an open stencil offer it.
    pub fn is_pattern_only(&self) -> bool {
        self.is_hidden() && self.pattern().is_some()
    }

    /// The Shape Data rows a drop of this master puts on the page when it has none of that name (ours): a page-wide value the master reads by `ThePage!Prop.<row>`, as
    /// the roads' base width. Only the site and map stencils declare one.
    pub(crate) fn page_data(&self) -> &'static [FieldDef] {
        match self.record() {
            Some(record) => crate::stencil::records::page_data(record),
            None => tables_page_data(self),
        }
    }

    /// The size this master has on a page of `units`, in drawing units: the size its family gives (`MasterSpec::declared_size_in`) as its drawing scale reads it (`scale.rs`).
    pub fn size_in(&self, units: Units) -> (f64, f64) {
        if let Some(record) = self.record() {
            let built = match units {
                Units::Us => record.built_us,
                Units::Metric => record.built_metric,
            };
            return built.unwrap_or_else(|| self.declared_size_in(units));
        }
        crate::stencil::scale::drawing_size(self, units, self.declared_size_in(units))
    }

    /// The size this master's family gives it for a page of `units`: the variant's, or its own (a master with one size). For a master of a scaled stencil it is read by the basis of the
    /// stencil's scale (a size on paper or in drawing units, `scale.rs`).
    pub(crate) fn declared_size_in(&self, units: Units) -> (f64, f64) {
        if let Some((us, metric)) = self.record().and_then(|record| record.variants) {
            return match units {
                Units::Us => us,
                Units::Metric => metric,
            };
        }
        match catalog_of(self).map(|c| c.sizes) {
            Some(Sizes::Variants { us, metric }) => {
                let size = match units {
                    Units::Us => us,
                    Units::Metric => metric,
                };
                (size.width, size.height)
            }
            _ => (self.width, self.height),
        }
    }

    /// Whether the master has a US and a metric size.
    pub fn has_unit_sizes(&self) -> bool {
        match self.record() {
            Some(record) => record.variants.is_some(),
            None => matches!(catalog_of(self).map(|c| c.sizes), Some(Sizes::Variants { .. })),
        }
    }

    /// The `BaseID` of the master a drawing gets on a page of `units`: a master with two sizes has an identity for each, with the units in the second group
    /// (`0001` US, `0002` metric); a master with one size has [`MasterSpec::guid`]. The `UniqueID` is made separately, from what the master holds (`unique.rs`).
    pub(crate) fn guid_for(&self, units: Units) -> String {
        if !self.has_unit_sizes() {
            return self.guid();
        }
        let (series, at) = self.written_identity();
        let variant: u16 = match units {
            Units::Us => 1,
            Units::Metric => 2,
        };
        guid_text(series, variant, at)
    }

    /// The series and ordinal the master writes: the ones its descriptor declares, or, for a master renewed ([`renewed`]), its series and the new ordinal.
    pub(crate) fn written_identity(&self) -> (u16, u16) {
        (self.identity.0, renewed::ordinal_of(self.id).unwrap_or(self.identity.1))
    }

    /// Every identity a drawing may hold this master by, which are the ones a drop writes ([`MasterSpec::guid_for`]): each size's for a master with
    /// two sizes, else the one. An identity another version of DiaCraft wrote for the master is none of them: before 1.0.0 no version owes another
    /// compatibility.
    pub(crate) fn identities(&self) -> Vec<String> {
        if self.has_unit_sizes() { vec![self.guid_for(Units::Us), self.guid_for(Units::Metric)] } else { vec![self.guid()] }
    }

    /// What no source says of this master yet, in words; empty for a master the catalogue holds nothing of.
    #[cfg(feature = "stencil-tables")]
    pub fn unknown(&self) -> &'static [&'static str] {
        self.table_catalog().map_or(&[][..], |c| c.unknown)
    }

    /// What the family's tables hold of the master, for a descriptor of the index too.
    #[cfg(feature = "stencil-tables")]
    fn table_catalog(&self) -> Option<&'static Catalog> {
        match self.record() {
            Some(_) => catalogue::table_spec(self.id).and_then(|spec| catalogue::with_tables(|| catalog_of(spec))),
            None => catalog_of(self),
        }
    }

    /// The report a drop of this master runs: `Some` for a report master, which places no shape of its own. The window draws such a
    /// master's tile from its own figure and never runs the report for it, and a sweep that drops every master passes it over.
    pub fn report(&self) -> Option<&'static crate::report::Report> {
        crate::stencil::hooks::report_of(self)
    }

    /// The word of the group a drop of this master places in its place: `Some` for a master whose drop places no shape of it, as a report master places none. The
    /// window draws such a master's tile from its own figure, and a sweep that drops every master passes it over.
    pub fn built(&self) -> Option<&'static str> {
        self.built_group().map(|group| group.id)
    }

    /// The group a drop of this master places, as a family declares it.
    pub(crate) fn built_group(&self) -> Option<&'static crate::stencil::family::BuiltGroup> {
        crate::stencil::hooks::built_of(self)
    }
}

/// A size given in millimetres.
pub(crate) const fn mm(width: f64, height: f64) -> Size {
    Size { width: width / MM_PER_INCH, height: height / MM_PER_INCH }
}

/// A field of a data row with no known default and no known prompt (M10: neither is known).
pub(in crate::stencil) const fn field(row: &'static str, label: &'static str, kind: FieldKind) -> FieldDef {
    FieldDef { row, label, kind, value: "", prompt: "" }
}

/// What the catalogue holds of a master, `None` for a master it holds nothing of.
pub(in crate::stencil) fn catalog_of(spec: &MasterSpec) -> Option<&'static Catalog> {
    catalogue::current().catalog_of(spec)
}

/// The Shape Data rows a drop puts on the page, as the tables give them: only the site and map stencils declare one.
#[cfg(feature = "stencil-tables")]
fn tables_page_data(spec: &MasterSpec) -> &'static [FieldDef] {
    crate::stencil::family_maps_site::page_data(spec)
}

#[cfg(not(feature = "stencil-tables"))]
fn tables_page_data(_: &MasterSpec) -> &'static [FieldDef] {
    &[]
}

/// The `PatternFlags` the master `spec` is built with: its declared pattern's, else a hidden line end's (`line_ends.rs`), else 0.
pub(in crate::stencil) fn pattern_flags_of(spec: &MasterSpec) -> u32 {
    spec.pattern().map_or_else(|| crate::stencil::line_ends::pattern_flags(spec), Pattern::flags)
}

/// The text of a built-in identity ([`MasterSpec::guid`]): the series and the ordinal, and in the second group `variant`, 0 or the units of a master with two sizes
/// ([`MasterSpec::guid_for`]).
pub(in crate::stencil) fn guid_text(series: u16, variant: u16, ordinal: u16) -> String {
    format!("{{D1AC{series:04X}-{variant:04X}-4000-8000-{ordinal:012X}}}")
}

/// A cell of a flag of a menu row, as the files hold a boolean: none for `Off`.
fn flag_cell(flag: Flag) -> Option<Cell> {
    match flag {
        Flag::Off => None,
        Flag::On => Some(Cell::constant(Value::from_text("1")).with_unit("BOOL")),
        Flag::Formula(formula) => Some(Cell::with_formula(formula, None).with_unit("BOOL")),
    }
}

/// A row of the `Actions` section for a catalogue's menu row.
fn action_row(item: &ActionRow) -> Row {
    let mut row = Row { name: Some(item.row.into()), ..Row::default() };
    row.cells.insert(CellName::new("Menu"), Cell::constant(Value::from_text(item.menu)).with_unit("STR"));
    if let Some(formula) = item.action {
        // An action cell runs when the item is chosen and is never worked out: its saved value is 0.
        row.cells.insert(CellName::new("Action"), Cell::with_formula(formula, Some(Value::from_text("0"))));
    }
    let checked = if item.checked { Flag::On } else { Flag::Off };
    for (name, flag) in [("Invisible", item.invisible), ("Disabled", item.disabled), ("Checked", checked)] {
        if let Some(cell) = flag_cell(flag) {
            row.cells.insert(CellName::new(name), cell);
        }
    }
    row
}

/// Adds `rows` to the section `name` of the sheet, which is made after the others when there is none.
fn append_rows(sheet: &mut Sheet, name: &str, rows: impl Iterator<Item = Row>) {
    let mut rows = rows.peekable();
    if rows.peek().is_none() {
        return;
    }
    // The name is one of the catalogue's own (`Actions`, `User`), so the sheet makes or finds the section.
    if let Ok(section) = sheet.section_mut(&SectionKey::new(name, None)) {
        for row in rows {
            section.append_row(std::sync::Arc::new(row));
        }
    }
}

/// A `User` row of the catalogue, for a master built at `size`.
fn user_row(row: &UserRow, (width, height): (f64, f64)) -> Row {
    let value = match row.value {
        UserValue::Text(text) => Cell::constant(Value::from_text(text)).with_unit("STR"),
        UserValue::Formula(formula) => Cell::with_formula(formula, None),
        UserValue::Width => default_length(width),
        UserValue::Height => default_length(height),
    };
    let mut made = Row { name: Some(row.name.into()), ..Row::default() };
    put(&mut made.cells, "Value", value);
    made
}

/// A default length of `inches` on the master's paper, as a `User` row holds it: all its digits times the factor of the drop scale, which the shape the row stands on
/// reads from its own cell. The cached value is the length, since a master reads a factor of 1.
fn default_length(inches: f64) -> Cell {
    match Value::from_number(inches) {
        Some(value) => Cell::with_formula(&format!("{inches}*{}", group_master::drop_factor(Factor::Shape)), Some(value)).with_unit("IN"),
        None => exact_length(inches),
    }
}

/// Puts what the catalogue holds besides its data on the master's shape, which was built at `size` for `units`: the exact size where the catalogue says one (all its digits, so that no size is
/// rounded into the other), the unit the lengths of a metric variant show, the menu rows and the `User` rows. → whether the values the formulas gave must be worked out again (the size is no
/// whole number of the nine decimals the builder rounds to).
pub(in crate::stencil) fn dress_master(catalog: &Catalog, units: Units, size: (f64, f64), shape: &mut Shape) -> bool {
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    let exact = catalog.sizes != Sizes::Own;
    if exact {
        for (name, value) in [("Width", size.0), ("Height", size.1)] {
            put(&mut sheet.cells, name, exact_length(value));
        }
    }
    append_rows(sheet, "Actions", catalog.actions.iter().map(action_row));
    append_rows(sheet, "User", catalog.user.iter().map(|row| user_row(row, size)));
    let metric = matches!(catalog.sizes, Sizes::Variants { .. }) && units == Units::Metric;
    if metric {
        show_in_millimetres(sheet);
    }
    // The metric sizes are no whole number of nine decimals, which the master's builder rounds a cached value to: what a formula gives is worked out again, with every digit
    // (`settle_values`), so that a pin and a local pin agree with the size to the last bit.
    metric || matches!(catalog.sizes, Sizes::Observed { .. })
}

/// Takes the cached value of every formula cell of a shape and its members away, but an action's (an action cell is never worked out) and a line end drawn from a master (`USE`,
/// whose value no recalculation gives).
pub(in crate::stencil) fn forget_values(shape: &mut Shape) {
    fn forget(cell: &mut Cell) {
        if matches!(&cell.formula, FormulaSlot::Local(f) if !f.source.starts_with("USE(")) {
            cell.value = None;
        }
    }
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    sheet.cells.values_mut().for_each(forget);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() != "Actions") {
        let section = std::sync::Arc::make_mut(section);
        section.cells.values_mut().for_each(forget);
        for row in section.rows.iter_mut() {
            std::sync::Arc::make_mut(row).cells.values_mut().for_each(forget);
        }
    }
    for at in 0..shape.children.len() {
        if let Some(member) = shape.children.get_mut(at) {
            forget_values(std::sync::Arc::make_mut(member));
        }
    }
}

/// A length constant in inches with every digit of its number ([`number_text`] rounds to nine places, which would make 25 mm a hair less than 25 mm).
pub(in crate::stencil) fn exact_length(n: f64) -> Cell {
    let value = Value::from_number(n).unwrap_or_else(|| Value::from_text(&number_text(n)));
    Cell::constant(value).with_unit("IN")
}

/// Makes every length of the sheet that shows inches show millimetres: the stored numbers stay inches.
pub(in crate::stencil) fn show_in_millimetres(sheet: &mut Sheet) {
    fn change(cell: &mut Cell) {
        if cell.unit.as_deref() == Some("IN") {
            cell.unit = Some("MM".into());
        }
    }
    sheet.cells.values_mut().for_each(change);
    for section in &mut sheet.sections {
        let section = std::sync::Arc::make_mut(section);
        section.cells.values_mut().for_each(change);
        for row in section.rows.iter_mut() {
            std::sync::Arc::make_mut(row).cells.values_mut().for_each(change);
        }
    }
}

#[cfg(all(test, feature = "stencil-tables"))]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/meta/probes.rs"]
mod probes;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/meta/tests.rs"]
mod tests;
