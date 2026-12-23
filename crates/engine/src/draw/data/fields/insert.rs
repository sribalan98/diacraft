//! Putting fields into the texts of shapes. The fields of one call are one write: their rows are written and the page is worked out once, each field is then worked out
//! with one evaluator, and the texts are put in and worked out once. A redraw of many tags costs one settle and not one for each tag.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_calc::rules::MAX_TEXT_BYTES;
use diacraft_calc::{Budget, EvalCtx, Evaluator, Value as Calc, colour_as_number, field_text};
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Ext, OdfText, Resolver, ShapeRef, SheetRef, Text, TextPart, Value};

use super::{
    Env, Inserted, Kind, MAX_FIELDS, MAX_STEPS, Planned, cache_edit, default_format, lacks_input, next_ix, row_addr, with_part, work_row,
    write_results,
};
use crate::draw::worked::Worked as CellReader;
use crate::draw::{Problem, require_shape, shape_mut, shown_parts, write_cells};

/// One field to put into the text of a shape.
pub struct Placing {
    /// The shape that takes the field, found already.
    pub at: ShapeRef,
    /// The characters put at the end of the text ahead of the field: none for a field put among the text that is there.
    pub lead: String,
    /// The place in the characters of the text where the field goes: the end when `None`.
    pub at_char: Option<usize>,
    /// What the field is made of ([`plan`](super::plan)).
    pub plan: Planned,
}

/// A shape that takes fields: its text as it will be, with an empty field where each new one goes.
struct Filling {
    at: ShapeRef,
    parts: Vec<TextPart>,
    ext: Ext<OdfText>,
    /// The `IX` of the next field of the shape, and how many fields it has.
    next: u32,
    count: usize,
}

/// A field that has its place: the shape by its place in the fillings, and the row's `IX`.
struct Placed {
    shape: usize,
    ix: u32,
    at_char: usize,
}

/// What the fields work out to: what was made, the cells to write and the worked values to keep.
struct Outcome {
    made: Vec<Inserted>,
    writes: Vec<(SheetRef, CellAddr, CellEdit)>,
    results: Vec<(SheetRef, CellAddr, CellEdit)>,
}

/// Puts a field into shape `id` of a page at character `at_char` of its text (the end when `None`), as the plan says: its row is made, what it shows is worked out and the `fld` is put in the
/// text, as one edit. Refused, with the document as it was, for a shape that holds [`MAX_FIELDS`] fields, a place past the text, and a formula whose value is an error or a function that
/// cannot be worked out.
pub fn insert_field(doc: &mut Document, page: u32, id: u32, at_char: Option<usize>, plan: &Planned, env: &Env) -> Result<Inserted, Problem> {
    let at = require_shape(doc, page, id)?;
    let placing = Placing { at, lead: String::new(), at_char, plan: plan.clone() };
    insert_fields(doc, page, &[placing], env)?.pop().ok_or_else(|| Problem::failed("the shape went away"))
}

/// [`insert_field`] for many fields, in the order given (a shape may take more than one): one write of the rows, one settle of the page, one evaluator for what each shows, and one settle
/// of the texts. Refused as a whole, with the document as it was, when any of them is refused.
pub fn insert_fields(doc: &mut Document, page: u32, placings: &[Placing], env: &Env) -> Result<Vec<Inserted>, Problem> {
    if placings.is_empty() {
        return Ok(Vec::new());
    }
    let was = doc.clone();
    let made = put_fields(doc, page, placings, env, &was);
    if made.is_err() {
        *doc = was;
    }
    made
}

/// What `insert_field` would show, with nothing changed: on a copy of the document, which is let go of.
pub fn sample(doc: &Document, page: u32, id: u32, plan: &Planned, env: &Env) -> Result<Inserted, Problem> {
    let mut probe = doc.clone();
    insert_field(&mut probe, page, id, None, plan, env)
}

