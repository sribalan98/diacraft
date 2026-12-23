//! Linking rows of a data set to shapes: `data.link`, `data.unlink`, `data.autolink` and `data.create_shapes`. The rules are parts C and D
//! and `docs/commands/data.md`, "Linking rows to shapes"; the work is [`crate::draw::data_linking`].
//!
//! Each is one undo step, named it. A command never opens a dialog: where a person would be asked whether to replace a link (the rule Prompt on existing link),
//! a caller says so with `replace`.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use diacraft_doc::data_sets::{Column, DataSet, LinkReplace, LinkRule, LinkTarget, MAX_LINK_RULES, MAX_SHAPES_PER_DATA_COMMAND};
use diacraft_doc::{Document, SheetRef};
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::data_link::{data_set, has_data_set, no_set, set_answer};
use crate::cmd::params::{optional_bool, optional_number, optional_whole, page_for, required_ids, target_page, units_per_inch};
use crate::cmd::shape::Batch;
use crate::cmd::{CommandSpec, optional_text, required_text, required_u32};
use crate::draw::data_linking::{self, Auto, Decorated, Linked, Quick};
use crate::draw::{self, layers};
use crate::error::{Result, bad, failed};
use crate::stencil::{self, PartKind};

// The names of the undo steps, as the reference was seen to call them: Link Row to Shape, the two of rows dropped on the page, Automatically Link for Link Data and Unlink Row
// from Shape.
const LINK_STEP: &str = "Link Row to Shape";
const AUTOLINK_STEP: &str = "Automatically Link";
const UNLINK_STEP: &str = "Unlink Row from Shape";
const CREATE_ONE_STEP: &str = "Drop On Page";
const CREATE_MANY_STEP: &str = "Drop Many Linked Shapes";

/// How far right and down of the shape before it each shape made from rows is: 3 % of the longer side of the page on paper.
const STEP_SHARE: f64 = 0.03;
/// The step of a page whose size says nothing usable, in inches on paper.
const STEP_NO_SIZE: f64 = 0.25;

/// What the command was asked, checked before anything is made.
struct Wanted {
    set: u32,
    rows: Vec<u32>,
    master: String,
    from: Option<String>,
    page: u32,
    at: (f64, f64),
    step: f64,
}

// ------------------------------------------------------------------------------------------------------------ data.unlink

/// What a call of `data.unlink` takes: for each data set, the shapes `(page, shape)`.
type ToUnlink = Vec<(u32, Vec<(u32, u32)>)>;

