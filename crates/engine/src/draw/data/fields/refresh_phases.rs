//! The phases in which a refresh works the fields out and puts what changed in.

pub(super) mod text_room;

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::rules::UNITS_PER_STEP;
use diacraft_calc::{Budget, EvalCtx, Evaluator};
use diacraft_doc::{CellAddr, CellEdit, Document, FormulaSlot, Resolver, Row, RowKey, SectionKey, ShapeRef, SheetRef, Text, TextPart};

use self::text_room::TextRoom;
use crate::draw::data::fields::{
    Env, Found, MAX_STEPS, TextChanges, cache_edit, ev_exhausted, has_inherited_row, keeps_its_text, row_addr, value_formula, work_row, write_results,
};
use crate::draw::worked::Worked as CellReader;
use crate::draw::{Problem, shape_mut};

/// What the phases of one refresh share.
struct FieldContext<'a> {
    doc: &'a Document,
    env: &'a Env,
    names_only: bool,
    backgrounds: &'a HashSet<u32>,
    strict: bool,
    shared: bool,
    /// The steps the call has for its fields.
    steps: u64,
}

/// What the evaluation of the fields gathered.
#[derive(Default)]
pub(super) struct FieldWork {
    pub(super) changes: Vec<TextChanges>,
    pub(super) results: Vec<(SheetRef, CellAddr, CellEdit)>,
    /// The shapes that show their master's text whose rows were worked out to another text, and how many fields: their rows are written, and no `Text`.
    pub(super) rows_only: Vec<(u32, ShapeRef)>,
    pub(super) rows_updated: usize,
    pub(super) examined: usize,
    /// Whether the fields passed the budget the call shares: the call is refused, after what they took is charged.
    pub(super) passed: bool,
    pub(super) used: u64,
    /// The bytes of the field texts built so far, which count against the steps of the call, 64 to a step.
    built: u64,
}

/// The background pages: a field there that reads the page shows the page that uses the background, and keeps the text it has.
pub(super) fn background_pages(doc: &Document) -> HashSet<u32> {
    doc.pages.iter().filter(|p| p.background).map(|p| p.id).collect()
}

/// Worked out on the document as it is; nothing is changed until all are.
pub(super) fn work_fields(
    doc: &Document,
    env: &Env,
    found: &[Found],
    names_only: bool,
    backgrounds: &HashSet<u32>,
    strict: bool,
    left: Option<&u64>,
) -> Result<FieldWork, Problem> {
    let evaldoc = env.document(doc);
    let steps = left.map_or(MAX_STEPS, |left| MAX_STEPS.min(*left));
    let ctx = FieldContext { doc, env, names_only, backgrounds, strict, shared: left.is_some(), steps };
    let mut eval_ctx = EvalCtx::new(env.options(), Budget::with_steps(steps));
    let res = Resolver::new(&evaldoc);
    let cells = CellReader::new(&evaldoc);
    let mut ev = Evaluator::new(&evaldoc, &mut eval_ctx);
    let mut work = FieldWork::default();
    for f in found {
        if work_shape(&ctx, &mut ev, &res, &cells, f, &mut work)? {
            break;
        }
    }
    work.used = ev.stats().steps.saturating_add(work.built / UNITS_PER_STEP as u64);
    Ok(work)
}

/// Works the fields of one shape out and gathers what changed for it.
fn work_shape(
    ctx: &FieldContext<'_>,
    ev: &mut Evaluator<'_, '_>,
    res: &Resolver<'_>,
    cells: &CellReader<'_>,
    f: &Found,
    work: &mut FieldWork,
) -> Result<bool, Problem> {
    let Some(shape) = ctx.doc.shape(&f.at) else { return Ok(false) };
    let sheet = SheetRef::Shape(f.at.clone());
    let rows = field_rows(ctx.doc, &sheet);
    // What each field shows now: the shape's own text's, or for a text its master gives it, the shape's own rows as the readers show them.
    let inherited_now: Cow<'_, [TextPart]> = if f.inherited {
        crate::draw::text_edit::master_text(res, &f.at).map_or(Cow::Borrowed(&[][..]), |m| diacraft_calc::inherited_parts(res, &f.at, &m.parts))
    } else {
        Cow::Borrowed(&[][..])
    };
    let shown_parts: &[TextPart] = if f.inherited { &inherited_now } else { shape.text.as_ref().map_or(&[][..], |t| t.parts.as_slice()) };
    // All the fields of the shape are parts of one text, which stays within what one text takes: a field that would pass it keeps its text, and is not built.
    let mut room = TextRoom::of(shown_parts);
    let mut row_written = false;
    let mut new_texts: Vec<(u32, String)> = Vec::new();
    // Whether the budget ended in this shape: no further field is worked out, and what was written for it stands and is settled like any other.
    let mut spent = false;
    // The `IX` values the shape's master gives rows for, found once for the shape and only when a field has no row of its own.
    let mut inherited: Option<HashSet<u32>> = None;
    for ix in &f.fields {
        let Some(own) = workable_row(ctx, res, f, &rows, &mut inherited, *ix) else { continue };
        work.examined += 1;
        let worked = work_row(ev, res, cells, &f.at, *ix, room.most(*ix));
        if let Some(text) = &worked.shown {
            room.take(*ix, text.len());
            work.built = work.built.saturating_add(text.len() as u64);
        }
        let value_cell = own.and_then(|r| r.cells.get("Value"));
        if f.inherited {
            // A field of the master's text: the shape's own row keeps the value it shows (`F` `Inh` where the shape holds no formula of it, as the reference application
            // saves it), and the shape is given no `Text`.
            if let Some(text) = &worked.shown
                && room.shown(*ix) != Some(text.as_str())
                && let Some(edit) = cache_edit(res, &sheet, row_addr(*ix, "Value"), &worked.value)
            {
                work.results.push(edit);
                work.rows_updated += 1;
                row_written = true;
            }
        } else if let Some(text) = &worked.shown
            && room.shown(*ix) != Some(text.as_str())
        {
            new_texts.push((*ix, text.clone()));
            // The value the row shows is kept with it, where the row works its value out by a formula of its own.
            if value_cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_))) {
                work.results.extend(cache_edit(res, &sheet, row_addr(*ix, "Value"), &worked.value));
            }
        }
        if ev_exhausted(ev) || ev.stats().steps.saturating_add(work.built / UNITS_PER_STEP as u64) > ctx.steps {
            if ctx.strict {
                return Err(Problem::failed("the fields take more work than one call does: name a shape or a page"));
            }
            // A budget the call shares with the pages it reached is spent: the call is refused as a routing that passes it is.
            work.passed = ctx.shared;
            spent = true;
            break;
        }
    }
    if !new_texts.is_empty() {
        work.changes.push((f.page, f.at.clone(), new_texts));
    }
    if row_written {
        work.rows_only.push((f.page, f.at.clone()));
    }
    Ok(spent)
}

