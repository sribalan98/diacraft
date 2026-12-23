//! A shape's text as the paragraphs and runs the file will hold: each paragraph of the model with its `Paragraph` row and the `Character` row of each
//! run, the rows as the attributes of automatic styles, and the plan that sets the file's paragraphs beside the model's
//! (retext).
//!
//! Which row holds where is. A run is a stretch of one paragraph under one `Character` row, and a row no cell of which
//! the writer writes is a run with no style. A row's cells become `style:text-properties` or `style:paragraph-properties` attributes (
//! inverted; a cell this does not map is refused in words), and a face is named by the `style:font-face` that declares it (the number 0 is the
//! document's own face). The cells of a bullet make the paragraph an item of a `text:list` with an automatic list style ([`ListSpec`]), and
//! [`plan`] sets the paragraphs beside each other in linear time.
mod paragraph_views;
mod plan_steps;
mod props;
mod row_parts;
mod rows;
mod view;

use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::Arc;

use diacraft_doc::{Row, Sheet, Text, TextPart};
use diacraft_fonts::script::FontSlot;

use crate::read::values::names::Ns;
use crate::write::styling::stylemap::{CellVal, Op, Val};
pub(crate) use props::Props;
pub(crate) use rows::Rows;
pub(crate) use view::View;

/// The most paragraphs a retext holds: the views of the two texts are a record for each, and the text may be as long as [`super::text::MOST_EDITED_TEXT`].
pub(crate) const MOST_PARAGRAPHS: usize = 2_000_000;

/// The words of a refusal of a text with more paragraphs than [`MOST_PARAGRAPHS`].
pub(crate) const WORDS_PARAGRAPHS: &str = "a text of more than 2,000,000 paragraphs (a retext of it is not written)";

const WORDS_FIELD: &str = "a text with a tab stop marker or an element of another format the model keeps among its parts";
const WORDS_RUN_CELL: &str = "a run's cell that has no attribute of a text style here (the specification maps Size, Style, DblUnderline, Strikethru, DoubleStrikethrough, Overline, Case, Pos, Color, Letterspace, FontScale, the three fonts and LangID)";
const WORDS_PARAGRAPH_CELL: &str = "a paragraph's cell that has no attribute of a paragraph style here (the specification maps HorzAlign, Flags, IndLeft, IndRight, IndFirst, SpBefore, SpAfter, SpLine and a list's bullet)";

const WORDS_FONT_PLACE: &str =
    "a run's font that is a number of the document's table of faces other than 0 (a file holds no such table: a font is a family)";

const WORDS_BULLET_FONT_PLACE: &str =
    "a bullet's font that is a number of the document's table of faces other than 0 (a file holds no such table: a font is a family)";

const WORDS_VALUE: &str = "a run's or a paragraph's cell with a value its attribute cannot hold";
const WORDS_FORMULA: &str = crate::write::save::refusal_place::RUN_FORMULA;

/// The bullet characters of `Bullet` 1 to 7 (the reader's table).
const BULLETS: [char; 7] = ['\u{2022}', '\u{25C6}', '\u{25AA}', '\u{25A1}', '\u{2756}', '\u{27A2}', '\u{2713}'];

/// **The least font size the writer writes**, in inches: a tenth of a point. ODF 1.4 takes a positive font size only (1.0 and 1.1 took any length), so a size of 0, which a file of an earlier version
/// may hold, is written as this, and the 0 rides in DiaCraft's data. Text of either size is too small to see.
pub(crate) const LEAST_FONT_SIZE: f64 = 0.1 / 72.0;

/// The most bits of a hash the plan's index of buckets is made from: 4,194,304 buckets, 32 MB.
const MOST_BUCKET_BITS: u32 = 22;

