//! The Text dialog's values: the kinds `text.format` takes for the boxes the dialog added (`Position`,
//! `TabAlign`, `TabStop`, `LineSpacing`, `BulletSize`), and `text.settings`, the reading of what a shape's text holds for every box the dialog shows that
//! `shape.formatting` does not.
//!
//! **Read as the picture reads** (`look.rs`): each cell found by inheritance, the root style's for a shape that finds none. The run, the paragraph and the stops
//! read are those in force at the character `start` of the one shape named, else those of its first run, paragraph and stops.
//!
//! **Units, as the dialog shows them** (text lengths are on paper, whatever the page's scale): the indents, the text position after a bullet,
//! the tab stops and the default stop distance in paper inches; the spacing between letters, the space before and after a paragraph, an exact line
//! height, a bullet's size in points and the margins in points; the scale, the transparency, a line spacing and a bullet size as a percentage.

mod bullet_size;
mod position;
mod tab_align;
mod tab_slots;

pub use bullet_size::BulletSize;

pub use tab_slots::TabSlots;

pub use tab_align::TabAlign;

pub use position::Position;

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, Resolver, RowKey, SectionKey, ShapeRef, SheetRef, TextPart, lang};
use diacraft_sort::SharedSort as _;

use super::leaf_below;
use super::look::{Reader, eval_ctx, row_addr, text_of};
use super::runs::paragraph_rows;
use crate::draw::{Problem, shown_parts};

/// The most stops a `Tabs` row holds (`j` is at most 59).
pub const MAX_TAB_STOPS: usize = 60;
/// The range of the Character tab's Scale, in percent (Learn's 1 to 600).
pub(crate) const MIN_SCALE_PERCENT: f64 = 1.0;
pub(crate) const MAX_SCALE_PERCENT: f64 = 600.0;
/// The most the Character tab's By takes either way, in points.
pub(crate) const MAX_SPACING_POINTS: f64 = 1584.0;
/// The most a paper length of the dialog may be, in inches (an indent, a stop, a text position, a margin, a space): past any page.
pub(crate) const MAX_TEXT_INCHES: f64 = 100.0;
/// The most a percentage of a line spacing or of a bullet's size may be.
pub(crate) const MAX_SHARE_PERCENT: f64 = 1000.0;
/// The most characters a custom bullet holds (ours: the box takes a few characters).
pub const MAX_BULLET_CHARS: usize = 32;

/// The block's margin cells, in the order of [`TextSettings::margins`].
pub(crate) const MARGIN_CELLS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// One tab stop: its place from the edge of the block in paper inches, and how text sits on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabStop {
    pub position: f64,
    pub align: TabAlign,
}

/// The space between the lines of a paragraph (`SpLine`): a share of the size, or an exact height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineSpacing {
    /// Percent of the largest size on the line: 120 is the cell's -1.2.
    Percent(f64),
    /// An exact height in points: the cell's positive distance.
    Points(f64),
}

/// What a shape's text holds for the boxes of the Text dialog that `shape.formatting` does not give.
#[derive(Clone, Debug, PartialEq)]
pub struct TextSettings {
    pub id: u32,
    pub position: Position,
    /// The language tag the run is in (the drawing's when no cell gives one), empty for no language.
    pub language: String,
    /// Percent.
    pub transparency: f64,
    /// Percent.
    pub scale: f64,
    /// Points, negative for condensed.
    pub spacing: f64,
    /// Paper inches.
    pub ind_left: f64,
    pub ind_right: f64,
    pub ind_first: f64,
    /// Points.
    pub space_before: f64,
    pub space_after: f64,
    pub line: LineSpacing,
    pub bullet: u8,
    pub bullet_chars: String,
    pub bullet_size: BulletSize,
    /// Paper inches.
    pub text_position: f64,
    pub tabs: Vec<TabStop>,
    /// Paper inches.
    pub default_tab: f64,
    /// Points: left, right, top, bottom.
    pub margins: [f64; 4],
}

