//! Giving a copy the `ID`s of its own in the formulas that name shapes (`docs/commands/clipboard.md` "Formulas in a copy").
//!
//! Every `Sheet.<id>!` in a copy's formula whose `<id>` is a shape copied becomes `Sheet.<new>!`, and so does a `<stem>.<id>!` that names a shape
//! copied with no name of its own ([`remap_instances`]). A reference by name, a `Sheet.<id>` after another qualifier and text in a string or a quoted
//! name are kept, as is the rest of the formula, character for character. The references are the ones the formula parser reads ([`chains_of`]), so a
//! name that ends in `Sheet.<id>` is a name, and a formula the parser does not read is kept as it is. On another page a reference to a shape not copied
//! would reach another shape, so that cell is made the constant of its cached value, its `GUARD` and cached error going with the formula; a cell
//! with no cached value is left as it is.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Rebind, Resolved, Resolver, Sheet};
use diacraft_formula::{PathQualifier, QualifierChain, Segment};
use diacraft_sort::SharedSort as _;

/// The longest `ID` in digits (`u32::MAX` has ten).
const MAX_DIGITS: usize = 10;

/// The qualifiers before each reference and call of a formula, as the parser reads it; none for a formula that does not parse.
pub(crate) fn chains_of(source: &str) -> Vec<QualifierChain> {
    crate::tally::draw::formula_parsed();
    diacraft_formula::qualifier_chains(source).unwrap_or_default()
}

/// Whether the text can hold a `Sheet.<id>!`: a `!` and the word "sheet" in any case. Only such a formula is given to the parser.
pub(crate) fn may_name_a_sheet(source: &str) -> bool {
    source.contains('!') && source.as_bytes().windows(b"sheet".len()).any(|word| word.eq_ignore_ascii_case(b"sheet"))
}

/// The `ID` of a qualifier `Sheet.<id>`, with where its digits sit in `source`, the text it was read from: the word "Sheet" in any case, then one to ten
/// digits, neither with a row number. `None` for any other qualifier.
pub(crate) fn sheet_id(source: &str, qualifier: &PathQualifier) -> Option<(usize, usize, u32)> {
    let ([word, number], [_, place]) = (qualifier.path.as_slice(), qualifier.segments.as_slice()) else { return None };
    let digits: &str = &number.name;
    if !word.name.eq_ignore_ascii_case("sheet") || word.index.is_some() || number.index.is_some() {
        return None;
    }
    if !(1..=MAX_DIGITS).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // A quoted name holds its digits one byte in.
    let start = place.name.start + usize::from(source.get(place.name.clone())?.starts_with('\''));
    Some((start, start + digits.len(), digits.parse().ok()?))
}

/// The `Sheet.<id>!` references in a formula that name a shape of the page the formula is on, before a cell and before a call alike, in the order of the
/// text: where the digits start and end, and the `ID`. Only the first qualifier of a chain does: one after another qualifier is read on the sheet that
/// one names. Not the ones in a string or a quoted name, and none for a formula that does not parse.
pub(crate) fn sheet_refs(source: &str) -> Vec<(usize, usize, u32)> {
    if !may_name_a_sheet(source) {
        return Vec::new();
    }
    chains_of(source).iter().filter_map(|chain| sheet_id(source, chain.first()?.as_ref()?)).collect()
}

/// The formula `source` with each `Sheet.<id>!` whose `<id>` is a key of `map` naming the value instead; `None` when none does.
pub(crate) fn rewrite_refs(source: &str, map: &HashMap<u32, u32>) -> Option<String> {
    let edits: Vec<(usize, usize, String)> =
        sheet_refs(source).into_iter().filter_map(|(start, end, id)| map.get(&id).map(|new| (start, end, new.to_string()))).collect();
    if edits.is_empty() { None } else { splice(source, edits) }
}