/// The attributes one group of cells of a row comes to: **a group is the cells that feed one set of attributes** (`Size`; `Style`'s bits but the
/// underline's; `Style` bit 4 with `DblUnderline`; `Strikethru` with `DoubleStrikethrough`; `Overline`; `Case`; `Pos`; `Color`; `Letterspace`; `FontScale`; each of the
/// three faces; and for a paragraph each cell on its own). Two rows whose group has the same `sig` write the same attributes of it, and a style keeps the values of the
/// attributes of the group as the file has them while it is so.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Part {
    /// The group (see [`owned`]).
    pub id: &'static str,
    /// The cells of the group, as the value each has (a number of the underline's `Style`: its bit 4 alone, and for the rest of `Style` its other bits).
    pub sig: String,
    pub ops: Vec<Op>,
    /// The faces the group names: the local name of the attribute and the family.
    pub faces: Vec<(&'static str, String)>,
}

/// The cells of a list's row that its automatic list style holds: the bullet, its face and size, and the label's margin and indent. The writer makes a
/// list style of one level from them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ListSpec {
    /// The bullet character: the table's for `Bullet` 1 to 7, or `BulletStr`.
    pub bullet: String,
    /// `BulletFont`: a family.
    pub font: Option<String>,
    /// `BulletFontSize`, in inches.
    pub size: Option<f64>,
    /// `IndLeft` and `IndFirst`, in inches.
    pub ind_left: Option<f64>,
    pub ind_first: Option<f64>,
}

/// One stretch of a paragraph under one row, in characters: `start..end`.
#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub start: usize,
    pub end: usize,
    pub props: Option<Arc<Props>>,
}

/// What is to be done with the paragraphs of the file to make them the model's: `old` and `new` are places in the lists the plan was made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// The file's paragraph is the model's: its bytes stay.
    Keep { old: usize, new: usize },
    /// The file's paragraph becomes the model's.
    Edit { old: usize, new: usize },
    /// The model has a paragraph the file lacks.
    Insert { new: usize },
    /// The file has a paragraph the model lacks.
    Remove { old: usize },
}

/// The attributes of each group of a row, by the group's name ([`written_groups`]): the qualified name of each and its value.
pub(crate) type WrittenGroups = Vec<(&'static str, Vec<(String, String)>)>;

/// The key of a row and its cells by name, as [`row_cells`] gives them.
type RowCells<'a> = (String, Vec<(&'a str, CellVal)>);

/// The attributes a group of cells owns, and so takes out of a style when the group is written again and writes none of them, or is gone from the row (the
/// "regenerate": `style:line-spacing` and `style:line-height-at-least` go with `fo:line-height`, and the face's `fo:font-family` with its `style:font-name`).
pub(crate) fn owned(id: &str) -> &'static [(Ns, &'static str)] {
    match id {
        "Size" => &[(Ns::Fo, "font-size")],
        "Style" => &[
            (Ns::Fo, "font-weight"),
            (Ns::Fo, "font-style"),
            (Ns::Fo, "font-variant"),
            (Ns::Style, "font-weight-complex"),
            (Ns::Style, "font-style-complex"),
        ],
        // The colours and widths of the three lines have no cell and are kept while their cells are unchanged, so a group written again takes them out too.
        "Underline" => &[
            (Ns::Style, "text-underline-style"),
            (Ns::Style, "text-underline-type"),
            (Ns::Style, "text-underline-color"),
            (Ns::Style, "text-underline-width"),
        ],
        "Strike" => &[
            (Ns::Style, "text-line-through-style"),
            (Ns::Style, "text-line-through-type"),
            (Ns::Style, "text-line-through-color"),
            (Ns::Style, "text-line-through-width"),
        ],
        "Overline" => &[(Ns::Style, "text-overline-style"), (Ns::Style, "text-overline-color"), (Ns::Style, "text-overline-width")],
        "Case" => &[(Ns::Fo, "text-transform")],
        "Pos" => &[(Ns::Style, "text-position")],
        "Color" => &[(Ns::Fo, "color")],
        "Letterspace" => &[(Ns::Fo, "letter-spacing")],
        "FontScale" => &[(Ns::Style, "text-scale")],
        "LangLatin" => &[(Ns::Fo, "language"), (Ns::Fo, "script"), (Ns::Fo, "country"), (Ns::Style, "rfc-language-tag")],
        "LangAsian" => {
            &[(Ns::Style, "language-asian"), (Ns::Style, "script-asian"), (Ns::Style, "country-asian"), (Ns::Style, "rfc-language-tag-asian")]
        }
        "LangComplex" => {
            &[(Ns::Style, "language-complex"), (Ns::Style, "script-complex"), (Ns::Style, "country-complex"), (Ns::Style, "rfc-language-tag-complex")]
        }
        "Font" => &[(Ns::Style, "font-name"), (Ns::Fo, "font-family")],
        "AsianFont" => &[(Ns::Style, "font-name-asian"), (Ns::Style, "font-family-asian")],
        "ComplexScriptFont" => &[(Ns::Style, "font-name-complex"), (Ns::Style, "font-family-complex")],
        "HorzAlign" => &[(Ns::Fo, "text-align"), (Ns::Fo, "text-align-last")],
        "Flags" => &[(Ns::Style, "writing-mode")],
        "IndLeft" => &[(Ns::Fo, "margin-left")],
        "IndRight" => &[(Ns::Fo, "margin-right")],
        "IndFirst" => &[(Ns::Fo, "text-indent")],
        "SpBefore" => &[(Ns::Fo, "margin-top")],
        "SpAfter" => &[(Ns::Fo, "margin-bottom")],
        "SpLine" => &[(Ns::Fo, "line-height"), (Ns::Style, "line-spacing"), (Ns::Style, "line-height-at-least")],
        _ => &[],
    }
}