impl LineSpacing {
    /// The value `SpLine` holds.
    pub fn cell(self) -> f64 {
        match self {
            LineSpacing::Percent(p) => -p / 100.0,
            LineSpacing::Points(q) => q / 72.0,
        }
    }

    /// What a `SpLine` holds: below 0 a share, above 0 a height, and 0 one size's height.
    pub fn from_cell(v: f64) -> LineSpacing {
        if v > 0.0 {
            LineSpacing::Points(v * 72.0)
        } else if v < 0.0 {
            LineSpacing::Percent(-v * 100.0)
        } else {
            LineSpacing::Percent(100.0)
        }
    }

    fn check(self) -> Result<(), Problem> {
        match self {
            LineSpacing::Percent(p) if !(p.is_finite() && p > 0.0 && p <= MAX_SHARE_PERCENT) => {
                Err(Problem::bad(format!("`line_spacing` must be more than 0 and at most {MAX_SHARE_PERCENT} percent")))
            }
            LineSpacing::Points(q) if !(q.is_finite() && q > 0.0 && q <= MAX_TEXT_INCHES * 72.0) => {
                Err(Problem::bad(format!("`line_height` must be more than 0 and at most {} points", MAX_TEXT_INCHES * 72.0)))
            }
            _ => Ok(()),
        }
    }
}

/// Whether two stops are one place with one alignment.
pub(crate) fn same_stop(a: &TabStop, b: &TabStop) -> bool {
    a.align == b.align && same_place(a.position, b.position)
}

/// **The slot law**: the stops a shape holding `own` is to hold when the
/// dialog's list changed from `slots.from` to `slots.to`, all in order of place. The stops of each list are numbered from the left, slot 1, slot 2 and so on. The shape **takes `to`'s stop in each slot
/// where `to` differs from `from`, or has a stop `from` had not; loses the stop of each slot past `to`'s end that `from` had; and keeps its own stop in every other slot.** The stops are then in order of
/// their place, and a stop written takes the place of one the shape kept at that place (ours: no place holds two stops). Never more stops than the longest of the three lists.
pub(crate) fn apply_slots(own: &[TabStop], slots: &TabSlots) -> Vec<TabStop> {
    let (from, to) = (&slots.from, &slots.to);
    let mut written: Vec<TabStop> = Vec::new();
    let mut kept: Vec<TabStop> = Vec::new();
    for k in 0..own.len().max(from.len()).max(to.len()) {
        match (from.get(k), to.get(k)) {
            (old, Some(new)) if !old.is_some_and(|old| same_stop(old, new)) => written.push(*new),
            (Some(_), None) => {}
            _ => kept.extend(own.get(k).copied()),
        }
    }
    kept.retain(|stop| !written.iter().any(|new| same_place(new.position, stop.position)));
    let mut out = written;
    out.extend(kept);
    out.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
    // A file's row may hold two stops at one place: the first stays.
    out.dedup_by(|later, earlier| same_place(earlier.position, later.position));
    out
}

/// Checks a number of the dialog against its range, in the words a refusal gives.
pub(crate) fn check_in(name: &str, value: Option<f64>, low: f64, high: f64, unit: &str) -> Result<(), Problem> {
    match value {
        Some(v) if !(v.is_finite() && v >= low && v <= high) => Err(Problem::bad(format!("`{name}` must be from {low} to {high} {unit}"))),
        _ => Ok(()),
    }
}

/// Checks the line spacing and the bullet's size.
pub(crate) fn check_shares(line: Option<LineSpacing>, bullet: Option<BulletSize>) -> Result<(), Problem> {
    line.map_or(Ok(()), LineSpacing::check)?;
    bullet.map_or(Ok(()), BulletSize::check)
}

