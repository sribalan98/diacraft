//! Insert Legend: a legend of the data graphics a page shows, built from the parts of the hidden stencil `data-legend`
//! (`stencil/families/drawn/family_galleries.rs`).
//!
//! The rules are in `docs/commands/data.md`, "Data graphic legend": the parts, the entries, the layout, made
//! once when the legend is inserted, the place and the bounds, [`MAX_FIELDS`] and [`MAX_ENTRIES`].
//! The parts are shapes of the page's own list, tied by their `Relationships` cells as any list and container is
//! (`draw/container`), and the outer list's `User.msvSDListDirection` says which way the field containers lie.

mod box4;
mod direction;
mod mark;

pub use direction::Direction;

use self::box4::Box4;
use self::mark::Mark;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, Shape, ShapeRef, Text, TextPart, Value};

use super::colour::{paint_cell, swatch_word};
use super::definition::{self, Item, ItemType, Matches, Operand, Rule};
use super::host::braced;
use crate::draw::read::Reader;
use crate::draw::{
    Follow, Problem, container, drop_shape_from, fields, fit_page, layers, page_index, page_stats, settle, shape_frame, shape_mut, units_per_inch,
};
use crate::stencil::number_text;

/// The most field containers a legend has.
pub const MAX_FIELDS: usize = 64;
/// The most entries a legend has, in all its inner lists.
pub const MAX_ENTRIES: usize = 512;
/// The most characters of a heading or a label.
const MAX_LABEL_CHARS: usize = 255;
/// The most shapes and members of a shape the page's extent is read from.
const LOOK_AT: usize = 100_000;
const LOOK_INTO: usize = 64;

const OUTER_LIST: &str = "data-legend.outer-list";
const FIELD_CONTAINER: &str = "data-legend.field-container";
const INNER_LIST: &str = "data-legend.inner-list";

/// The `User` row that holds the words a heading or an entry shows.
const LABEL_ROW: &str = "msvDGLegendText";
/// The `User` row that says which way the members of a list lie.
const DIRECTION_ROW: &str = "msvSDListDirection";
/// The `User` row that says which part of the legend a shape is.
const ROLE_ROW: &str = "msvDGLegendShapeType";
/// The title of the outer list.
const TITLE: &str = "Legend";
/// The role of the entry a Data Bar gives and the value its sample shows (DiaCraft's own: the reference's role of it is not read).
const BAR_ROLE: &str = "DataBarItem";
const BAR_SAMPLE: &str = "75";

/// The margin of a field container, in paper inches (the stencil's `msvSDContainerMargin`).
const MARGIN: f64 = 0.1875;
/// The share of a field container's height its heading takes in the stencil, and the band it gets here, in paper inches.
const BAND: f64 = 0.295;
/// The space between two entries of an inner list, in paper inches (the stencil's `msvSDListSpacing`, 1.5 mm).
const SPACING: f64 = 0.059_055_118;
/// The height of the inner list of a field no entry shows, in paper inches.
const EMPTY_LIST: f64 = 0.25;
/// The narrowest inner list, in paper inches.
const MIN_LIST: f64 = 0.6;
/// The room between the page's drawing and the legend, in paper inches.
const SIDE_GAP: f64 = 0.5;
/// The share of an entry's width its mark takes (the stencil's text block starts at 0.294).
const MARK_SHARE: f64 = 0.294;
/// What a letter of an 8-point label and of an 11-point heading is wide, and the room round the words, in paper inches: the least width a label or a heading is given.
const LABEL_LETTER: f64 = 0.065;
const LABEL_PAD: f64 = 0.08;
const HEADING_LETTER: f64 = 0.088;
const HEADING_PAD: f64 = 0.12;

/// One entry of a legend, as the page's data graphics ask for it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct EntryPlan {
    mark: Mark,
    label: String,
}

/// One field of a legend: its name and its entries.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FieldPlan {
    heading: String,
    entries: Vec<EntryPlan>,
}

// ---- the layout ---------------------------------------------------------------------------------------------------------------

/// What one field of a legend needs: the width its heading needs, and the width and height of each entry, in drawing units.
#[derive(Clone, Debug, PartialEq)]
struct Need {
    heading: f64,
    entries: Vec<(f64, f64)>,
}

/// Where the parts of one field go.
#[derive(Clone, Debug, PartialEq)]
struct Placed {
    container: Box4,
    inner: Box4,
    entries: Vec<Box4>,
}