/// What a style made for the row `old` must change to be the style of the row `new` (each value is regenerated by the cell it comes from, and kept
/// while its own cells are unchanged): the attributes and faces of each group of `new` that `old` has not or has with other cells, and the attributes of each group
/// of `old` that `new` has not, taken out. An attribute a changed group owns and does not write is taken out too. Everything else of the style stays as the file has it.
pub(crate) fn changes(old: &Props, new: &Props) -> (Vec<Op>, Vec<(&'static str, String)>) {
    let (mut ops, mut faces): (Vec<Op>, Vec<(&'static str, String)>) = (Vec::new(), Vec::new());
    // The properties element an attribute is on: a paragraph's group has the paragraph's (1), and a run's the text's (2).
    let element = |id: &str| if is_paragraph_group(id) { 1 } else { 2 };
    for part in &new.parts {
        if old.parts.iter().any(|p| p.id == part.id && p.sig == part.sig) {
            continue;
        }
        ops.extend(part.ops.iter().cloned());
        faces.extend(part.faces.iter().cloned());
        for &(ns, local) in owned(part.id) {
            let written = part.ops.iter().any(|o| o.ns == ns && o.local == local) || (ns == Ns::Style && part.faces.iter().any(|(l, _)| *l == local));
            if !written {
                ops.push(Op { prop: element(part.id), ns, local, val: Val::Remove });
            }
        }
    }
    for part in old.parts.iter().filter(|part| !new.parts.iter().any(|p| p.id == part.id)) {
        for &(ns, local) in owned(part.id) {
            ops.push(Op { prop: element(part.id), ns, local, val: Val::Remove });
        }
    }
    (ops, faces)
}

/// What the cells of a `Character` row write, by group: the attributes of each group as the standard's own qualified names (`fo:font-size`) with their values, in the form the writer says them,
/// and a face (the writer names it by a declaration of the part) as `style:font-name` and the family the cell holds. A group the row has no cell of writes none. `None` for a row whose cells the
/// writer cannot say (the reader compares what a style stated with this, and holds the statement where the two differ).
pub(crate) fn written_groups(row: &Row) -> Option<WrittenGroups> {
    let props = row_props(row, false, &|_| None).ok()??;
    let qname = |ns: Ns, local: &str| match ns {
        Ns::Fo => Some(format!("fo:{local}")),
        Ns::Style => Some(format!("style:{local}")),
        _ => None,
    };
    let mut out: WrittenGroups = Vec::new();
    for part in &props.parts {
        let mut attrs: Vec<(String, String)> = Vec::new();
        for op in &part.ops {
            if let (Val::Text(value), Some(name)) = (&op.val, qname(op.ns, op.local)) {
                attrs.push((name, value.clone()));
            }
        }
        for (local, family) in &part.faces {
            attrs.push((format!("style:{local}"), family.clone()));
        }
        out.push((part.id, attrs));
    }
    Some(out)
}

/// The groups of cells of a `Paragraph` row that write an attribute, by name: what the reader compares with what the paragraph's style stated. None for a row whose cells the writer cannot say.
pub(crate) fn groups_of_paragraph(row: &Row) -> Vec<&'static str> {
    let Ok(Some(props)) = row_props(row, true, &|_| None) else { return Vec::new() };
    props.parts.iter().filter(|part| !part.ops.is_empty()).map(|part| part.id).collect()
}

/// Whether a group is a paragraph row's (its attributes are on `style:paragraph-properties`).
fn is_paragraph_group(id: &str) -> bool {
    matches!(id, "HorzAlign" | "Flags" | "IndLeft" | "IndRight" | "IndFirst" | "SpBefore" | "SpAfter" | "SpLine")
}

fn key_of(p: &Option<Arc<Props>>) -> &str {
    p.as_deref().map_or("", |p| p.key.as_str())
}

/// The number a script type is told apart by in a table.
pub(crate) fn slot_number(slot: FontSlot) -> u8 {
    match slot {
        FontSlot::Latin => 0,
        FontSlot::Asian => 1,
        FontSlot::Complex => 2,
    }
}

/// The font size written for a `Size` of `inches` (not negative): itself, or [`LEAST_FONT_SIZE`] for 0.
pub(crate) fn written_size(inches: f64) -> f64 {
    if inches > 0.0 { inches } else { LEAST_FONT_SIZE }
}

/// Whether `section` is a `Character` section with a row whose `Size` is 0, which the writer writes as [`LEAST_FONT_SIZE`].
pub(crate) fn zero_size_in(section: &diacraft_doc::Section) -> bool {
    section.name.as_str() == "Character"
        && section
            .rows
            .iter()
            .any(|row| row.cells.get("Size").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).is_some_and(|n| n == 0.0))
}

/// Whether a `Character` row of `sheet` has a `Size` of 0 ([`zero_size_in`]).
pub(crate) fn holds_zero_size(sheet: &diacraft_doc::Sheet) -> bool {
    sheet.sections.iter().any(|s| zero_size_in(s))
}

/// `Op` of one attribute of a text style (`prop` 2) or a paragraph style (`prop` 1).
fn op(prop: usize, ns: Ns, local: &'static str, val: Val) -> Op {
    Op { prop, ns, local, val }
}

fn text(prop: usize, ns: Ns, local: &'static str, value: &str) -> Op {
    op(prop, ns, local, Val::Text(value.to_owned()))
}

/// A cell's value as the writer takes it: a number or text, never a formula.
fn value(cell: &diacraft_doc::Cell) -> Result<CellVal, &'static str> {
    if matches!(cell.formula, diacraft_doc::FormulaSlot::Local(_) | diacraft_doc::FormulaSlot::Inherit) {
        return Err(WORDS_FORMULA);
    }
    CellVal::of(cell).map_err(|_| WORDS_VALUE)
}

