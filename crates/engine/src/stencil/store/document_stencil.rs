//! The Document Stencil: the drawing's own masters read as a stencil, and which shapes use them.
//!
//! The stencil lists every master of the drawing that is not hidden, in the drawing's order. A hidden master that a cell names as a fill pattern, a line pattern or a line end
//! is listed too. Its id is [`ID`]: no built-in or bundled stencil takes it, and a stencil file is `file-n`.
//!
//! The listing is made from the document it is given, so it follows every drop, undo and master command at once. A master is in use when a shape of a page or of
//! another master is its instance, or when a `USE` names it in a cell of a shape, a style, a page, another master or the document's own sheet (a pattern, a line end, a colour set, a data
//! graphic, in any letter case and inside any formula); [`Uses`] counts the users in one walk of the drawing, bounded by [`MAX_SCANNED_SHAPES`]. The same walk notes the stems a formula reads a shape by
//! (`Disc.7!`, which finds the instance of `ID` 7 that has no name of its own, of the master whose `NameU` is `Disc`), for a rename that must leave a `NameU`
//! as it is.

mod use_kind;
mod uses;

use diacraft_doc::{Document, FormulaSlot, Sheet};
use diacraft_formula::Qualifier;
use diacraft_vsdx::{MasterNames, sheet_use_names};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::draw::data_graphic::definition;
use crate::draw::may_name_by_id;
use crate::stencil::{MAX_LISTED_MASTERS, MasterEntry, ModelCost, OpenedStencil};

pub(crate) use use_kind::Use;
pub(crate) use uses::{MAX_SCANNED_SHAPES, Uses};

/// The id of the Document Stencil in `stencil.list` and in every command that takes a stencil.
pub(crate) const ID: &str = "document";

/// The Document Stencil's title.
pub(crate) const TITLE: &str = "Document Stencil";

/// The most stems a walk keeps that formulas read a shape by. Past it the walk says every stem may be read.
const MAX_READ_STEMS: usize = 65_536;

/// The `PatternFlags` that make a master a line pattern, a line end or a fill pattern.
const PATTERN_FLAGS: [u32; 6] = [1, 65, 2, 1026, 4100, 20484];

/// How the cells of one sheet call a master by `USE`.
#[derive(Clone, Copy, Default)]
struct Called {
    /// By its universal name.
    universal: bool,
    /// By its `Name`, which is not its universal name.
    by_name: bool,
}

/// What one walk of a drawing knows: the names a `USE` can call a master by, and which masters are data graphic definitions.
struct Walk<'d> {
    known: MasterNames<'d>,
    definitions: HashSet<u32>,
    walked: usize,
    /// The stems (`<stem>` of `<stem>.<digits>!`) that formulas read a shape by, and whether there were more than [`MAX_READ_STEMS`].
    stems: HashSet<String>,
    stems_full: bool,
}

impl<'d> Walk<'d> {
    fn of(doc: &'d Document) -> Walk<'d> {
        let definitions = doc.masters.iter().filter(|m| definition::is_definition(m)).map(|m| m.id).collect();
        Walk { known: MasterNames::of(doc.masters.iter()), definitions, walked: 0, stems: HashSet::new(), stems_full: false }
    }

    /// Notes the stems the formulas of `sheet` read a shape by: a qualifier whose name ends in a point and digits (`Disc.7`), as the calculation reads a qualifier.
    fn note_stems(&mut self, sheet: &Sheet) {
        let mut read = |cells: &diacraft_doc::Cells| {
            for (_, cell) in cells {
                let FormulaSlot::Local(formula) = &cell.formula else { continue };
                if may_name_by_id(&formula.source) {
                    self.stems_full |= !add_stems(&formula.source, &mut self.stems);
                }
            }
        };
        read(&sheet.cells);
        for section in &sheet.sections {
            read(&section.cells);
            for row in &section.rows {
                read(&row.cells);
            }
        }
    }

    /// The masters the cells of `sheet` name by `USE`, each once with how the name calls it: not `own`, the master the sheet is part of.
    fn named_by(&mut self, sheet: &Sheet, own: Option<u32>) -> BTreeMap<u32, Called> {
        self.note_stems(sheet);
        let mut called = BTreeSet::new();
        sheet_use_names(sheet, &mut called);
        let mut found: BTreeMap<u32, Called> = BTreeMap::new();
        for name in &called {
            let Some(master) = self.known.find(name).filter(|m| Some(m.id) != own) else { continue };
            let universal = master.name_u.as_deref().is_some_and(|u| u == name.as_str() || u.to_lowercase() == name.to_lowercase());
            let by_name = !universal && master.name.as_deref().is_some_and(|local| local.to_lowercase() == name.to_lowercase());
            let held = found.entry(master.id).or_default();
            held.universal |= universal;
            held.by_name |= by_name;
        }
        found
    }
}

/// The drawing's masters as a stencil, made now. Nothing is kept: the stencil holds the document and the entries of its masters, and goes when the caller is done.
pub(crate) fn opened(doc: &Document) -> OpenedStencil {
    OpenedStencil::new(ID.to_owned(), TITLE.to_owned(), None, 0, ModelCost::default(), doc.clone())
}

/// Whether the master `entry` stands for is a pattern or a line end by its `PatternFlags`.
fn is_pattern(doc: &Document, entry: &MasterEntry) -> bool {
    doc.masters.get(entry.position).and_then(|m| m.pattern_flags).is_some_and(|flags| PATTERN_FLAGS.contains(&flags))
}

/// What `stencil.list {document: true}` adds: `{id, name, builtin, document, editable, masters, masters_total}`, the masters as a stencil file's are listed. Hidden masters are left out unless
/// a cell names them as a pattern or a line end.
pub(crate) fn listing(doc: &Document) -> Value {
    let stencil = opened(doc);
    let entries = stencil.entries();
    // The walk of the drawing is made only when a hidden master could be listed for it.
    let uses = entries.iter().any(|e| e.hidden && is_pattern(doc, e)).then(|| Uses::scan(doc));
    let shown = |e: &&MasterEntry| !e.hidden || uses.as_ref().is_some_and(|u| is_pattern(doc, e) && u.of(e.id).is_some());
    let listed: Vec<&MasterEntry> = entries.iter().filter(shown).collect();
    let masters: Vec<Value> = listed.iter().take(MAX_LISTED_MASTERS).map(|e| e.to_json()).collect();
    json!({ "id": ID, "name": TITLE, "builtin": false, "document": true, "editable": true, "masters": masters, "masters_total": listed.len() })
}

/// Adds to `stems` the stem of each qualifier of the formula `source` that ends in a point and digits, as the calculation reads a qualifier (`diacraft_calc::shape_name_of`). → `false` when the
/// set is past [`MAX_READ_STEMS`] and a stem was left out.
fn add_stems(source: &str, stems: &mut HashSet<String>) -> bool {
    let Ok(spans) = diacraft_formula::reference_spans(source) else { return true };
    for span in spans {
        let [Qualifier::Path(segments)] = span.reference.qualifiers.as_slice() else { continue };
        let Some(whole) = diacraft_calc::shape_name_of(segments) else { continue };
        let Some((stem, _)) = diacraft_calc::name_and_id(&whole) else { continue };
        if stems.len() >= MAX_READ_STEMS && !stems.contains(stem) {
            return false;
        }
        stems.insert(stem.to_owned());
    }
    true
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/document_stencil/tests.rs"]
mod tests;