fn put_fields(doc: &mut Document, page: u32, placings: &[Placing], env: &Env, was: &Document) -> Result<Vec<Inserted>, Problem> {
    let (mut fillings, placed) = place(doc, placings)?;
    let cells = write_rows(doc, placings, &fillings, &placed)?;
    crate::draw::settle::settle_cells(doc, page, cells)?;
    let Outcome { made, writes, results } = work_out(doc, env, placings, &fillings, &placed)?;
    write_cells(doc, writes)?;
    write_results(doc, results)?;
    let shown: HashMap<(usize, u32), Arc<str>> = placed.iter().zip(&made).map(|(p, m)| ((p.shape, p.ix), Arc::from(m.shown.as_str()))).collect();
    for (n, filling) in fillings.iter_mut().enumerate() {
        for part in &mut filling.parts {
            if let TextPart::Fld { ix, text } = part
                && let Some(new) = shown.get(&(n, *ix))
            {
                *text = Arc::clone(new);
            }
        }
    }
    let mut texts = Vec::with_capacity(fillings.len());
    for filling in fillings {
        let shape = shape_mut(doc, page, &filling.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        shape.text = Some(Arc::new(Text { parts: filling.parts, ext: filling.ext }));
        texts.push(filling.at);
    }
    crate::draw::settle::settle_texts(doc, page, &texts, None)?;
    // What a field shows may widen or lengthen a shape that is sized to its text: the connectors glued to it follow.
    crate::draw::settle::route_recalculated(doc, was, page)?;
    Ok(made)
}

/// Each shape's text as it is now, and where each field goes in it with its `IX`; every place is checked before anything is written.
fn place(doc: &Document, placings: &[Placing]) -> Result<(Vec<Filling>, Vec<Placed>), Problem> {
    let mut fillings: Vec<Filling> = Vec::new();
    let mut of: HashMap<&ShapeRef, usize> = HashMap::new();
    let mut placed = Vec::with_capacity(placings.len());
    for placing in placings {
        let n = match of.get(&placing.at) {
            Some(n) => *n,
            None => {
                let (next, count) = next_ix(doc, &placing.at)?;
                let shape = doc.shape(&placing.at).ok_or_else(|| Problem::failed("the shape went away"))?;
                // The place counts the characters the shape shows: its own text, or its master's when it holds none, which the field is put into as the shape's own.
                let parts = shown_parts(doc, &placing.at).into_owned();
                let ext = shape.text.as_ref().map(|t| t.ext.clone()).unwrap_or_default();
                fillings.push(Filling { at: placing.at.clone(), parts, ext, next, count });
                let n = fillings.len() - 1;
                of.insert(&placing.at, n);
                n
            }
        };
        let filling = fillings.get_mut(n).ok_or_else(|| Problem::failed("the shape went away"))?;
        if filling.count >= MAX_FIELDS {
            return Err(Problem::failed(format!("a shape holds at most {MAX_FIELDS} fields")));
        }
        if !placing.lead.is_empty() {
            filling.parts.push(TextPart::Chars(Arc::from(placing.lead.as_str())));
        }
        let total: usize =
            filling.parts.iter().map(|p| if let TextPart::Chars(s) = p { s.chars().count() } else { 0 }).fold(0, usize::saturating_add);
        let at_char = placing.at_char.unwrap_or(total);
        let ix = filling.next;
        filling.parts = with_part(&filling.parts, at_char, TextPart::Fld { ix, text: Arc::from("") })?;
        filling.next = filling.next.checked_add(1).ok_or_else(|| Problem::failed("no field numbers are left on the shape"))?;
        filling.count += 1;
        placed.push(Placed { shape: n, ix, at_char });
    }
    Ok((fillings, placed))
}

/// Writes the `Field` rows of all the placings in one batch. → the cells to work out.
fn write_rows(doc: &mut Document, placings: &[Placing], fillings: &[Filling], placed: &[Placed]) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let mut writes = Vec::with_capacity(placed.len() * 3);
    let mut cells = Vec::with_capacity(placed.len() * 2);
    for (placing, field) in placings.iter().zip(placed) {
        let filling = fillings.get(field.shape).ok_or_else(|| Problem::failed("the shape went away"))?;
        let sheet = SheetRef::Shape(filling.at.clone());
        let type_now = placing.plan.kind.map_or(0, Kind::type_cell);
        // The format is a string, and a string says `STR`.
        let format = Cell::constant(Value::from_text(&placing.plan.format)).with_unit("STR");
        writes.push((sheet.clone(), row_addr(field.ix, "Value"), CellEdit::Cell(Cell::with_formula(&placing.plan.formula, None))));
        writes.push((sheet.clone(), row_addr(field.ix, "Format"), CellEdit::Cell(format)));
        writes.push((sheet.clone(), row_addr(field.ix, "Type"), CellEdit::Value(Value::from_text(&type_now.to_string()))));
        cells.push((sheet.clone(), row_addr(field.ix, "Value")));
        cells.push((sheet, row_addr(field.ix, "Format")));
    }
    write_cells(doc, writes)?;
    Ok(cells)
}