/// The formula `source`, found on a master, as a sheet of the instance shows it: each `Sheet.<id>!` names the shape of the page that stands for the master's `<id>`,
/// and an `<id>` that none stands for is kept. `None` when no `<id>` has a shape. `res` finds the members of an instance once, however
/// many formulas name them.
pub(crate) fn page_names(res: &Resolver<'_>, rebind: &Rebind, source: &str) -> Option<String> {
    let map: HashMap<u32, u32> =
        sheet_refs(source).into_iter().filter_map(|(_, _, id)| Some((id, res.shape(&res.rebind(rebind, id)?)?.id))).collect();
    rewrite_refs(source, &map)
}

/// The formula of the cell the resolver `found`, as a sheet shows it ([`page_names`] for one found on a master). `None` for a cell with no formula.
pub(crate) fn shown_formula(res: &Resolver<'_>, found: &Resolved<'_>) -> Option<String> {
    let text = found.formula.cell?.formula.text()?;
    Some(found.rebind.as_ref().and_then(|rebind| page_names(res, rebind, text)).unwrap_or_else(|| text.to_owned()))
}

/// Whether the formula names, by `Sheet.<id>!`, a shape that is not a key of `map`: a shape that was not copied.
pub(crate) fn refers_outside(source: &str, map: &HashMap<u32, u32>) -> bool {
    sheet_refs(source).iter().any(|(_, _, id)| !map.contains_key(id))
}

/// Whether a text holds a point, digits and a `!`, as a `<name>.<id>!` reference does: the name may close its quote (`'Big-disc.v2.7'!`) or be followed by blanks before the `!`.
pub(crate) fn may_name_by_id(source: &str) -> bool {
    let bytes = source.as_bytes();
    bytes.iter().enumerate().filter(|(_, b)| **b == b'!').any(|(bang, _)| {
        let head = bytes.get(..bang).unwrap_or_default().trim_ascii_end();
        let head = head.strip_suffix(b"'").unwrap_or(head);
        let digits = head.iter().rev().take_while(|b| b.is_ascii_digit()).count();
        digits > 0 && head.len().checked_sub(digits.saturating_add(1)).and_then(|at| head.get(at)) == Some(&b'.')
    })
}

/// `source` with the text from `start` to `end` of each of `edits` taken out and `text` put in its place, in the order of the text; an edit that begins inside the one before is
/// passed over. `None` for an edit outside the text.
pub(crate) fn splice(source: &str, mut edits: Vec<(usize, usize, String)>) -> Option<String> {
    edits.shared_sort_by_key(|e| e.0);
    let mut out = String::with_capacity(source.len());
    let mut copied = 0_usize;
    for (start, end, text) in edits {
        if start < copied {
            continue;
        }
        out.push_str(source.get(copied..start)?);
        out.push_str(&text);
        copied = end;
    }
    out.push_str(source.get(copied..)?);
    Some(out)
}

/// The formula `source` with each qualifier `<stem>.<id>`, alone before a `!`, of a reference or a call, naming `Sheet.<new>` for the `ID` `map` gives; `None`
/// when none does. `<stem>` is the one `stems` holds for `<id>`: the master's stem of a shape copied that has no name of its own (`diacraft_calc::master_stem`).
fn instance_refs(source: &str, stems: &HashMap<u32, Arc<str>>, map: &HashMap<u32, u32>) -> Option<String> {
    if !may_name_by_id(source) {
        return None;
    }
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    for chain in chains_of(source) {
        let [Some(qualifier)] = chain.as_slice() else { continue };
        let Some(new) = instance_named(&qualifier.path, stems).and_then(|id| map.get(&id)) else { continue };
        let (Some(first), Some(last)) = (qualifier.segments.first(), qualifier.segments.last()) else { continue };
        edits.push((first.name.start, last.name.end, format!("Sheet.{new}")));
    }
    if edits.is_empty() { None } else { splice(source, edits) }
}