/// Where every part of a legend goes.
#[derive(Clone, Debug, PartialEq)]
struct Laid {
    outer: Box4,
    fields: Vec<Placed>,
}

// ---- making the parts ---------------------------------------------------------------------------------------------------------

/// A part dropped: its `ID` and its size in drawing units.
#[derive(Clone, Copy, Debug)]
struct Part {
    id: u32,
    size: (f64, f64),
}

/// The parts of one field.
struct FieldParts {
    container: Part,
    inner: Part,
    entries: Vec<Part>,
}

/// The parts of a legend, in the order they were dropped (the order they are drawn in).
struct Parts {
    outer: Part,
    fields: Vec<FieldParts>,
}

/// What one field of a legend made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeField {
    pub heading: String,
    pub container: u32,
    pub list: u32,
    pub entries: Vec<u32>,
}

/// What Insert Legend made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// The outer list.
    pub legend: u32,
    pub fields: Vec<MadeField>,
    /// The highest `ID` on the page after.
    pub highest: u32,
}

impl Parts {
    /// Every shape the legend is made of.
    fn ids(&self) -> Vec<u32> {
        let mut ids = vec![self.outer.id];
        for field in &self.fields {
            ids.push(field.container.id);
            ids.push(field.inner.id);
            ids.extend(field.entries.iter().map(|e| e.id));
        }
        ids
    }
}

// ---- what the page shows ------------------------------------------------------------------------------------------------------

/// A text with its control characters made spaces and cut to [`MAX_LABEL_CHARS`] characters.
fn clean(text: &str) -> String {
    text.trim().chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_LABEL_CHARS).collect()
}

/// What an item's field is called in a heading: the label in braces, or the expression as it is.
fn heading_of(field: &str) -> String {
    clean(braced(field).unwrap_or(field))
}

/// What a colour assignment is for, in words: its value, or its range.
fn matches_label(matches: &Matches) -> String {
    match matches {
        Matches::Value(value) => clean(value),
        Matches::Range { from, to } => clean(&format!("{} to {}", from.trim(), to.trim())),
    }
}

/// The words of an operand, empty when it has none.
fn operand_words(operand: Option<&Operand>) -> String {
    operand.map(|o| o.text.trim().to_owned()).unwrap_or_default()
}

/// What a rule of an icon set says, in words: its operator and its operands (`greater than 50`, `between 10 and 20`).
fn rule_label(rule: &Rule) -> String {
    let word = rule.operator.caption();
    let (first, second) = (operand_words(rule.first.as_ref()), operand_words(rule.second.as_ref()));
    let said = match (rule.operator.operands(), first.is_empty(), second.is_empty()) {
        (2, false, false) => format!("{word} {first} and {second}"),
        (1 | 2, false, _) => format!("{word} {first}"),
        _ => word.to_owned(),
    };
    clean(&said)
}

/// The entries one item gives (DiaCraft's own until the reference's entries are read).
fn entries_of(item: &Item) -> Vec<EntryPlan> {
    match item.kind {
        ItemType::ColorByValue => item
            .assignments
            .iter()
            .enumerate()
            .map(|(k, a)| EntryPlan { mark: Mark::Swatch(swatch_word(a, k)), label: matches_label(&a.matches) })
            .collect(),
        ItemType::IconSet => {
            item.rules.iter().filter(|rule| rule.is_used()).map(|rule| EntryPlan { mark: Mark::Icon, label: rule_label(rule) }).collect()
        }
        ItemType::Text => {
            let said = if item.style.trim().is_empty() { "Text" } else { item.style.as_str() };
            vec![EntryPlan { mark: Mark::Text, label: clean(said) }]
        }
        ItemType::DataBar => vec![EntryPlan { mark: Mark::Bar, label: BAR_SAMPLE.to_owned() }],
    }
}

fn too_many(what: &str, found: usize, most: usize) -> Problem {
    Problem::failed(format!(
        "the legend would hold {found} {what}, more than the {most} that one legend holds: show fewer fields on the page or choose fewer colours and rules"
    ))
}