/// Whether two places of stops are one place.
pub(crate) fn same_place(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

/// Checks a list of stops, `name` being the parameter that gave it: at most 60, each placed from 0 to 100 inches, no place twice. → the stops in order of their
/// place (positions rise).
pub(crate) fn sorted_stops(name: &str, stops: &[TabStop]) -> Result<Vec<TabStop>, Problem> {
    if stops.len() > MAX_TAB_STOPS {
        return Err(Problem::bad(format!("`{name}` holds at most {MAX_TAB_STOPS} stops, not {}", stops.len())));
    }
    let mut out = stops.to_vec();
    for stop in &out {
        if !(stop.position.is_finite() && (0.0..=MAX_TEXT_INCHES).contains(&stop.position)) {
            return Err(Problem::bad(format!("a stop's `position` must be from 0 to {MAX_TEXT_INCHES} inches")));
        }
    }
    out.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
    for pair in out.windows(2) {
        if let [a, b] = pair
            && same_place(a.position, b.position)
        {
            return Err(Problem::bad(format!("`{name}` names the place {} twice", a.position)));
        }
    }
    Ok(out)
}

/// The stops of the `Tabs` row `ix` of a shape, as the renderer reads them (`Position<j>` and `Alignment<j>`), in order of their place.
pub(crate) fn read_stops(r: &Reader<'_, '_>, sheet: &SheetRef, ix: u32) -> Vec<TabStop> {
    read_row_stops(r, sheet, ix).0
}

/// [`read_stops`], and whether the row names more stops than are read (a file's may): writing such a row again would drop the others.
pub(crate) fn read_row_stops(r: &Reader<'_, '_>, sheet: &SheetRef, ix: u32) -> (Vec<TabStop>, bool) {
    let key = SectionKey::new("Tabs", None);
    let Some(rows) = r.res.effective_rows(sheet, &key) else { return (Vec::new(), false) };
    let Some(row) = rows.iter().find(|row| row.key == RowKey::Ix(ix)) else { return (Vec::new(), false) };
    let mut out = Vec::new();
    let mut more = false;
    for (name, _) in &row.cells {
        let Some(j) = name.as_str().strip_prefix("Position") else { continue };
        if j.is_empty() || !j.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        if out.len() >= MAX_TAB_STOPS {
            more = true;
            continue;
        }
        let position = r.num(sheet, &row_addr("Tabs", ix, name.as_str()), 0.0);
        let align = TabAlign::from_cell(r.num(sheet, &row_addr("Tabs", ix, &format!("Alignment{j}")), 0.0));
        out.push(TabStop { position, align });
    }
    out.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
    (out, more)
}

/// The `Tabs` rows a text's markers name, each once, or row 0 when it names none.
pub(crate) fn tab_rows(parts: &[TextPart]) -> Vec<u32> {
    let mut seen: HashSet<u32> = HashSet::new();
    let mut rows: Vec<u32> =
        parts.iter().filter_map(|p| if let TextPart::Tp(ix) = p { Some(*ix) } else { None }).filter(|ix| seen.insert(*ix)).collect();
    if rows.is_empty() {
        rows.push(0);
    }
    rows
}

/// The `Character`, `Paragraph` and `Tabs` rows of the character `at` of a text (counted as `text.format` counts them: fields are not counted), or
/// of its first character; a place past the end takes the last markers. The `Paragraph` row is the one that sets its paragraph ([`paragraph_rows`]).
fn rows_at(parts: &[TextPart], at: usize) -> (u32, u32, u32) {
    let pp = paragraph_rows(parts, at, at, 1).first().copied().unwrap_or(0);
    let (mut cp, mut tp) = (0_u32, 0_u32);
    let mut seen = 0_usize;
    for part in parts {
        match part {
            TextPart::Cp(ix) => cp = *ix,
            TextPart::Tp(ix) => tp = *ix,
            TextPart::Chars(s) => {
                let n = s.chars().count();
                if at < seen.saturating_add(n) {
                    return (cp, pp, tp);
                }
                seen = seen.saturating_add(n);
            }
            _ => {}
        }
    }
    (cp, pp, tp)
}

/// What the shapes `ids` of a page hold for the Text dialog, in the order named. **For a group, every box but the tab stops is its first member with no members of its own**;
/// **the tab stops (`tabs`) are the group's own**: those of its own
/// text at the character `at`, or at its first, none when it holds no `Tabs` row. The other boxes of the dialog are not yet measured on a group.
/// With `at`, the run, paragraph and stops in force at that character of each shape's text; else its first ones.
pub fn text_settings(doc: &Document, page: u32, ids: &[u32], at: Option<usize>) -> Result<Vec<TextSettings>, Problem> {
    let mut ctx = eval_ctx();
    let reader = Reader::new(doc, &mut ctx);
    let named = crate::draw::Named::of(doc, page, ids.iter().copied())?;
    let language = lang::reading_language(doc);
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let top = named.require(*id)?;
        let shape = leaf_below(doc, top.clone());
        let mut settings = settings_of(&reader, doc, &shape, *id, at, &language);
        if shape != top {
            settings.tabs = own_tabs(&reader, doc, &top, at).0;
        }
        out.push(settings);
    }
    Ok(out)
}