impl Wanted {
    /// The name of the undo step: one row dropped and several dropped are two in the reference.
    fn caption(&self) -> &'static str {
        if self.rows.len() > 1 { CREATE_MANY_STEP } else { CREATE_ONE_STEP }
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "data.link",
            "Link Row to Shape",
            ["Data", "External Data"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; row: whole number, the id of a row as data.rows \
             lists it; shapes: array of 1 to 5000 whole numbers. The shapes to link to the row, members of groups too, none of \
             them a guide; replace: true or false, optional, whether a shape linked to another row of the set takes this one. \
             Left out, a set whose link replace rule is always replaces the link, and a set whose rule is prompt refuses (the \
             window asks and sends true). A set whose rule is never refuses whatever replace says; page: whole number, \
             optional, the id of the page (default: the first page holding all the shapes). Each linked shape takes a Shape \
             Data field for each shown column, or its own field of the column's name or heading takes the value, with \
             DataLinked 1. A shape with no data graphic gets one while the drawing's Apply after Linking Data is on. One undo \
             step called Link Row to Shape. Answers {changed, page, linked, graphics, sets}, and notes when there are some",
            has_data_set,
            link
        ),
        cmd!(
            "data.unlink",
            "Unlink",
            ["Data", "External Data"],
            None,
            "shapes: array of 1 to 5000 whole numbers, optional, the shapes to unlink (give shapes or rows, not both); \
             rows: array of 1 to 5000 whole numbers, optional. The rows to unlink from every shape they are linked to, with set; \
             set: whole number, optional with shapes (default: every data set), needed with rows. The id of a data set as data.sets lists it; \
             page: whole number, optional with shapes, the id of the page (default: the first page holding all the shapes). \
             The shapes keep their fields and values, with DataLinked 0, so a refresh does not change them. Unlinking nothing is no undo step, else one called Unlink Row from Shape. \
             Answers {changed, unlinked, sets}, where unlinked lists {set, page, shape, row}",
            has_data_set,
            unlink
        ),
        cmd!(
            "data.autolink",
            "Link Data",
            ["Data", "Advanced Data Linking"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; \
             rules: array of 1 to 8 objects {column, to, label}, all of which a shape must match. In each, column is the identity of a column of the set, to is text (the shape's text), \
             name (the shape's name) or field (a Shape Data field of the shape), and label names that field by its label. A shape matches a row when the value of the column, as it is shown, \
             equals what the shape holds, taking no account of letter case or of blanks at the end. A shape that matches two rows takes the one with the lowest id; \
             shapes: array of 1 to 5000 whole numbers, optional. The shapes to look at (default: every top-level shape of the page, without guides, data graphics and shapes on locked layers); \
             replace: true or false, optional. Whether a shape linked to another row of the set takes the one it matches (default: false when the set's link replace rule is never, else true); \
             page: whole number, optional. The id of the page (default: the first page holding all the shapes, else the first page that is not a background). \
             The rules are kept with the data set, the linked shapes take their fields as data.link gives them, and a linked shape with no data graphic gets one while the drawing's \
             Apply after Linking Data is on. One undo step called Automatically Link. Answers {changed, page, linked, kept, unmatched, graphics, sets}, where linked lists {shape, row} \
             and kept the shapes that match a row but keep their link, with locked and notes when there are some",
            has_data_set,
            autolink
        ),
        cmd!(
            "data.create_shapes",
            "Create Shapes from Data",
            ["Data", "External Data"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; \
             rows: array of 1 to 5000 whole numbers, the ids of the rows, one shape each, a row named twice once; \
             master: text, optional. The id or the name of the master to make the shapes from, as shape.drop takes it (default: the Rectangle of the basic stencil); \
             stencil: text, optional. The stencil of the master, as shape.drop takes it; \
             at: object {x, y}, optional. The centre of the first shape in inches from the page's left and bottom edges (default: the middle of the page); \
             page: whole number, optional. The id of the page (default: the first page that is not a background). \
             Each shape is linked to its row and takes its fields, with no text. While the drawing's Apply after Linking Data is on it gets the data graphic of a shape of the page \
             linked to the same row, else one named after the data set. That one has a flag for the value of the last shown text column and a progress bar of the last shown number or currency \
             column. The first is centred at at, and each of the next is 3 % of the longer side of the page on paper to the right of the one before and as far below it. One undo step, called Drop On Page for one row and Drop Many Linked Shapes for more. \
             Answers {changed, page, ids, linked, graphics, sets}, where graphics lists the shapes given a data graphic, and notes when there are some",
            has_data_set,
            create_shapes
        ),
    ]
}

/// The `rows` list: between 1 and `MAX_SHAPES_PER_DATA_COMMAND` whole numbers, each once, in the order given.
fn row_list(p: &Value, cmd: &str) -> Result<Vec<u32>> {
    let wrong = || bad(cmd, format!("`rows` must be an array of 1 to {MAX_SHAPES_PER_DATA_COMMAND} row ids"));
    let Some(Value::Array(items)) = p.get("rows") else { return Err(wrong()) };
    if items.is_empty() || items.len() > MAX_SHAPES_PER_DATA_COMMAND {
        return Err(wrong());
    }
    let mut seen = HashSet::new();
    let mut rows = Vec::with_capacity(items.len());
    for item in items {
        let row = item.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)?;
        if seen.insert(row) {
            rows.push(row);
        }
    }
    Ok(rows)
}

/// The `shapes` list, each once, in the order given; `None` when it is left out.
fn shape_list(p: &Value, cmd: &str) -> Result<Option<Vec<u32>>> {
    if p.get("shapes").is_none_or(Value::is_null) {
        return Ok(None);
    }
    let mut seen = HashSet::new();
    Ok(Some(required_ids(p, "shapes", cmd)?.into_iter().filter(|id| seen.insert(*id)).collect()))
}

/// A data set DiaCraft could not read in full from its file takes no new link: its links can only be removed.
fn must_take_links(data: &DataSet, cmd: &str) -> Result<()> {
    if data.read_only().is_some() {
        let name = crate::error::shown(data.name());
        return Err(failed(cmd, format!("the data set \"{name}\" is read only: DiaCraft cannot update its source, so its rows cannot be linked")));
    }
    Ok(())
}

fn must_have_row(data: &DataSet, row: u32, cmd: &str) -> Result<()> {
    if data.row(row).is_none() {
        return Err(bad(cmd, format!("data set {} has no row {row}", data.id())));
    }
    Ok(())
}

/// `{sets}` for the data sets `ids`, as they are now.
fn sets_answer(doc: &Document, ids: &[u32], cmd: &str) -> Result<Vec<Value>> {
    ids.iter().map(|&id| doc.data_sets.get(id).map(|set| set_answer(&doc.data_sets, set)).ok_or_else(|| no_set(cmd, id))).collect()
}

fn with_notes(mut answer: Value, notes: &[String]) -> Value {
    if !notes.is_empty() {
        answer["notes"] = json!(notes);
    }
    answer
}

// ------------------------------------------------------------------------------------------------------------ data.link

/// Whether a link by hand may take the place of the link a shape has: the set's rule decides, and a caller that is asked says yes with `replace`.
fn check_replacing(data: &DataSet, page: u32, row: u32, shapes: &[u32], replace: Option<bool>, cmd: &str) -> Result<()> {
    let linked = shapes.iter().find_map(|&shape| data.row_of_shape(page, shape).filter(|&r| r != row).map(|r| (shape, r)));
    let Some((shape, other)) = linked else { return Ok(()) };
    let said = format!("shape {shape} is linked to row {other} of this data set");
    match data.settings().replace_links {
        LinkReplace::Never => Err(failed(cmd, format!("{said}, which never replaces a link (its Source Properties): unlink the shape first"))),
        LinkReplace::Prompt if replace != Some(true) => Err(failed(cmd, format!("{said}: give replace true to replace the link"))),
        LinkReplace::Always if replace == Some(false) => Err(failed(cmd, format!("{said}, and replace is false"))),
        _ => Ok(()),
    }
}

fn link(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.link";
    let set = required_u32(p, "set", ID)?;
    let row = required_u32(p, "row", ID)?;
    let shapes = shape_list(p, ID)?.ok_or_else(|| bad(ID, "missing `shapes`"))?;
    let replace = optional_bool(p, "replace", ID)?;
    let page = target_page(s, p, &shapes, ID)?;
    let above = s.id_floor(page);
    let (linked, decorated) = s.edit_if(LINK_STEP, |doc| {
        let data = data_set(&doc.data_sets, set, ID)?;
        must_take_links(data, ID)?;
        must_have_row(data, row, ID)?;
        check_replacing(data, page, row, &shapes, replace, ID)?;
        let pairs: Vec<(u32, u32)> = shapes.iter().map(|&shape| (shape, row)).collect();
        let (linked, left) = data_linking::link(doc, page, set, &pairs).map_err(|e| e.into_engine(ID))?;
        let mut decorated = data_linking::graphics_after_link(doc, page, set, &linked, above, Linked::ByHand).map_err(|e| e.into_engine(ID))?;
        decorated.notes.extend(data_linking::guarded_note(left));
        let changed = !linked.is_empty();
        Ok(((linked, decorated), changed))
    })?;
    let Decorated { highest, given: graphics, notes } = decorated;
    s.note_id(page, highest);
    let sets = sets_answer(s.document_or(ID)?, &[set], ID)?;
    let answer = json!({"changed": !linked.is_empty(), "page": page, "linked": linked, "graphics": graphics, "sets": sets});
    Ok(with_notes(answer, &notes))
}

/// What a call of `data.unlink` names: the shapes of a page, in one data set or in all, or the shapes the rows of one set are linked to.
fn what_to_unlink(s: &Session, p: &Value, cmd: &str) -> Result<ToUnlink> {
    let set = optional_whole(p, "set", cmd)?;
    let shapes = shape_list(p, cmd)?;
    let rows = p.get("rows").filter(|v| !v.is_null()).map(|_| row_list(p, cmd)).transpose()?;
    let doc = s.document_or(cmd)?;
    match (shapes, rows) {
        (Some(shapes), None) => {
            let page = target_page(s, p, &shapes, cmd)?;
            for &shape in &shapes {
                draw::require_shape_indexed(doc, page, shape).map_err(|e| e.into_engine(cmd))?;
            }
            let at: Vec<(u32, u32)> = shapes.iter().map(|&shape| (page, shape)).collect();
            Ok(match set {
                Some(set) => {
                    data_set(&doc.data_sets, set, cmd)?;
                    vec![(set, at)]
                }
                None => doc.data_sets.iter().map(|data| (data.id(), at.clone())).collect(),
            })
        }
        (None, Some(rows)) => {
            let set = set.ok_or_else(|| bad(cmd, "give `set`, the data set of the rows"))?;
            let data = data_set(&doc.data_sets, set, cmd)?;
            let by_row = data.shapes_by_row();
            let mut at = Vec::new();
            for row in rows {
                must_have_row(data, row, cmd)?;
                at.extend(by_row.get(&row).into_iter().flatten().copied());
            }
            if at.len() > MAX_SHAPES_PER_DATA_COMMAND {
                return Err(failed(cmd, format!("these rows link {} shapes, and one call unlinks at most {MAX_SHAPES_PER_DATA_COMMAND}", at.len())));
            }
            Ok(vec![(set, at)])
        }
        (Some(_), Some(_)) => Err(bad(cmd, "give `shapes` or `rows`, not both")),
        (None, None) => Err(bad(cmd, "give `shapes` or `rows`")),
    }
}

/// The answer of the data set `id` that is to be taken out, which writes each shape linked to it: one on a locked layer keeps the set.
pub(in crate::cmd) fn unlocked_set_answer(doc: &Document, id: u32, cmd: &str) -> Result<Value> {
    let set = data_set(&doc.data_sets, id, cmd)?;
    let linked: Vec<(u32, u32)> = set.links().map(|link| (link.page, link.shape)).collect();
    refuse_locked(doc, &linked, cmd)?;
    Ok(set_answer(&doc.data_sets, set))
}

/// [`data_linking::follow_column`], refused when it writes a linked shape on a locked layer. The shapes it writes are those it changes, so they are
/// asked after it, of the copy of the drawing that the refusal drops.
pub(in crate::cmd) fn follow_column_unlocked(doc: &mut Document, id: u32, before: &Column, cmd: &str) -> Result<usize> {
    let was = doc.clone();
    let left = data_linking::follow_column(doc, id, before).map_err(|e| e.into_engine(cmd))?;
    let mut pages: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for link in data_set(&doc.data_sets, id, cmd)?.links() {
        pages.entry(link.page).or_default().push(link.shape);
    }
    pages.into_iter().try_for_each(|(page, shapes)| layers::refuse_locked_changes(&was, doc, page, &shapes).map_err(|e| e.into_engine(cmd)))?;
    Ok(left)
}

/// A shape on a locked layer is not changed: the shapes the rows name are found here, those a call names are asked before it runs.
pub(in crate::cmd) fn refuse_locked(doc: &Document, at: &[(u32, u32)], cmd: &str) -> Result<()> {
    layers::refuse_locked_on_pages(doc, at.iter().copied()).map_err(|e| e.into_engine(cmd))
}

fn unlink(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.unlink";
    let wanted = what_to_unlink(s, p, ID)?;
    for (set, at) in &wanted {
        let doc = s.document_or(ID)?;
        let data = data_set(&doc.data_sets, *set, ID)?;
        let linked: Vec<(u32, u32)> = at.iter().copied().filter(|&(page, shape)| data.row_of_shape(page, shape).is_some()).collect();
        refuse_locked(doc, &linked, ID)?;
    }
    let taken = s.edit_if(UNLINK_STEP, |doc| {
        let mut taken = Vec::new();
        for (set, at) in &wanted {
            taken.extend(data_linking::unlink(doc, *set, at).map_err(|e| e.into_engine(ID))?);
        }
        let changed = !taken.is_empty();
        Ok((taken, changed))
    })?;
    let mut changed_sets: Vec<u32> = taken.iter().map(|u| u.set).collect();
    changed_sets.dedup();
    let sets = sets_answer(s.document_or(ID)?, &changed_sets, ID)?;
    let unlinked: Vec<Value> = taken.iter().map(|u| json!({"set": u.set, "page": u.page, "shape": u.shape, "row": u.row})).collect();
    Ok(json!({"changed": !unlinked.is_empty(), "unlinked": unlinked, "sets": sets}))
}

// ------------------------------------------------------------------------------------------------------------ data.autolink

/// The `rules` of Link Data: 1 to 8 objects `{column, to, label}`.
fn rules_of(p: &Value, cmd: &str) -> Result<Vec<LinkRule>> {
    let wrong = || bad(cmd, format!("`rules` must be an array of 1 to {MAX_LINK_RULES} objects {{column, to, label}}"));
    let Some(Value::Array(items)) = p.get("rules") else { return Err(wrong()) };
    if items.is_empty() || items.len() > MAX_LINK_RULES {
        return Err(wrong());
    }
    items
        .iter()
        .map(|item| {
            let Value::Object(object) = item else { return Err(wrong()) };
            if let Some(unknown) = object.keys().find(|k| !matches!(k.as_str(), "column" | "to" | "label")) {
                return Err(bad(cmd, format!("a rule takes column, to and label, not `{}`", crate::error::shown(unknown))));
            }
            let column = required_text(item, "column", cmd)?;
            let label = optional_text(item, "label", cmd)?;
            let target = match (required_text(item, "to", cmd)?, label) {
                ("text", None) => LinkTarget::Text,
                ("name", None) => LinkTarget::Name,
                ("field", Some(label)) => LinkTarget::Field(Arc::from(label)),
                ("field", None) => return Err(bad(cmd, "a rule `to` field needs `label`, the label of the Shape Data field")),
                ("text" | "name", Some(_)) => return Err(bad(cmd, "`label` goes with `to` field only")),
                _ => return Err(bad(cmd, "`to` must be text, name or field")),
            };
            Ok(LinkRule { column: Arc::from(column), target })
        })
        .collect()
}

fn autolink(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.autolink";
    let set = required_u32(p, "set", ID)?;
    let rules = rules_of(p, ID)?;
    let shapes = shape_list(p, ID)?;
    let replace = optional_bool(p, "replace", ID)?;
    let doc = s.document_or(ID)?;
    let page = match (optional_whole(p, "page", ID)?, &shapes) {
        (Some(page), _) => page,
        (None, Some(shapes)) => page_for(doc, None, shapes, ID)?,
        (None, None) => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
    };
    let data = data_set(&doc.data_sets, set, ID)?;
    must_take_links(data, ID)?;
    let replace = replace.unwrap_or(data.settings().replace_links != LinkReplace::Never);
    let above = s.id_floor(page);
    let Auto { matched, linked, decorated, new_rules } = s.edit_if(AUTOLINK_STEP, |doc| {
        let auto = data_linking::autolink(doc, page, set, &rules, shapes.as_deref(), replace, above).map_err(|e| e.into_engine(ID))?;
        let changed = auto.changed();
        Ok((auto, changed))
    })?;
    let Decorated { highest, given: graphics, notes } = decorated;
    s.note_id(page, highest);
    let doc = s.document_or(ID)?;
    let data = data_set(&doc.data_sets, set, ID)?;
    let rows = rows_linked(data, page, &linked);
    let sets = sets_answer(doc, &[set], ID)?;
    let mut answer = json!({
        "changed": new_rules || !rows.is_empty(), "page": page, "linked": rows, "kept": matched.kept, "unmatched": matched.unmatched, "graphics": graphics, "sets": sets
    });
    if matched.locked > 0 {
        answer["locked"] = json!(matched.locked);
    }
    Ok(with_notes(answer, &notes))
}

/// `{shape, row}` for each of the `shapes` of page `page` that data set `data` links to a row.
fn rows_linked(data: &DataSet, page: u32, shapes: &[u32]) -> Vec<Value> {
    shapes.iter().filter_map(|&shape| data.row_of_shape(page, shape).map(|row| json!({"shape": shape, "row": row}))).collect()
}

/// What `data.import` answers of its quick link, under `quick`: `{page, column, linked, graphics}`, with `refused` for a link that was refused, and `notes` when there are some.
pub(in crate::cmd) fn quick_answer(doc: &Document, set: u32, page: u32, quick: &Quick) -> Value {
    match quick {
        Quick::NoColumn => json!({"page": page, "column": null, "linked": [], "graphics": []}),
        Quick::Refused { column, words } => json!({"page": page, "column": column, "linked": [], "graphics": [], "refused": words}),
        Quick::Linked { column, auto } => {
            let rows = doc.data_sets.get(set).map_or_else(Vec::new, |data| rows_linked(data, page, &auto.linked));
            with_notes(json!({"page": page, "column": column, "linked": rows, "graphics": auto.decorated.given}), &auto.decorated.notes)
        }
    }
}

// ------------------------------------------------------------------------------------------------------------ data.create_shapes

/// The point `at` of `p`, `{x, y}` in inches, or none.
fn point_at(p: &Value, cmd: &str) -> Result<Option<(f64, f64)>> {
    match p.get("at") {
        None | Some(Value::Null) => Ok(None),
        Some(at @ Value::Object(object)) => {
            if object.keys().any(|k| !matches!(k.as_str(), "x" | "y")) {
                return Err(bad(cmd, "`at` takes x and y"));
            }
            match (optional_number(at, "x", cmd)?, optional_number(at, "y", cmd)?) {
                (Some(x), Some(y)) => Ok(Some((x, y))),
                _ => Err(bad(cmd, "`at` needs both x and y")),
            }
        }
        Some(_) => Err(bad(cmd, "`at` must be an object {x, y}")),
    }
}

/// A master that places a shape of its own can hold a row: one that builds a report, a group by a rule, a lane or a pool does not. One the lookup does not find is left to
/// `shape.drop` to refuse in its words.
fn check_master(master: &str, from: Option<&str>, cmd: &str) -> Result<()> {
    let spec = match from {
        Some(id) => stencil::named_stencil(id).and_then(|st| stencil::find_master_in(st, master)),
        None => stencil::find_master(master),
    };
    let Some(spec) = spec else { return Ok(()) };
    let builds = spec.report().is_some()
        || spec.built_group().is_some()
        || stencil::hooks::lays_lanes(spec)
        || matches!(spec.part_kind(), Some(PartKind::Pool | PartKind::Lane));
    if builds {
        return Err(bad(cmd, "that master places no shape of its own that can hold a row's data: choose another master"));
    }
    Ok(())
}

/// The middle of page `page`, in paper inches.
fn middle_of(doc: &Document, page: u32) -> (f64, f64) {
    let reader = draw::Reader::new(doc);
    let k = units_per_inch(doc, page);
    let half = |name: &str| {
        let n = reader.number(&SheetRef::Page(page), name) / k / 2.0;
        if n.is_finite() { n } else { 0.0 }
    };
    (half("PageWidth"), half("PageHeight"))
}

/// How far right and down of the shape before it each shape made from rows goes, in paper inches: 3 % of the longer side of the page on paper, whatever the page's units and
/// the drawing scale are, and a quarter of an inch for a page whose size says nothing usable.
fn step_of(doc: &Document, page: u32) -> f64 {
    let reader = draw::Reader::new(doc);
    let k = units_per_inch(doc, page);
    let side = |name: &str| reader.number(&SheetRef::Page(page), name) / k;
    let longer = side("PageWidth").max(side("PageHeight"));
    if longer.is_finite() && longer > 0.0 { longer * STEP_SHARE } else { STEP_NO_SIZE }
}

fn wanted(s: &Session, p: &Value, cmd: &str) -> Result<Wanted> {
    let set = required_u32(p, "set", cmd)?;
    let rows = row_list(p, cmd)?;
    let master = p.get("master").filter(|v| !v.is_null()).map(|_| crate::cmd::stencils::master_key(p, cmd)).transpose()?;
    let from = optional_text(p, "stencil", cmd)?;
    let (master, from) = match (master, from) {
        (Some(master), from) => (master, from.map(str::to_owned)),
        (None, None) => ("rectangle".to_owned(), Some("basic".to_owned())),
        (None, Some(_)) => return Err(bad(cmd, "`stencil` goes with `master`")),
    };
    check_master(&master, from.as_deref(), cmd)?;
    let at = point_at(p, cmd)?;
    let doc = s.document_or(cmd)?;
    let page = match optional_whole(p, "page", cmd)? {
        Some(page) if doc.page(page).is_some() => page,
        Some(page) => return Err(bad(cmd, format!("there is no page {page}"))),
        None => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(cmd, "the document has no pages"))?,
    };
    let data = data_set(&doc.data_sets, set, cmd)?;
    must_take_links(data, cmd)?;
    for &row in &rows {
        must_have_row(data, row, cmd)?;
    }
    let step = step_of(doc, page);
    let at = at.unwrap_or_else(|| middle_of(doc, page));
    Ok(Wanted { set, rows, master, from, page, at, step })
}