/// The shape's own `Field` rows by `IX`, each made once for the shape.
fn field_rows<'a>(doc: &'a Document, sheet: &SheetRef) -> HashMap<u32, &'a Arc<Row>> {
    let mut rows: HashMap<u32, &'a Arc<Row>> = HashMap::new();
    if let Some(section) = doc.sheet_of(sheet).and_then(|s| s.section(&SectionKey::new("Field", None))) {
        for row in section.rows.iter() {
            if let Some(RowKey::Ix(ix)) = row.key("Field") {
                rows.entry(ix).or_insert(row);
            }
        }
    }
    rows
}

/// The shape's own row for field `ix`, when the field is worked out at all: `None` skips it, and `Some(None)` is a field with no row of its own.
fn workable_row<'a>(
    ctx: &FieldContext<'_>,
    res: &Resolver<'_>,
    f: &Found,
    rows: &HashMap<u32, &'a Arc<Row>>,
    inherited: &mut Option<HashSet<u32>>,
    ix: u32,
) -> Option<Option<&'a Arc<Row>>> {
    let own = rows.get(&ix).copied();
    // A `fld` with no row at all (a file's own text, which no row explains) shows what it was saved with: nothing says how to work it out.
    if own.is_none() && !has_inherited_row(res, &f.at, inherited, ix) {
        return None;
    }
    let value_cell = own.and_then(|r| r.cells.get("Value"));
    if keeps_its_text(res, &f.at, ix, ctx.names_only, ctx.backgrounds.contains(&f.page)) {
        return None;
    }
    // A row that reads the file's name is left alone by a refresh that does not know it: its own formula's, or for a master's text the formula it inherits.
    if !ctx.env.complete {
        let own_reads = value_cell.and_then(|c| c.formula.text()).is_some_and(|s| {
            let upper = s.to_ascii_uppercase();
            upper.contains("FILENAME") || upper.contains("DIRECTORY")
        });
        let inherited_reads = f.inherited && value_formula(res, &f.at, ix).is_some_and(|s| s.contains("FILENAME") || s.contains("DIRECTORY"));
        if own_reads || inherited_reads {
            return None;
        }
    }
    Some(own)
}

/// Puts the new texts and the cached values in, and gives how many fields changed.
pub(super) fn apply_changes(
    doc: &mut Document,
    changes: &[TextChanges],
    results: Vec<(SheetRef, CellAddr, CellEdit)>,
    rows_updated: usize,
) -> Result<usize, Problem> {
    let mut updated = 0usize;
    for (page, at, texts) in changes {
        let Some(shape) = shape_mut(doc, *page, &at.path) else { continue };
        let Some(text) = shape.text.clone() else { continue };
        // One copy of each new text, which every `fld` that names its row shares.
        let by_ix: HashMap<u32, Arc<str>> = texts.iter().map(|(i, t)| (*i, Arc::from(t.as_str()))).collect();
        let mut parts = text.parts.clone();
        for part in parts.iter_mut() {
            if let TextPart::Fld { ix, text: shown } = part
                && let Some(new) = by_ix.get(ix)
                && shown.as_ref() != new.as_ref()
            {
                *shown = Arc::clone(new);
                updated += 1;
            }
        }
        shape.text = Some(Arc::new(Text { parts, ext: text.ext.clone() }));
    }
    write_results(doc, results)?;
    updated += rows_updated;
    Ok(updated)
}

/// Settles the text of every shape whose fields changed, those of one page in one commit, within the steps the call shares when it has them.
pub(super) fn settle_changes(
    doc: &mut Document,
    changes: &[TextChanges],
    rows_only: &[(u32, ShapeRef)],
    mut left: Option<&mut u64>,
) -> Result<(), Problem> {
    // A commit indexes what reads what on its page: one for each shape would read the page once for each shape.
    let mut pages: BTreeMap<u32, Vec<ShapeRef>> = BTreeMap::new();
    for (page, at) in changes.iter().map(|(page, at, _)| (page, at)).chain(rows_only.iter().map(|(page, at)| (page, at))) {
        pages.entry(*page).or_default().push(at.clone());
    }
    for (page, shapes) in pages {
        // The commit that works out what reads the texts, and the routing of the pages it reaches, take their steps off the budget the call shares.
        crate::draw::settle::settle_texts(doc, page, &shapes, left.as_deref_mut())?;
    }
    Ok(())
}