/// A cell's value as the writer takes it, a formula's as the value it was worked out to ([`Rows::of_values`]).
fn worked_out(cell: &diacraft_doc::Cell) -> Result<CellVal, &'static str> {
    if matches!(cell.formula, diacraft_doc::FormulaSlot::Local(_) | diacraft_doc::FormulaSlot::Inherit) {
        let held = cell.value.as_ref().ok_or(WORDS_FORMULA)?;
        return Ok(CellVal { text: held.text().to_owned(), number: held.number(), unit: cell.unit.as_deref().map(str::to_owned) });
    }
    value(cell)
}

/// What the cells of one row come to for a row that no run reads, or for the faces and the checks that ask nothing of a run's language (see the module documentation).
pub(crate) fn row_props(row: &Row, paragraph: bool, palette: &dyn Fn(i64) -> Option<String>) -> Result<Option<Arc<Props>>, &'static str> {
    row_props_in(row, paragraph, palette, None)
}

/// What the cells of one row come to. `script` is the script type of the letters of the run that has the row, whose triplet its `LangID` is written into: with none, the
/// language is checked to be one the file can say and writes nothing, as for a row that no run reads (the reader's comparison of what a style stated).
pub(crate) fn row_props_in(
    row: &Row,
    paragraph: bool,
    palette: &dyn Fn(i64) -> Option<String>,
    script: Option<FontSlot>,
) -> Result<Option<Arc<Props>>, &'static str> {
    row_props_with(row, paragraph, palette, script, false)
}