/// The fields the data graphics of the page show, in the order they first appear in the definitions in use, each with its entries.
fn plan_of(doc: &Document, page: u32) -> Result<Vec<FieldPlan>, Problem> {
    let hosts = definition::hosts_on(doc, page, None)?;
    let mut used: HashSet<String> = HashSet::new();
    let mut wanted: Vec<FieldPlan> = Vec::new();
    let mut entries = 0_usize;
    for host in &hosts {
        if host.definition.is_empty() || !used.insert(host.definition.to_lowercase()) {
            continue;
        }
        let Some(held) = definition::find(doc, &host.definition) else { continue };
        // The Color by Value items come first, then the others in the order of the list: the reference shows a field of a Color by Value item (Status) before the field of the icon set and the bar made after it.
        let mut items: Vec<&Item> = held.items.iter().collect();
        items.sort_by_key(|item| item.kind != ItemType::ColorByValue);
        for item in items {
            let heading = heading_of(&item.field);
            if heading.is_empty() {
                continue;
            }
            let at = match wanted.iter().position(|f| f.heading.to_lowercase() == heading.to_lowercase()) {
                Some(at) => at,
                None => {
                    if wanted.len() >= MAX_FIELDS {
                        return Err(too_many("field containers", wanted.len() + 1, MAX_FIELDS));
                    }
                    wanted.push(FieldPlan { heading, entries: Vec::new() });
                    wanted.len() - 1
                }
            };
            let more = entries_of(item);
            entries = entries.saturating_add(more.len());
            if entries > MAX_ENTRIES {
                return Err(too_many("entries", entries, MAX_ENTRIES));
            }
            if let Some(field) = wanted.get_mut(at) {
                field.entries.extend(more);
            }
        }
    }
    Ok(wanted)
}

/// The size in drawing units of the room a field's container needs: its width and its height.
fn natural_of(need: &Need, k: f64) -> (f64, f64) {
    let (margin, band, spacing) = (MARGIN * k, BAND * k, SPACING * k);
    let widest = need.entries.iter().map(|e| e.0).fold(0.0_f64, f64::max);
    let gaps = f64::from(u32::try_from(need.entries.len().saturating_sub(1)).unwrap_or(u32::MAX));
    let stacked = need.entries.iter().map(|e| e.1).sum::<f64>() + spacing * gaps;
    let list_width = widest.max(need.heading - 2.0 * margin).max(MIN_LIST * k);
    let list_height = if need.entries.is_empty() { EMPTY_LIST * k } else { stacked };
    (list_width + 2.0 * margin, band + 2.0 * margin + list_height)
}

/// The boxes of a legend whose top left corner is (`left`, `top`) on a page of `k` drawing units to the paper inch.
fn lay_out(direction: Direction, needs: &[Need], (left, top): (f64, f64), k: f64) -> Laid {
    let (margin, band, spacing) = (MARGIN * k, BAND * k, SPACING * k);
    let natural: Vec<(f64, f64)> = needs.iter().map(|need| natural_of(need, k)).collect();
    let widest = natural.iter().map(|n| n.0).fold(0.0_f64, f64::max);
    let tallest = natural.iter().map(|n| n.1).fold(0.0_f64, f64::max);
    // The outer list's own heading, its title, is a band at its top; the containers lie under it.
    let (mut x, mut y) = (left, top - band);
    let mut placed = Vec::with_capacity(needs.len());
    for (need, (w, h)) in needs.iter().zip(&natural) {
        let (width, height) = match direction {
            Direction::Horizontal => (*w, tallest),
            Direction::Vertical => (widest, *h),
        };
        let container = Box4 { left: x, bottom: y - height, width, height };
        match direction {
            Direction::Horizontal => x += width,
            Direction::Vertical => y -= height,
        }
        let inner = Box4 {
            left: container.left + margin,
            bottom: container.bottom + margin,
            width: (width - 2.0 * margin).max(0.0),
            height: (height - band - 2.0 * margin).max(0.0),
        };
        let mut at = inner.top();
        let entries = need
            .entries
            .iter()
            .map(|(_, high)| {
                let entry = Box4 { left: inner.left, bottom: at - high, width: inner.width, height: *high };
                at -= high + spacing;
                entry
            })
            .collect();
        placed.push(Placed { container, inner, entries });
    }
    let outer = match direction {
        Direction::Horizontal => Box4 { left, bottom: top - band - tallest, width: x - left, height: tallest + band },
        Direction::Vertical => Box4 { left, bottom: y, width: widest, height: top - y },
    };
    Laid { outer, fields: placed }
}

/// The number of characters of a text, as a number.
fn letters(text: &str) -> f64 {
    f64::from(u32::try_from(text.chars().count()).unwrap_or(u32::MAX))
}