/// The stops the shape at `at` holds in its own sheet, in the `Tabs` row in force at the character `start` of its own text (else at its first), and whether the row names more stops
/// than are read: a shape's own, though it be a group.
pub(crate) fn own_tabs(r: &Reader<'_, '_>, doc: &Document, at: &ShapeRef, start: Option<usize>) -> (Vec<TabStop>, bool) {
    let (_, _, tabs) = rows_of(r, doc, at, start);
    read_row_stops(r, &SheetRef::Shape(at.clone()), tabs)
}

/// The `Character`, `Paragraph` and `Tabs` rows in force at the character `start` of the text of the shape at `at`, else at its first.
fn rows_of(r: &Reader<'_, '_>, doc: &Document, at: &ShapeRef, start: Option<usize>) -> (u32, u32, u32) {
    match start {
        Some(start) => rows_at(&shown_parts(doc, at), start),
        None => {
            let text = text_of(&r.res, at);
            rows_at(text.as_deref().map(|t| t.parts.as_slice()).unwrap_or(&[]), 0)
        }
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the bullet number is clamped to 0 to 255")]
fn settings_of(r: &Reader<'_, '_>, doc: &Document, at: &ShapeRef, id: u32, start: Option<usize>, language: &lang::Tag) -> TextSettings {
    let sheet = SheetRef::Shape(at.clone());
    let (run, para, tabs) = rows_of(r, doc, at, start);
    let ch = |name: &str, default: f64| r.num(&sheet, &row_addr("Character", run, name), default);
    let pa = |name: &str, default: f64| r.num(&sheet, &row_addr("Paragraph", para, name), default);
    let direct = |name: &str, default: f64| r.num(&sheet, &CellAddr::direct(name), default);
    let saved = lang::saved_value(&Resolver::new(doc), &sheet, &row_addr("Character", run, "LangID"));
    let bullet_chars = r.text_of(&sheet, &row_addr("Paragraph", para, "BulletStr"));
    TextSettings {
        id,
        position: Position::from_cell(ch("Pos", 0.0)),
        language: lang::shaping_tag(saved, language),
        transparency: ch("ColorTrans", 0.0) * 100.0,
        scale: ch("FontScale", 1.0) * 100.0,
        spacing: ch("Letterspace", 0.0) * 72.0,
        ind_left: pa("IndLeft", 0.0),
        ind_right: pa("IndRight", 0.0),
        ind_first: pa("IndFirst", 0.0),
        space_before: pa("SpBefore", 0.0) * 72.0,
        space_after: pa("SpAfter", 0.0) * 72.0,
        line: LineSpacing::from_cell(pa("SpLine", -1.2)),
        bullet: pa("Bullet", 0.0).clamp(0.0, 255.0).round() as u8,
        bullet_chars,
        bullet_size: BulletSize::from_cell(pa("BulletFontSize", -1.0)),
        text_position: pa("TextPosAfterBullet", 0.0),
        tabs: read_stops(r, &sheet, tabs),
        default_tab: direct("DefaultTabStop", 0.5),
        margins: MARGIN_CELLS.map(|name| direct(name, 0.0) * 72.0),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/formatting/settings/tests.rs"]
mod tests;