/// The places of the shapes made for the rows, in inches from the page's lower left corner as the drawing stands before them, each within what a shape can be placed at.
#[expect(clippy::cast_precision_loss, reason = "a row list holds at most MAX_SHAPES_PER_DATA_COMMAND rows")]
fn places(s: &Session, w: &Wanted, cmd: &str) -> Result<Vec<(f64, f64)>> {
    let k = units_per_inch(s.document_or(cmd)?, w.page);
    let places: Vec<(f64, f64)> = (0..w.rows.len()).map(|n| (w.at.0 + n as f64 * w.step, w.at.1 - n as f64 * w.step)).collect();
    if let Some(n) = places.iter().position(|&(x, y)| [x * k, y * k].iter().any(|c| !c.is_finite() || c.abs() > draw::MAX_COORD)) {
        let row = w.rows.get(n).copied().unwrap_or_default();
        return Err(bad(
            cmd,
            format!(
                "the shape of row {row} would be placed further than {} from the page's origin: give fewer rows, or a place nearer the page",
                draw::MAX_COORD
            ),
        ));
    }
    Ok(places)
}

/// Drops one shape of the master for each row, in the places, links them and gives them their data graphic, in one edit: the master is found once and the page grows once, after
/// the last drop. → the shapes, and what the graphics made.
fn make_shapes(s: &mut Session, w: &Wanted, cmd: &str) -> Result<(Vec<u32>, Decorated)> {
    let places = places(s, w, cmd)?;
    let batch = Batch::find(s, w.page, &w.master, w.from.as_deref(), cmd)?;
    let (page, set) = (w.page, w.set);
    let (ids, highest, decorated) = s.edit(w.caption(), |doc| {
        let dropped = batch.drop_all(doc, &places).map_err(|(n, mut problem)| {
            if let Some(row) = w.rows.get(n) {
                problem.message = format!("the shape of row {row} could not be made: {}", problem.message);
            }
            problem.into_engine(cmd)
        })?;
        let made: Vec<(u32, u32)> = dropped.ids.iter().copied().zip(w.rows.iter().copied()).collect();
        let (linked, left) = data_linking::link(doc, page, set, &made).map_err(|e| e.into_engine(cmd))?;
        // The shapes get a data graphic: `draw/data/data_linking/dropped.rs`.
        let mut decorated =
            data_linking::graphics_after_link(doc, page, set, &linked, dropped.highest, Linked::Dropped).map_err(|e| e.into_engine(cmd))?;
        decorated.notes.extend(data_linking::guarded_note(left));
        Ok((dropped.ids, dropped.highest, decorated))
    })?;
    s.note_id(page, highest.max(decorated.highest));
    Ok((ids, decorated))
}

fn create_shapes(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.create_shapes";
    let w = wanted(s, p, ID)?;
    let (ids, decorated) = make_shapes(s, &w, ID)?;
    let doc = s.document_or(ID)?;
    let data = data_set(&doc.data_sets, w.set, ID)?;
    let linked: Vec<Value> =
        ids.iter().filter_map(|&shape| data.row_of_shape(w.page, shape).map(|row| json!({"shape": shape, "row": row}))).collect();
    let sets = sets_answer(doc, &[w.set], ID)?;
    let answer = json!({"changed": true, "page": w.page, "ids": ids, "linked": linked, "graphics": decorated.given, "sets": sets});
    Ok(with_notes(answer, &decorated.notes))
}