/// The width an entry needs for its words: the stencil's own when that is more.
fn entry_width(entry: &EntryPlan, natural: f64, k: f64) -> f64 {
    let words = letters(&entry.label) * LABEL_LETTER * k + LABEL_PAD * k;
    let whole = if entry.mark == Mark::Text { words } else { words / (1.0 - MARK_SHARE) };
    natural.max(whole)
}

/// The width a heading needs.
fn heading_width(heading: &str, k: f64) -> f64 {
    letters(heading) * HEADING_LETTER * k + HEADING_PAD * k
}

/// Where the legend goes: its top left corner, to the right of everything the page holds and as high as that, in drawing units.
fn anchor_of(doc: &Document, page: u32, k: f64) -> (f64, f64) {
    let Some(held) = doc.page(page) else { return (0.0, 0.0) };
    let reader = Reader::new(doc);
    let (mut right, mut top) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut reach = |at: &ShapeRef| {
        for (x, y) in reader.corners(at) {
            if x.is_finite() {
                right = right.max(x);
            }
            if y.is_finite() {
                top = top.max(y);
            }
        }
    };
    for (n, shape) in held.shapes.iter().enumerate().take(LOOK_AT) {
        let Ok(n) = u32::try_from(n) else { break };
        let at = ShapeRef::top(Owner::Page(page), n);
        reach(&at);
        // The members of a shape that shows a data graphic stand outside its box.
        for m in (0..shape.children.len()).take(LOOK_INTO) {
            if let Ok(m) = u32::try_from(m) {
                reach(&at.child(m));
            }
        }
    }
    if right.is_finite() && top.is_finite() { (right + SIDE_GAP * k, top) } else { (0.0, 0.0) }
}

fn gone() -> Problem {
    Problem::failed("a part of the legend went away")
}

/// Drops the part `master` of the legend stencil on the page; it stands where the layout puts it afterwards.
fn drop_part(doc: &mut Document, page: u32, master: &str, above: u32) -> Result<Part, Problem> {
    let spec = crate::stencil::find_master(master)
        .filter(|m| m.id == master)
        .ok_or_else(|| Problem::failed(format!("the legend part `{master}` is not built")))?;
    let info = drop_shape_from(doc, page, spec, (0.0, 0.0), above, Follow::Page, None)?;
    let frame = shape_frame(doc, page, info.id).ok_or_else(gone)?;
    Ok(Part { id: info.id, size: (frame.width, frame.height) })
}

/// Drops every part of the legend: the outer list, then for each field its container, its inner list and its entries, so that the later ones are drawn over the earlier.
fn drop_parts(doc: &mut Document, page: u32, wanted: &[FieldPlan], above: u32) -> Result<Parts, Problem> {
    let outer = drop_part(doc, page, OUTER_LIST, above)?;
    let mut fields = Vec::with_capacity(wanted.len());
    for field in wanted {
        let container = drop_part(doc, page, FIELD_CONTAINER, above)?;
        let inner = drop_part(doc, page, INNER_LIST, above)?;
        let mut entries = Vec::with_capacity(field.entries.len());
        for entry in &field.entries {
            entries.push(drop_part(doc, page, entry.mark.master(), above)?);
        }
        fields.push(FieldParts { container, inner, entries });
    }
    Ok(Parts { outer, fields })
}

/// What each field needs, from the sizes the parts were dropped at.
fn needs_of(wanted: &[FieldPlan], parts: &Parts, k: f64) -> Vec<Need> {
    wanted
        .iter()
        .zip(&parts.fields)
        .map(|(field, held)| Need {
            heading: heading_width(&field.heading, k),
            entries: field.entries.iter().zip(&held.entries).map(|(entry, part)| (entry_width(entry, part.size.0, k), part.size.1)).collect(),
        })
        .collect()
}

/// Gives the shape `id` its box.
fn place(doc: &mut Document, page: u32, id: u32, to: Box4) -> Result<(), Problem> {
    crate::draw::shapes::resize_cells(doc, page, id, to.left, to.bottom, to.width, to.height)?;
    Ok(())
}

