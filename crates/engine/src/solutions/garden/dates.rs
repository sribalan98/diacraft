//! **The expected dates** **under each plant**: the window of the plant's data as text on its `Dates` member, written as
//! plain text on the instance. A range within a month is one line, any other two lines, broken after the dash, so that the width never depends on the font's own wrapping.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef, TextPart, Value};
use jiff::civil::Date;

use super::Cells;
use super::parts::{PageParts, Plant};
use crate::draw::settle::settle_cells;
use crate::draw::text_edit::{kept_over, master_text};
use crate::draw::{Problem, Reader, shape_mut, shown_parts_with, units_per_inch};
use crate::schedule::dates;

/// The narrowest box on paper, in points, that has dates under it, and how near it a width may be for the rounding of the last digit.
const NARROWEST_PT: f64 = 36.0;
const ROUNDING_PT: f64 = 0.01;
/// From this width on paper the text is 8 pt, below it 6 pt.
const WIDE_PT: f64 = 54.0;
const SMALL_SIZE_PT: f64 = 6.0;
const LARGE_SIZE_PT: f64 = 8.0;
/// The name of the member that holds the words.
const MEMBER: &str = "Dates";

/// What one plant's `Dates` member is to hold.
struct Words {
    at: ShapeRef,
    member: u32,
    /// The new text, when it is to change.
    text: Option<String>,
    /// Whether the member's master gives it a text, which an empty one of its own must hide.
    over_master: bool,
    /// The size in inches, when it is to change.
    size: Option<f64>,
}

/// The short form of the month of `date` in the language `lang`: its first three letters, and for French June and July four, which three would not tell apart.
pub(super) fn month(lang: usize, date: Date) -> String {
    let full = dates::month_name(lang, date);
    let keep = if dates::LANGUAGES.get(lang).is_some_and(|(name, ..)| *name == "Français") && matches!(date.month(), 6 | 7) { 4 } else { 3 };
    dates::short(full, keep)
}

/// The words of the window `from` to `to` under a plant: "May 8–11" within a month, "Apr 28–" over "May 5" across months, one day as one day. English writes the month first, the
/// other languages the day.
pub(super) fn under_plant(from: Date, to: Date, lang: usize) -> String {
    const DASH: char = '\u{2013}';
    let day_first = lang != 0;
    let one = |d: Date| if day_first { format!("{} {}", d.day(), month(lang, d)) } else { format!("{} {}", month(lang, d), d.day()) };
    if from == to {
        return one(from);
    }
    if from.year() == to.year() && from.month() == to.month() {
        return if day_first {
            format!("{}{DASH}{} {}", from.day(), to.day(), month(lang, from))
        } else {
            format!("{} {}{DASH}{}", month(lang, from), from.day(), to.day())
        };
    }
    format!("{}{DASH}\n{}", one(from), one(to))
}

/// The member of a plant that holds its dates: the one named `Dates`, by its own name or its master shape's, else a last member that is locked against typing.
fn member_of(reader: &Reader<'_>, doc: &Document, at: &ShapeRef) -> Option<(ShapeRef, u32)> {
    let group = doc.shape(at)?;
    let res = reader.resolver();
    let named = |name: &Option<Arc<str>>| name.as_deref() == Some(MEMBER);
    let mut last = None;
    for (k, child) in group.children.iter().enumerate() {
        let inner = at.child(u32::try_from(k).ok()?);
        if named(&child.name_u) || named(&child.name) {
            return Some((inner, child.id));
        }
        if let Ok(Some(step)) = res.master_step(&inner)
            && res.shape(&step.shape).is_some_and(|m| named(&m.name_u) || named(&m.name))
        {
            return Some((inner, child.id));
        }
        last = Some((inner, child.id));
    }
    last.filter(|(inner, _)| reader.number(&SheetRef::Shape(inner.clone()), "LockTextEdit") != 0.0)
}

fn size_address() -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")
}

/// Whether the characters of `parts` are exactly `text`. Borrows both, and stops at the first that differ.
fn shows(parts: &[TextPart], text: &str) -> bool {
    let mut rest = text;
    for part in parts {
        if let TextPart::Chars(chars) = part {
            let Some(after) = rest.strip_prefix(&**chars) else { return false };
            rest = after;
        }
    }
    rest.is_empty()
}

/// The words under the plant `plant`, when they are to change.
fn words_for(reader: &Reader<'_>, doc: &Document, page: u32, plant: &Plant, lang: usize, units: f64) -> Option<Words> {
    // The place of the plant is known, so no shape is looked for by its `ID`.
    let at = ShapeRef::top(Owner::Page(page), plant.index);
    let (inner, member) = member_of(reader, doc, &at)?;
    let width_pt = plant.width / units * 72.0;
    let shown = plant.spacing_inches().is_some() && width_pt >= NARROWEST_PT - ROUNDING_PT;
    let text = if shown { plant.window().map(|(from, to)| under_plant(from, to, lang)) } else { None }.unwrap_or_default();
    let mut size = None;
    if !text.is_empty() {
        let wanted = if width_pt < WIDE_PT { SMALL_SIZE_PT } else { LARGE_SIZE_PT } / 72.0;
        if (reader.addr_number(&SheetRef::Shape(inner.clone()), &size_address()) - wanted).abs() > 1e-9 {
            size = Some(wanted);
        }
    }
    let text = (!shows(&shown_parts_with(reader.resolver(), &inner), &text)).then_some(text);
    let over_master = text.is_some() && master_text(reader.resolver(), &inner).is_some();
    (text.is_some() || size.is_some()).then_some(Words { at: inner, member, text, over_master, size })
}

/// Writes the words under each plant of the page that are not as its data say.
pub(super) fn write(doc: &mut Document, page: u32, parts: &PageParts, cells: &mut Cells) -> Result<(), Problem> {
    if parts.plants.is_empty() {
        return Ok(());
    }
    let units = units_per_inch(doc, page);
    let wanted: Vec<Words> = {
        let reader = Reader::new(doc);
        parts.plants.iter().filter_map(|plant| words_for(&reader, doc, page, plant, parts.language, units)).collect()
    };
    // The texts are written together, each counted against the cells the edit may write, and worked out again in one step.
    let mut changed = Vec::new();
    for words in wanted {
        if let Some(size) = words.size.and_then(Value::from_number) {
            cells.put(words.member, size_address(), Cell::constant(size).with_unit("PT"));
        }
        let Some(text) = words.text else { continue };
        if !cells.spend(1) {
            break;
        }
        let shape = shape_mut(doc, page, &words.at.path).ok_or_else(|| Problem::failed("a plant's dates went away"))?;
        let ext = shape.text.as_ref().map(|t| t.ext.clone()).unwrap_or_default();
        let parts = if text.is_empty() { Vec::new() } else { vec![TextPart::Chars(Arc::from(text.as_str()))] };
        shape.text = kept_over(parts, ext, || words.over_master);
        changed.push((SheetRef::Shape(words.at), CellAddr::direct("TheText")));
    }
    if changed.is_empty() {
        return Ok(());
    }
    settle_cells(doc, page, changed)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/garden/dates/tests.rs"]
mod tests;