/// Works out what each field shows, with the session's clock and file, which the commit of the edit has not got: one evaluator for all of them, with the steps of one field for each.
fn work_out(doc: &Document, env: &Env, placings: &[Placing], fillings: &[Filling], placed: &[Placed]) -> Result<Outcome, Problem> {
    let evaldoc = env.document(doc);
    let mut ctx = EvalCtx::new(env.options(), Budget::with_steps(MAX_STEPS));
    let res = Resolver::new(&evaldoc);
    let cells = CellReader::new(&evaldoc);
    let mut ev = Evaluator::new(&evaldoc, &mut ctx);
    let language = evaldoc.props.language.clone();
    // The drawing that keeps the worked values: its rows give each its unit, as a recalculation would.
    let kept = Resolver::new(doc);
    let mut out = Outcome { made: Vec::with_capacity(placed.len()), writes: Vec::new(), results: Vec::new() };
    for (placing, field) in placings.iter().zip(placed) {
        let plan = &placing.plan;
        let filling = fillings.get(field.shape).ok_or_else(|| Problem::failed("the shape went away"))?;
        let sheet = SheetRef::Shape(filling.at.clone());
        let ix = field.ix;
        ev.grant_steps(MAX_STEPS.saturating_sub(ev.steps_left()));
        let worked = work_row(&mut ev, &res, &cells, &filling.at, ix, MAX_TEXT_BYTES);
        let mut format = worked.format.clone();
        let mut shown = worked.shown.clone();
        let kind = match &worked.value {
            Calc::Error(e) => {
                let words = format!("the field's formula {} gives {}", crate::error::shown(&plan.formula), e.text());
                return Err(if plan.category == "custom" { Problem::bad(words) } else { Problem::failed(words) });
            }
            Calc::Unsupported(name) if !lacks_input(name) => {
                return Err(Problem::bad(format!(
                    "the field's formula {} uses {}, which DiaCraft does not work out",
                    crate::error::shown(&plan.formula),
                    crate::error::shown(name)
                )));
            }
            Calc::Unsupported(_) => plan.kind.unwrap_or(Kind::Text),
            value => plan.kind.unwrap_or_else(|| Kind::of_value(value)),
        };
        out.results.extend(cache_edit(&kept, &sheet, row_addr(ix, "Value"), &worked.value));
        // A custom formula's type is what it gave, and a field that has no format (a custom formula's, a user cell's, a row of shape data that holds none) has its kind's, never an empty one:
        // an empty picture gives empty text.
        if plan.kind.is_none() {
            out.writes.push((sheet.clone(), row_addr(ix, "Type"), CellEdit::Value(Value::from_text(&kind.type_cell().to_string()))));
        }
        if format.trim().is_empty() {
            format = default_format(kind).to_owned();
            out.writes.push((sheet, row_addr(ix, "Format"), CellEdit::Value(Value::from_text(&format))));
            shown = field_text(&colour_as_number(doc, worked.value), &format, language.as_deref());
        }
        let shown = shown.unwrap_or_default();
        out.made.push(Inserted { ix, at: field.at_char, formula: plan.formula.clone(), format, shown, kind });
    }
    Ok(out)
}