/// Puts every part in its box, and works the page's formulas out once.
fn write_boxes(doc: &mut Document, page: u32, parts: &Parts, laid: &Laid) -> Result<(), Problem> {
    let before = doc.clone();
    place(doc, page, parts.outer.id, laid.outer)?;
    for (held, at) in parts.fields.iter().zip(&laid.fields) {
        place(doc, page, held.container.id, at.container)?;
        place(doc, page, held.inner.id, at.inner)?;
        for (part, to) in held.entries.iter().zip(&at.entries) {
            place(doc, page, part.id, *to)?;
        }
    }
    settle(doc, &before, page, &parts.ids(), &[])
}

// ---- the words and the colours ------------------------------------------------------------------------------------------------

/// A text cell the way a file holds one: the string as the formula, and the text as the value.
fn text_cell(text: &str) -> Cell {
    Cell::with_formula(&format!("\"{}\"", text.replace('"', "\"\"")), Some(Value::from_text(text))).with_unit("STR")
}

/// A length cell in drawing units.
fn length_cell(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

fn set_cell(doc: &mut Document, page: u32, path: &[u32], addr: &CellAddr, cell: Cell) -> Result<(), Problem> {
    let shape = shape_mut(doc, page, path).ok_or_else(gone)?;
    shape.counted_sheet().set_cell(addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

fn user_row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn find(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    page_index::find_shape(doc, page, id).ok_or_else(gone)
}

/// The member of the part at `at` that holds its words: the last.
fn words_of(doc: &Document, at: &ShapeRef) -> Result<ShapeRef, Problem> {
    let held = doc.shape(at).map_or(0, |s| s.children.len());
    let last = u32::try_from(held.saturating_sub(1)).map_err(|_| gone())?;
    Ok(at.child(last))
}

/// Writes `User.msvDGLegendText` of a part and says which member shows it and what it is to show.
fn write_label(doc: &mut Document, page: u32, part: Part, text: &str) -> Result<(ShapeRef, String), Problem> {
    let at = find(doc, page, part.id)?;
    set_cell(doc, page, &at.path, &user_row(LABEL_ROW), text_cell(text))?;
    Ok((words_of(doc, &at)?, text.to_owned()))
}

/// The heading of a container is a band of its own height at its top, whatever the container's: its height is a number and its place a formula of the container's height.
fn fix_heading(doc: &mut Document, page: u32, container: Part, height: f64, k: f64) -> Result<(), Problem> {
    let band = BAND * k;
    let at = find(doc, page, container.id)?;
    let words = words_of(doc, &at)?;
    set_cell(doc, page, &words.path, &CellAddr::direct("Height"), length_cell(band))?;
    let place = Cell::with_formula(
        &format!("Sheet.{}!Height-{}", container.id, number_text(band / 2.0)),
        Some(Value::from_text(&number_text(height - band / 2.0))),
    )
    .with_unit("IN");
    set_cell(doc, page, &words.path, &CellAddr::direct("PinY"), place)
}

/// Gives the swatch of a colour entry the colour of its assignment: the swatch is the first member.
fn paint_swatch(doc: &mut Document, page: u32, part: Part, fill: &str) -> Result<(), Problem> {
    let Some(cell) = paint_cell(doc, page, fill) else { return Ok(()) };
    let at = find(doc, page, part.id)?;
    set_cell(doc, page, &at.child(0).path, &CellAddr::direct("FillForegnd"), cell)
}

/// Writes the words of one field's container and entries, and the colours of its swatches. → each member that shows words, with them.
fn write_field(
    doc: &mut Document,
    page: u32,
    wanted: &FieldPlan,
    held: &FieldParts,
    placed: &Placed,
    k: f64,
) -> Result<Vec<(ShapeRef, String)>, Problem> {
    let mut shown = vec![write_label(doc, page, held.container, &wanted.heading)?];
    fix_heading(doc, page, held.container, placed.container.height, k)?;
    for (entry, part) in wanted.entries.iter().zip(&held.entries) {
        shown.push(write_label(doc, page, *part, &entry.label)?);
        match &entry.mark {
            Mark::Swatch(fill) => paint_swatch(doc, page, *part, fill)?,
            Mark::Bar => {
                let at = find(doc, page, part.id)?;
                set_cell(doc, page, &at.path, &user_row(ROLE_ROW), text_cell(BAR_ROLE))?;
            }
            Mark::Icon | Mark::Text => {}
        }
    }
    Ok(shown)
}

/// What a shape's text shows: what its fields show and its characters.
fn shown_of(shape: &Shape) -> String {
    let Some(text) = shape.text.as_ref() else { return String::new() };
    text.parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

/// Makes the members that hold words show them: the fields are worked out again, and a text still not what it is to be is written as it is.
fn show_labels(doc: &mut Document, page: u32, shown: &[(ShapeRef, String)]) -> Result<(), Problem> {
    let refs: Vec<ShapeRef> = shown.iter().map(|(at, _)| at.clone()).collect();
    fields::refresh_shapes(doc, page, &refs);
    for (at, label) in shown {
        let Some(member) = doc.shape(at) else { continue };
        if shown_of(member) == *label {
            continue;
        }
        let Some(text) = member.text.clone() else { continue };
        let parts: Vec<TextPart> = text
            .parts
            .iter()
            .map(|part| match part {
                TextPart::Fld { ix, .. } => TextPart::Fld { ix: *ix, text: Arc::from(label.as_str()) },
                other => other.clone(),
            })
            .collect();
        let written = shape_mut(doc, page, &at.path).ok_or_else(gone)?;
        written.text = Some(Arc::new(Text { parts, ..(*text).clone() }));
    }
    Ok(())
}

// ---- the structure ------------------------------------------------------------------------------------------------------------

/// Makes the outer list hold the containers, each container its inner list, each inner list its entries.
fn tie_parts(doc: &mut Document, page: u32, parts: &Parts) -> Result<(), Problem> {
    let containers: Vec<u32> = parts.fields.iter().map(|f| f.container.id).collect();
    container::fill_plain_list(doc, page, parts.outer.id, &containers)?;
    for held in &parts.fields {
        container::tie_member(doc, page, held.container.id, held.inner.id)?;
        let entries: Vec<u32> = held.entries.iter().map(|e| e.id).collect();
        if !entries.is_empty() {
            container::fill_list(doc, page, held.inner.id, &entries)?;
        }
    }
    Ok(())
}

/// Insert Legend: the legend of the data graphics the page shows, laid out as `direction` says. `above` is the highest `ID` the session has given on the page, and `follow` whether the new
/// shapes follow the page's theme.
pub(crate) fn insert(doc: &mut Document, page: u32, direction: Direction, above: u32, follow: bool) -> Result<Made, Problem> {
    let wanted = plan_of(doc, page)?;
    if wanted.is_empty() {
        return Err(Problem::failed(
            "the page shows no data graphic, so there is nothing for a legend to show: give shapes a data graphic first (Data, Data Graphics, or data_graphic.apply)",
        ));
    }
    let k = units_per_inch(doc, page);
    let anchor = anchor_of(doc, page, k);
    let parts = drop_parts(doc, page, &wanted, above)?;
    let laid = lay_out(direction, &needs_of(&wanted, &parts, k), anchor, k);
    write_boxes(doc, page, &parts, &laid)?;
    let ids = parts.ids();
    let refs: Vec<ShapeRef> = ids.iter().filter_map(|id| page_index::find_shape(doc, page, *id)).collect();
    layers::join_active_at(doc, page, &refs)?;
    crate::theme::new_shapes(doc, page, &ids, follow)?;
    let outer = find(doc, page, parts.outer.id)?;
    set_cell(doc, page, &outer.path, &user_row(DIRECTION_ROW), Cell::constant(Value::from_text(direction.list_direction())))?;
    let before = doc.clone();
    let mut shown = vec![write_label(doc, page, parts.outer, TITLE)?];
    fix_heading(doc, page, parts.outer, laid.outer.height, k)?;
    for ((field, held), placed) in wanted.iter().zip(&parts.fields).zip(&laid.fields) {
        shown.extend(write_field(doc, page, field, held, placed, k)?);
    }
    // What reads a cell the words and the headings wrote (the local pin of a heading, the fields) is worked out once.
    settle(doc, &before, page, &ids, &[])?;
    show_labels(doc, page, &shown)?;
    tie_parts(doc, page, &parts)?;
    fit_page(doc, page, &[parts.outer.id])?;
    let highest = page_stats(doc, page).map_or(0, |(highest, _)| highest);
    let fields = wanted
        .iter()
        .zip(&parts.fields)
        .map(|(field, held)| MadeField {
            heading: field.heading.clone(),
            container: held.container.id,
            list: held.inner.id,
            entries: held.entries.iter().map(|e| e.id).collect(),
        })
        .collect();
    Ok(Made { legend: parts.outer.id, fields, highest })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data_graphic/legend/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/data_graphic/legend/kani_proofs.rs"]
mod kani_proofs;