/// The `ID` of the shape of `stems` (a shape with no name of its own, by its master's stem) that the qualifier `path` names by stem and `ID`, read as the
/// calculation reads it (`diacraft_calc::shape_name_of`): `Disc.7`, `'Disc.7'` and `Big disc.v2.8` are told alike.
pub(crate) fn instance_named(path: &[Segment], stems: &HashMap<u32, Arc<str>>) -> Option<u32> {
    let whole = diacraft_calc::shape_name_of(path)?;
    let (stem, id) = diacraft_calc::name_and_id(&whole)?;
    stems.get(&id).is_some_and(|held| **held == *stem).then_some(id)
}

/// A sheet whose formulas that read a shape copied, which has no name of its own, by its master's stem and its `ID` (`Disc.7!`) read its copy by `Sheet.<new>!`.
/// `stems` gives the stem of each such shape copied by its `ID`, `map` the `ID` of its copy. The same sheet when no formula does.
pub(crate) fn remap_instances(sheet: &Arc<Sheet>, stems: &HashMap<u32, Arc<str>>, map: &HashMap<u32, u32>) -> Arc<Sheet> {
    if stems.is_empty() {
        return Arc::clone(sheet);
    }
    let changed: Vec<(CellAddr, Cell)> = cells(sheet)
        .into_iter()
        .filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            let source = instance_refs(&formula.source, stems, map)?;
            let mut next = cell.clone();
            next.formula = Cell::with_formula(&source, None).formula;
            Some((addr, next))
        })
        .collect();
    with_cells(sheet, changed)
}

/// Every cell of a sheet with its address: those directly under it, under each section, and in each row (a row told by its key).
pub(crate) fn cells(sheet: &Sheet) -> Vec<(CellAddr, &Cell)> {
    let mut out: Vec<(CellAddr, &Cell)> = Vec::new();
    for (name, cell) in &sheet.cells {
        out.push((CellAddr::direct(name.as_str()), cell));
    }
    for section in &sheet.sections {
        for (name, cell) in &section.cells {
            out.push((CellAddr::in_section(section.name.as_str(), section.ix, name.as_str()), cell));
        }
        for row in &section.rows {
            let Some(key) = row.key(section.name.as_str()) else { continue };
            for (name, cell) in &row.cells {
                out.push((CellAddr::in_row(section.name.as_str(), section.ix, key.clone(), name.as_str()), cell));
            }
        }
    }
    out
}

/// A sheet with these cells replaced, found by their addresses; the same sheet (one more reference to it) when there are none.
pub(in crate::draw) fn with_cells(sheet: &Arc<Sheet>, changed: Vec<(CellAddr, Cell)>) -> Arc<Sheet> {
    if changed.is_empty() {
        return Arc::clone(sheet);
    }
    let mut next = (**sheet).clone();
    for (addr, cell) in changed {
        // The cell is there: it was found by its address. A failure would be a sheet too large to hold the cell, which it already did.
        if next.set_cell(&addr, cell).is_err() {
            return Arc::clone(sheet);
        }
    }
    Arc::new(next)
}

/// The cell as the constant of its cached value, as `CellEdit::Value` makes a cell one: its formula taken away (a `GUARD` with it: a constant is not
/// guarded), **its error cleared** (the `E` of the last evaluation says what the formula gave, and a constant gives nothing: kept, it would be reported
/// for ever, and on the end of a connector would make a reroute skip the connector), its value, unit and the rest kept. `None` for a cell
/// with **no cached value** (a malformed cell): it has nothing to be a constant of, and an empty cell would read as 0, so its formula is
/// kept.
pub(in crate::draw) fn frozen(cell: &Cell) -> Option<Cell> {
    cell.value.as_ref()?;
    Some(Cell { formula: FormulaSlot::Absent, error: None, ..cell.clone() })
}