/// The cells of a row as the values they are written as, in the row's order, and the key of the row they make (each cell's name, value and unit). A cell that holds a formula is
/// taken as the value it was worked out to when `formulas_as_values`, else refused.
fn row_cells(row: &Row, formulas_as_values: bool) -> Result<RowCells<'_>, &'static str> {
    let mut key = String::new();
    let mut cells: Vec<(&str, CellVal)> = Vec::new();
    for (name, cell) in &row.cells {
        let v = if formulas_as_values { worked_out(cell)? } else { value(cell)? };
        key.push_str(&format!("{}={}|{};", name.as_str(), v.text, v.unit.as_deref().unwrap_or("")));
        cells.push((name.as_str(), v));
    }
    Ok((key, cells))
}

/// [`row_props_in`], each cell that holds a formula taken as the value it was worked out to when `formulas_as_values` ([`Rows::of_values`]).
fn row_props_with(
    row: &Row,
    paragraph: bool,
    palette: &dyn Fn(i64) -> Option<String>,
    script: Option<FontSlot>,
    formulas_as_values: bool,
) -> Result<Option<Arc<Props>>, &'static str> {
    let (mut key, cells) = row_cells(row, formulas_as_values)?;
    if cells.is_empty() {
        return Ok(None);
    }
    if paragraph {
        let (parts, bullet, list) = row_parts::paragraph_parts(&cells)?;
        return Ok(Some(finish(key, parts, bullet, list)));
    }
    let mut parts: Vec<Part> = Vec::new();
    for (name, v) in &cells {
        if let Some(part) = row_parts::run_cell(name, v, palette, script, &mut key)? {
            parts.push(part);
        }
    }
    row_parts::decorations(&cells, &mut parts);
    Ok(Some(finish(key, parts, false, None)))
}

/// A row's `Props`: the attributes and faces of its groups, in the order of the groups.
fn finish(key: String, parts: Vec<Part>, bullet: bool, list: Option<ListSpec>) -> Arc<Props> {
    let ops = parts.iter().flat_map(|p| p.ops.iter().cloned()).collect();
    let faces = parts.iter().flat_map(|p| p.faces.iter().cloned()).collect();
    Arc::new(Props { key, ops, faces, bullet, list, parts })
}

/// The cells of a list's row as the bullet its list style holds: the character, the face, the size, the margin and the indent.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the bullet kind is checked whole from 1 to 7, so the table index fits")]
fn list_spec(cells: &[(&str, CellVal)]) -> Result<ListSpec, &'static str> {
    let get = |n: &str| cells.iter().find(|(name, _)| *name == n).map(|(_, v)| v);
    let number = |n: &str| -> Result<Option<f64>, &'static str> {
        match get(n) {
            Some(v) => v.number.filter(|x| x.is_finite()).map(Some).ok_or(WORDS_VALUE),
            None => Ok(None),
        }
    };
    let kind = number("Bullet")?.ok_or(WORDS_VALUE)?;
    let from_table = || -> Result<String, &'static str> {
        let at = kind.is_finite() && kind.fract() == 0.0 && (1.0..=7.0).contains(&kind);
        let found = if at { BULLETS.get(kind as usize - 1) } else { None };
        found.map(char::to_string).ok_or(WORDS_VALUE)
    };
    // A character of the file's own is `BulletStr`, with `Bullet` 1.
    let bullet = match get("BulletStr") {
        Some(v) if !v.text.is_empty() => v.text.clone(),
        _ => from_table()?,
    };
    // A face is a family; the number 0 (as the engine's rows have it), the text 0 and nothing are the document's own face, which a list style names none for.
    let font = match get("BulletFont") {
        None => None,
        Some(v) => match v.number {
            Some(0.0) => None,
            Some(_) => return Err(WORDS_BULLET_FONT_PLACE),
            None => Some(v.text.clone()).filter(|f| !f.trim().is_empty() && f.trim() != "0"),
        },
    };
    // `-1` is the cell's own default, "same size" (a share of the first character's size below 0, the cell's default, which the root of a drawing states): a list level that
    // states no size, so none is written, and a row that holds it (a VSDX file's, or one a save to VSDX completed) is written as a row that holds none. Another
    // share below 0 has no attribute of a list level here.
    let size = number("BulletFontSize")?.filter(|s| *s != -1.0);
    if size.is_some_and(|s| s < 0.0) {
        return Err(WORDS_VALUE);
    }
    Ok(ListSpec { bullet, font, size, ind_left: number("IndLeft")?, ind_first: number("IndFirst")? })
}

/// The rows of the `Character` and `Paragraph` sections of a sheet, each as the cells it holds (the `IX` is no part of it): `(is a paragraph's, cells)`. A row with
/// no cell is no row. Counted a step each.
pub(crate) fn row_keys(sheet: &Sheet, steps: &mut u64) -> std::collections::HashSet<(bool, String)> {
    let mut out = std::collections::HashSet::new();
    for section in sheet.sections.iter() {
        let paragraph = match section.name.as_str() {
            "Character" => false,
            "Paragraph" => true,
            _ => continue,
        };
        for row in section.rows.iter() {
            *steps = steps.saturating_add(1);
            if row.cells.is_empty() {
                continue;
            }
            let mut key = String::new();
            for (name, cell) in &row.cells {
                match CellVal::of(cell) {
                    Ok(v) => key.push_str(&format!("{}={}|{};", name.as_str(), v.text, v.unit.as_deref().unwrap_or(""))),
                    Err(_) => key.push_str(&format!("{}=?;", name.as_str())),
                }
            }
            out.insert((paragraph, key));
        }
    }
    out
}

/// The paragraphs of a text with the rows of each, for a model whose rows are `characters` and `paragraphs`: `Err` in words for a text the writer does not
/// write (a tab stop marker, an element of another format it keeps among its parts, an unwritable character, a carriage return, or more than the caps), `steps` counting what is walked. **A field's
/// shown text is among the paragraph's characters**.
pub(crate) fn views(
    text: Option<&Arc<Text>>,
    characters: &mut Rows<'_>,
    paragraphs: &mut Rows<'_>,
    steps: &mut u64,
) -> Result<Vec<View>, &'static str> {
    let Some(text) = text else {
        return Ok(vec![View::default()]);
    };
    paragraph_views::views(text, characters, paragraphs, steps)
}

/// The bits of a hash the buckets of a list of `places` places are made from: a bucket for about each place (the number of bits it takes to write the count), one at the
/// least and [`MOST_BUCKET_BITS`] at the most.
fn bucket_bits(places: usize) -> u32 {
    (usize::BITS - places.max(1).leading_zeros()).clamp(1, MOST_BUCKET_BITS)
}