/// A sheet whose formulas name the copies in `map` where they named the shapes they were copied from. The same sheet (one more reference to it)
/// when no formula names one, which is what most shapes' are: an instance holds a pin and little else.
///
/// With `other_page` the copy is on another page, where `Sheet.<id>!` reaches the shape of the new page with that `ID` and not the original:
/// a cell whose formula names a shape that was not copied is made the constant of its cached value, as the end of a connector
/// whose shape was not copied is, since it would be read against some other shape or none.
pub(crate) fn remap_sheet(sheet: &Arc<Sheet>, map: &HashMap<u32, u32>, other_page: bool) -> Arc<Sheet> {
    let changed: Vec<(CellAddr, Cell)> = cells(sheet)
        .into_iter()
        .filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            if other_page
                && refers_outside(&formula.source, map)
                && let Some(constant) = frozen(cell)
            {
                return Some((addr, constant));
            }
            let source = rewrite_refs(&formula.source, map)?;
            let mut next = cell.clone();
            next.formula = Cell::with_formula(&source, None).formula;
            Some((addr, next))
        })
        .collect();
    with_cells(sheet, changed)
}

/// The sheet of the copy of a shape: each name of a shape copied with it is made the name of that shape's copy, in a formula that reads it by `Sheet.<id>!` or by its master's stem and `ID`,
/// and in the plain numbers that name one ([`crate::schedule::parts::remap_ties`]).
pub(crate) fn remap_copy(sheet: &Arc<Sheet>, stems: &HashMap<u32, Arc<str>>, map: &HashMap<u32, u32>, other_page: bool) -> Arc<Sheet> {
    crate::schedule::parts::remap_ties(&remap_instances(&remap_sheet(sheet, map, other_page), stems, map), map)
}

/// A sheet in which each cell whose formula names, by `Sheet.<id>!`, a shape in `gone` is the constant of its cached value (a group that
/// is taken apart is not there for a formula to read). The same sheet when no formula does.
pub(crate) fn freeze_refs(sheet: &Arc<Sheet>, gone: &HashSet<u32>) -> Arc<Sheet> {
    let changed: Vec<(CellAddr, Cell)> = cells(sheet)
        .into_iter()
        .filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            if !sheet_refs(&formula.source).iter().any(|(_, _, id)| gone.contains(id)) {
                return None;
            }
            frozen(cell).map(|constant| (addr, constant))
        })
        .collect();
    with_cells(sheet, changed)
}

/// [`freeze_refs`] for the direct cells `names` of a sheet alone, each whose formula names, by `Sheet.<id>!`, a shape for which `named` holds: the
/// alignment cells of a shape released from a guide (`snap::hold`), whatever the call round the guide's (`GUARD(INTERSECTX(...))`,
/// `INTERSECTX(...)+0`). The same sheet when none does.
pub(crate) fn freeze_refs_of(sheet: &Arc<Sheet>, names: &[&str], named: impl Fn(u32) -> bool) -> Arc<Sheet> {
    let changed: Vec<(CellAddr, Cell)> = names
        .iter()
        .filter_map(|name| {
            let cell = sheet.cell(name)?;
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            if !sheet_refs(&formula.source).iter().any(|(_, _, id)| named(*id)) {
                return None;
            }
            frozen(cell).map(|constant| (CellAddr::direct(name), constant))
        })
        .collect();
    with_cells(sheet, changed)
}

/// The name of a copy of a numbered name: `Process.4` copied to the shape with `ID` 9 is `Process.9`, and a name that does not end in the `ID` it was copied from is kept.
/// `None` when the name is kept (a nameless shape's default name is `Sheet.<id>`, which this follows for a name that is that). A copy of a shape that
/// holds its master's name alone is named by `names.rs`.
pub(crate) fn renamed(name: &str, old: u32, new: u32) -> Option<String> {
    let stem = name.strip_suffix(&old.to_string())?.strip_suffix('.')?;
    Some(format!("{stem}.{new}"))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/copy/remap/tests.rs"]
mod tests;