/// The plan that makes the paragraphs `old` the paragraphs `new`, `steps` counting what it walks: each paragraph of each list once, and each look in
/// the list of the file's paragraphs by their characters. The paragraphs alike at the head and at the tail are kept; the rest, when the counts are
/// the same, pair by place; when they are not, each paragraph of the model that is like a paragraph of the file after the one matched before it is
/// kept, and the others pair by place within the gaps, the extra ones of the model put in and the extra ones of the file taken out. Whatever is kept
/// keeps its bytes.
///
/// **The file's paragraphs of the middle are found by their characters in one flat sorted list** of (a hash of the characters, the place), which is two words for each
/// paragraph and one allocation: a map of lists of places made an allocation for each paragraph, which at the 2,000,000 paragraphs a shape may hold took more than ten times
/// what a pass over the lists takes. A look is a search of the one bucket of the list that the top bits of the hash say (an index of where each
/// bucket starts, about one place to a bucket), and not of the whole list, which at that size is no longer in the processor's cache. The hash is keyed at random for each
/// plan, so that a file cannot be made to put many texts under one; texts that share a hash are told apart by their characters, and the plan is exactly what the map gave
/// (`plan_agrees`).
pub(crate) fn plan(old: &[View], new: &[View], steps: &mut u64) -> Vec<Step> {
    plan_with(&RandomState::new(), old, new, steps)
}

/// [`plan`] with the hash the file's paragraphs are found by given, so that a hash that puts many texts in one place is tried (`plan_agrees`).
fn plan_with<S: BuildHasher>(hasher: &S, old: &[View], new: &[View], steps: &mut u64) -> Vec<Step> {
    plan_counted(hasher, old, new, steps, &mut 0)
}

/// [`plan_with`], with `looked` counting the entries of the sorted list that the looks for a paragraph's characters **go over**: a look goes over the entry it
/// stops at, and one more for each entry it passes (a place of another text with the same hash, or the place already taken). With a hash keyed at random, a look goes over
/// two entries at the most, so the count is linear in the middle; a look that did not stop at the end of its hash's entries goes over every later entry, and
/// the plan is quadratic in the paragraphs with the same result, which the steps (a step for each look) and the plan cannot show (`plan_agrees`).
fn plan_counted<S: BuildHasher>(hasher: &S, old: &[View], new: &[View], steps: &mut u64, looked: &mut u64) -> Vec<Step> {
    *steps = steps.saturating_add((old.len() + new.len()) as u64);
    let mut out: Vec<Step> = Vec::with_capacity(old.len().max(new.len()));
    if old.len() == new.len() {
        for (k, (a, b)) in old.iter().zip(new).enumerate() {
            out.push(if a.same(b) { Step::Keep { old: k, new: k } } else { Step::Edit { old: k, new: k } });
        }
        return out;
    }
    let (old_mid, new_mid, tail) = plan_steps::head_and_tail(old, new, &mut out);
    let places = plan_steps::middle_places(hasher, old, old_mid.clone());
    let (bits, starts) = plan_steps::bucket_starts(&places);
    let matched = plan_steps::matched(plan_steps::Lookup {
        hasher,
        old,
        new,
        old_mid: old_mid.clone(),
        new_mid: new_mid.clone(),
        places: &places,
        bits,
        starts: &starts,
        steps,
        looked,
    });
    let mut next_old = old_mid.start;
    let mut gap_from = new_mid.start;
    for (slot, j) in new_mid.clone().enumerate() {
        if let Some(k) = matched[slot] {
            plan_steps::flush(&mut out, next_old, k, gap_from, j);
            out.push(Step::Keep { old: k, new: j });
            next_old = k + 1;
            gap_from = j + 1;
        }
    }
    plan_steps::flush(&mut out, next_old, old_mid.end, gap_from, new_mid.end);
    for k in 0..tail {
        out.push(Step::Keep { old: old.len() - tail + k, new: new.len() - tail + k });
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/held_paragraphs.rs"]
mod held_paragraphs;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/plan_agrees.rs"]
mod plan_agrees;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/row_key_agrees.rs"]
mod row_key_agrees;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/text_stamp_agrees.rs"]
mod text_stamp_agrees;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/fixtures.rs"]
pub(crate) mod fixtures;
