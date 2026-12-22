//! Color by Value and the cells a data graphic writes on its shape
//! and gives back when it goes. The rules are in `docs/commands/data.md` "Data graphics on shapes".
//!
//! A value meets a unique assignment when it is the same number or text, and a range when it and both ends are numbers, ends included; the first
//! assignment met in table order wins. Before the first write of a cell of the shape, what it held is kept in a `User` row named `DiaCraftDgOld` and
//! the cell's name, and put back when the graphic goes. The shape's `User.visDGCBVFill` is a formula over its Shape Data row, so a change of data
//! recolours it by calculation alone; a colour held as the THEME of an RGB colour is written as the colour shown ([`shown`]).

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Lookup, Resolver, Row, RowKey, SectionKey, ShapeRef, SheetRef, Value};

use super::definition::{Assignment, ColoringMethod, Item, ItemType, MAX_ASSIGNMENTS, Matches};
use super::icon_rule::{self, Side};
use super::icon_set;
use super::{Problem, user_value, value_row};
use crate::draw::read::Reader;
use crate::draw::shape_mut;
use crate::draw::shapedata::Field;
use crate::formatting::{Paint, Rgb, parse_paint};
use crate::theme::pick_colour;

/// The start of the name of a `User` row that keeps what a cell held.
pub(super) const KEPT: &str = "DiaCraftDgOld";
/// The `User` row of a shape that Color by Value colours: the colour of the assignment its value meets, and the one that says which fill cell takes it.
pub(super) const FILL_ROW: &str = "visDGCBVFill";
pub(super) const OLD_COLOURS_ROW: &str = "visDGOldColors";
/// The most `Character` rows of a shape whose colour a data graphic writes.
const MAX_TEXT_ROWS: usize = 64;

/// The start of the word a swatch holds for a range row with no fill: `open:` and the row's place in its table.
const OPEN_WORD: &str = "open:";

// ---- the cells kept ----------------------------------------------------------------------------------------------------------------

/// Which kept cells a restore puts back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kept {
    /// The colours Color by Value wrote.
    Colours,
    /// Every cell the data graphic wrote on its shape.
    All,
}

/// What a colour cell holds for `paint` on `page`.
fn colour_cell(doc: &Document, page: u32, paint: Paint) -> Option<Cell> {
    match paint {
        Paint::Colour(rgb) => Some(Cell::with_formula(&rgb.formula(), Some(Value::from_text(&rgb.hex())))),
        Paint::Theme(pick) => {
            let now = pick_colour(doc, page, pick).map_or_else(|| "#000000".to_owned(), |rgb| rgb.hex());
            Some(Cell::with_formula(&pick.formula(), Some(Value::from_text(&now))))
        }
        Paint::Default => Some(Cell::with_formula("THEMEVAL()", None)),
        Paint::None => None,
    }
}

/// What a colour cell holds for the colour `fill` of an assignment on `page` (`#rrggbb` or a colour of the theme): `None` for a text that is no colour. The swatch of a legend entry holds it.
pub(super) fn paint_cell(doc: &Document, page: u32, fill: &str) -> Option<Cell> {
    if let Some(place) = fill.strip_prefix(OPEN_WORD).and_then(|place| place.parse().ok()) {
        return Some(Cell::with_formula(&open_range_formula(place), None));
    }
    if let Some((r, g, b)) = theme_of_rgb(fill) {
        return colour_cell(doc, page, Paint::Colour(shown(r, g, b)));
    }
    parse_paint(fill, "fill", true).ok().and_then(|paint| colour_cell(doc, page, paint))
}

/// The word a swatch holds for the fill of row `place` (from 0) of a table of ranges: the row's own colour, or for a row with no fill the theme's fill mixed with white by its place.
pub(super) fn swatch_word(assignment: &Assignment, place: usize) -> String {
    if assignment.fill.is_empty() && matches!(assignment.matches, Matches::Range { .. }) {
        format!("{OPEN_WORD}{place}")
    } else {
        assignment.fill.clone()
    }
}

/// The colours the rows of a table of ranges with no fill show on `page`: the drawing theme's fill colour mixed with white by 0, one third, two thirds and wholly, for the first, second, third and
/// any later row, as the shape works them out; `None` where the calculation cannot say. The swatches of Edit Item show them.
pub fn open_fills(doc: &Document, page: u32) -> [Option<Rgb>; 4] {
    let formulas: Vec<String> = (0..4).map(open_range_formula).collect();
    let found = crate::theme::evaluate_colour_formulas(doc, page, &formulas).unwrap_or_default();
    let at = |n: usize| found.get(n).copied().flatten();
    [at(0), at(1), at(2), at(3)]
}

/// The formula of the colour of a range row with no fill, the `place`th of its table, counted from 0: the drawing theme's fill colour mixed with white by 0, one third, two
/// thirds, and wholly for the fourth row and any later.
pub(super) fn open_range_formula(place: usize) -> String {
    let white = match place {
        0 => "0",
        1 => "1/3",
        2 => "2/3",
        _ => "1",
    };
    format!("BLEND(THEMEVAL(\"FillColor\"),RGB(255,255,255),{white})")
}

fn whole(n: u8) -> Cell {
    Cell::constant(Value::from_text(&n.to_string()))
}

/// The `IX` of the `Character` rows of the shape's own sheet, and 0.
fn text_rows(doc: &Document, at: &ShapeRef) -> Vec<u32> {
    let mut rows = vec![0];
    if let Some(section) = doc.shape(at).and_then(|s| s.sheet.section(&SectionKey::new("Character", None))) {
        rows.extend(section.rows.iter().filter(|r| !r.del).filter_map(|r| r.ix).filter(|ix| *ix != 0).take(MAX_TEXT_ROWS));
    }
    rows
}

/// The numbers of a colour held as the reference holds one of Color by Value's: `Theme(RGB(191, 64, 64))`.
pub(crate) fn theme_of_rgb(text: &str) -> Option<(u8, u8, u8)> {
    let lower = text.trim().to_ascii_lowercase();
    let inner = lower.strip_prefix("theme(rgb(")?.strip_suffix("))")?;
    let mut parts = inner.split(',').map(|part| part.trim().parse::<u8>().ok());
    let (r, g, b) = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some((r, g, b))
}

/// The hue, in degrees, of row `n` (counted from 1) of the colours a new Color by Value item of unique values offers: rows 1 to 8 step 45
/// degrees from 0; each round after that has as many rows as all the rounds before it and takes the middle of every gap the hues so far leave (rows 9
/// to 16: 22.5, 67.5 …; rows 17 to 32: 11.25, 33.75 …). From row 2^53 on, the place in a round rounds up to the round's end in an `f64`, and some
/// hues to 360: those are 0, the same hue.
#[expect(clippy::cast_precision_loss, reason = "a hue row is far below 2^53, and rounds above as the table says")]
fn offered_hue(n: usize) -> f64 {
    let at = n.saturating_sub(1);
    if at < 8 {
        return 45.0 * at as f64;
    }
    let (mut start, mut gap) = (8_usize, 45.0_f64);
    while let Some(end) = start.checked_mul(2) {
        if at < end {
            let hue = gap * (at - start) as f64 + gap / 2.0;
            return if hue < 360.0 { hue } else { 0.0 };
        }
        (start, gap) = (end, gap / 2.0);
    }
    0.0
}

/// The channels of the colour of hue `hue` (degrees, 0 up to 360) whose largest channel is `chroma` above its smallest, each lifted by `add`; in the unit `chroma` and `add` are in.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "hue is a hue from 0 to 360, so its sixths floor into 0 to 6")]
fn hue_channels(hue: f64, chroma: f64, add: f64) -> (f64, f64, f64) {
    let sixths = hue / 60.0;
    let middle = chroma * (1.0 - ((sixths % 2.0) - 1.0).abs());
    let (r, g, b) = match sixths.floor() as u8 {
        0 => (chroma, middle, 0.0),
        1 => (middle, chroma, 0.0),
        2 => (0.0, chroma, middle),
        3 => (0.0, middle, chroma),
        4 => (middle, 0.0, chroma),
        _ => (chroma, 0.0, middle),
    };
    (r + add, g + add, b + add)
}

/// A channel as a byte, a half going to the even byte (so that the 126.5 read as 126 is 126).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the channel is rounded and clamped to 0 to 255")]
fn channel_byte(x: f64) -> u8 {
    x.round_ties_even().clamp(0.0, 255.0) as u8
}

/// The base and the colour shown of row `n` (from 1) of the unique-value colours a new item offers: the colour shown is the row's hue at full saturation and a value of 253 of 255 (read as
/// 253, 0, 0; 253, 190, 0 and the seven after them, except that rows 4 and 6 read 64 where this gives 63, which the owner accepted), and the base the file holds inside `THEME(RGB(..))` is the same hue
/// at 50 % saturation and lightness (191, 64, 64 and 191, 159, 64 for the first two as read; the others are the pattern's and provisional for now).
pub fn offered(n: usize) -> (Rgb, Rgb) {
    let hue = offered_hue(n);
    let (r, g, b) = hue_channels(hue, 127.5, 63.75);
    let (sr, sg, sb) = hue_channels(hue, 253.0, 0.0);
    (Rgb(channel_byte(r), channel_byte(g), channel_byte(b)), Rgb(channel_byte(sr), channel_byte(sg), channel_byte(sb)))
}

/// The fill of row `n` (from 1) of the unique-value colours a new item offers, as the reference's file holds it: `Theme(RGB(191, 64, 64))` for row 1.
pub fn offered_fill(n: usize) -> String {
    let (Rgb(r, g, b), _) = offered(n);
    format!("Theme(RGB({r}, {g}, {b}))")
}

/// The colour the reference showed for the THEME of an RGB colour: for a base the unique-value colours of a new item offer ([`offered`]) the colour that row shows, 253, 0, 0 for
/// 191, 64, 64 and 253, 190, 0 for 191, 159, 64 as read; for any other the generator's rule, **its hue at full saturation, the largest channel 253 and the smallest 0**; a grey, which has no hue,
/// shows as itself.
pub(super) fn shown(r: u8, g: u8, b: u8) -> Rgb {
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    // A base the generator makes stands at 50 % saturation and lightness, within a byte or two: only those are looked up.
    let at_half = i16::from(most).abs_diff(i16::from(least) + 127) <= 2 && (i16::from(most) + i16::from(least)).abs_diff(255) <= 2;
    if at_half && let Some((_, shown)) = (1..=MAX_ASSIGNMENTS).map(offered).find(|(base, _)| *base == Rgb(r, g, b)) {
        return shown;
    }
    if r == g && g == b {
        return Rgb(r, g, b);
    }
    let (hue, _, _) = diacraft_color::Rgba { r, g, b, a: 255 }.to_hsl();
    let (sr, sg, sb) = hue_channels(hue.rem_euclid(360.0), 253.0, 0.0);
    Rgb(channel_byte(sr), channel_byte(sg), channel_byte(sb))
}

/// The colour a fill of the reference's form (`Theme(RGB(191, 64, 64))`) shows, for the dialog's swatch; `None` for any other text.
pub fn shown_fill(text: &str) -> Option<Rgb> {
    let (r, g, b) = theme_of_rgb(text)?;
    Some(shown(r, g, b))
}

/// The paint the colour text of an assignment's fill names: a colour of the reference's form shows as [`shown`] says, any other is a command's colour.
fn paint_of(text: &str) -> Option<Paint> {
    match theme_of_rgb(text) {
        Some((r, g, b)) => Some(Paint::Colour(shown(r, g, b))),
        None => parse_paint(text, "fill", true).ok(),
    }
}

/// The formula that gives the colour of an assignment's fill; `None` for a text that is no colour, which is passed over.
fn fill_colour(text: &str) -> Option<String> {
    match paint_of(text)? {
        Paint::Colour(rgb) => Some(rgb.formula()),
        Paint::Theme(pick) => Some(pick.formula()),
        Paint::Default | Paint::None => None,
    }
}

/// What the value of item `n` (counted from 1) is read by on the shape: the formula that gives it, and what it is.
fn item_source(item: &Item, n: usize, fields: &[Field]) -> Option<(String, icon_set::Basis)> {
    match super::host::braced(&item.field) {
        Some(label) => {
            let field = super::host::field_named(fields, label)?;
            Some((format!("Prop.{}", field.row), icon_set::basis(Some(field))))
        }
        None => Some((format!("User.{}", value_row(n)), icon_set::basis(None))),
    }
}

/// The test that the value `f` meets an assignment (as a formula); `None` for one that can meet nothing.
fn assignment_test(f: &str, basis: &icon_set::Basis, matches: &Matches) -> Option<String> {
    let value = if basis.percent { format!("{f}*100") } else { f.to_owned() };
    match matches {
        Matches::Value(wanted) => {
            let text = format!("STRSAME({f},{})", icon_rule::words(wanted));
            let number = wanted.trim();
            Some(match (icon_rule::literal(number), basis.side) {
                (Some(_), Side::Number | Side::Date) => format!("{value}={number}"),
                (Some(_), Side::Dynamic) => format!("IF({},{value}={number},{text})", icon_rule::is_number(f)),
                _ => text,
            })
        }
        Matches::Range { from, to } => {
            let (from, to) = (from.trim(), to.trim());
            icon_rule::literal(from)?;
            icon_rule::literal(to)?;
            let ends = format!("AND({value}>={from},{value}<={to})");
            match basis.side {
                Side::Text => None,
                Side::Dynamic => Some(format!("AND({},{ends})", icon_rule::is_number(f))),
                Side::Number | Side::Date => Some(ends),
            }
        }
    }
}

/// The colour formula of an assignment's fill: its own colour, or for a range row with no fill the theme's fill mixed with white by its place; `None` for a unique-value row
/// with no fill and for a text that is no colour, which colour nothing.
fn fill_formula(assignment: &Assignment, place: usize) -> Option<String> {
    if assignment.fill.is_empty() {
        return matches!(assignment.matches, Matches::Range { .. }).then(|| open_range_formula(place));
    }
    fill_colour(&assignment.fill)
}

/// The colour formula of an assignment's text colour; `None` for Use Default and for a text that is no colour.
fn text_formula(assignment: &Assignment, _place: usize) -> Option<String> {
    fill_colour(assignment.text_color.as_deref()?)
}

/// An IF for each assignment of each Color by Value item in table order, the first that is met giving `colour_of`'s colour, and `old` where none is. `None` where no assignment can be met on
/// the shape.
fn chain(items: &[Item], fields: &[Field], old: &str, colour_of: fn(&Assignment, usize) -> Option<String>) -> Option<String> {
    let mut parts: Vec<(String, String)> = Vec::new();
    for (n, item) in items.iter().enumerate().filter(|(_, item)| item.kind == ItemType::ColorByValue) {
        let Some((f, basis)) = item_source(item, n + 1, fields) else { continue };
        for (place, assignment) in item.assignments.iter().enumerate() {
            let method_fits = matches!(
                (&assignment.matches, item.coloring),
                (Matches::Value(_), ColoringMethod::Unique) | (Matches::Range { .. }, ColoringMethod::Range)
            );
            let test = if method_fits { assignment_test(&f, &basis, &assignment.matches) } else { None };
            if let (Some(test), Some(colour)) = (test, colour_of(assignment, place)) {
                parts.push((test, colour));
            }
        }
    }
    if parts.is_empty() {
        return None;
    }
    let mut text = old.to_owned();
    for (test, colour) in parts.into_iter().rev() {
        text = format!("IF({test},{colour},{text})");
    }
    Some(text)
}

/// The formula of `visDGCBVFill`: the fill of the assignment the value meets, and `old` where none is.
fn fill_chain(items: &[Item], fields: &[Field], old: &str) -> Option<String> {
    chain(items, fields, old, fill_formula)
}

/// The formula of the text colour of a `Character` row: the text colour of the assignment the value meets among those that set one, and `old` where none is. `None` where no
/// assignment sets a text colour.
fn text_chain(items: &[Item], fields: &[Field], old: &str) -> Option<String> {
    chain(items, fields, old, text_formula)
}

/// The text a cell of a shape holds now, as the calculation gives it.
fn resolved_text(doc: &Document, at: &ShapeRef, addr: &CellAddr) -> String {
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at.clone()), addr)
        .and_then(|r| r.value.cell.and_then(|c| c.value.clone()))
        .map_or_else(String::new, |v| v.text().to_owned())
}

/// The fill the shape had before Color by Value, frozen as an RGB call: what its `FillForegnd` kept for the data graphic held, or holds now.
fn old_fill(doc: &Document, at: &ShapeRef) -> String {
    let kept = doc.shape(at).and_then(|s| user_value(s, &format!("{KEPT}FillForegnd")));
    let text = match kept {
        Some(encoded) => encoded.splitn(3, '|').nth(2).unwrap_or_default().to_owned(),
        None => resolved_text(doc, at, &CellAddr::direct("FillForegnd")),
    };
    Rgb::parse(&text).unwrap_or(Rgb(255, 255, 255)).formula()
}

/// What the `User` row `name` of `shape` holds in its `Value` and its `Prompt` cells.
fn user_texts(shape: &diacraft_doc::Shape, name: &str) -> Option<(String, String)> {
    let row = shape.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(name))?;
    let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map_or_else(String::new, |v| v.text().to_owned());
    Some((text("Value"), text("Prompt")))
}

/// What the `Character` row `ix` of the shape had for its text colour before Color by Value, as the formula of the last else of its chain: the formula the cell had of its own,
/// which goes on following the theme where it did, else its colour frozen as an RGB call. What the row's `Color` kept for the data graphic held counts, else what it holds now.
#[expect(clippy::cast_possible_truncation, reason = "the number is checked from 0 to 1e9 before rounding")]
fn old_text(doc: &Document, at: &ShapeRef, ix: u32) -> String {
    let addr = CellAddr::in_row("Character", None, RowKey::Ix(ix), "Color");
    let kept = doc.shape(at).and_then(|s| user_texts(s, &format!("{KEPT}Char{ix}Color")));
    let (own, text) = match kept {
        Some((encoded, formula)) => {
            let own = encoded.starts_with('F').then_some(formula);
            (own, encoded.splitn(3, '|').nth(2).unwrap_or_default().to_owned())
        }
        None => {
            let own = doc.shape(at).and_then(|s| match s.sheet.lookup(&addr) {
                Lookup::Found(cell) => match &cell.formula {
                    FormulaSlot::Local(f) => Some(f.source.to_string()),
                    _ => None,
                },
                _ => None,
            });
            (own, resolved_text(doc, at, &addr))
        }
    };
    if let Some(formula) = own.filter(|f| !f.trim().is_empty()) {
        return formula;
    }
    // A colour as `#rrggbb`, or as the number of a colour of the drawing's table.
    let table = || {
        let index = text.trim().parse::<f64>().ok().filter(|n| n.is_finite() && (0.0..1.0e9).contains(n))?;
        doc.color(index.round() as i64).map(|c| Rgb(c.r, c.g, c.b))
    };
    Rgb::parse(&text).or_else(table).unwrap_or(Rgb(0, 0, 0)).formula()
}

fn user_addr(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

/// Colours the shape at `at` of `page` as its Color by Value items say, keeping what it held. → the cells written.
pub(super) fn colour(doc: &mut Document, page: u32, at: &ShapeRef, items: &[Item]) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    if !items.iter().any(|i| i.kind == ItemType::ColorByValue) {
        return Ok(Vec::new());
    }
    let fields = crate::draw::shapedata::read_at(doc, at)?.fields;
    let Some(chain) = fill_chain(items, &fields, &old_fill(doc, at)) else { return Ok(Vec::new()) };
    let sheet = SheetRef::Shape(at.clone());
    let mut writes: Vec<(CellAddr, Cell)> = Vec::new();
    {
        let reader = Reader::new(doc);
        if !(1.0..=40.0).contains(&reader.number(&sheet, "FillPattern")) {
            writes.push((CellAddr::direct("FillPattern"), whole(1)));
        }
        if reader.number(&sheet, "FillGradientEnabled") != 0.0 {
            writes.push((CellAddr::direct("FillGradientEnabled"), whole(0)));
        }
    }
    writes.push((user_addr(FILL_ROW), Cell::with_formula(&chain, None)));
    writes.push((user_addr(OLD_COLOURS_ROW), whole(0)));
    writes.push((CellAddr::direct("FillForegnd"), Cell::with_formula(&format!("User.{FILL_ROW}"), None)));
    writes.push((CellAddr::direct("FillBkgnd"), Cell::with_formula(&format!("TINT(BLEND(User.{FILL_ROW},FillForegnd,0.5),20)"), None)));
    // A text colour an assignment sets is a formula over the field's row on every `Character` row; with none set no cell is written.
    for ix in text_rows(doc, at) {
        if let Some(formula) = text_chain(items, &fields, &old_text(doc, at, ix)) {
            writes.push((CellAddr::in_row("Character", None, RowKey::Ix(ix), "Color"), Cell::with_formula(&formula, None)));
        }
    }
    let cells = writes.iter().map(|(addr, _)| (sheet.clone(), addr.clone())).collect();
    keep_and_write(doc, page, at, writes)?;
    Ok(cells)
}

/// The name of the row that keeps what the cell at `addr` held. `None` for a cell no data graphic writes.
fn kept_name(addr: &CellAddr) -> Option<String> {
    let cell = addr.cell.as_str();
    match (&addr.section, &addr.row) {
        (None, _) => Some(format!("{KEPT}{cell}")),
        (Some(key), Some(RowKey::Ix(ix))) if key.name.as_str() == "Character" => Some(format!("{KEPT}Char{ix}{cell}")),
        _ => None,
    }
}

/// The cell the row `name` keeps.
fn kept_addr(name: &str) -> Option<CellAddr> {
    let rest = name.strip_prefix(KEPT)?;
    match rest.strip_prefix("Char").and_then(|r| r.strip_suffix("Color")) {
        Some(ix) => Some(CellAddr::in_row("Character", None, RowKey::Ix(ix.parse().ok()?), "Color")),
        None => Some(CellAddr::direct(rest)),
    }
}

fn is_colour(addr: &CellAddr) -> bool {
    matches!(addr.cell.as_str(), "FillForegnd" | "FillBkgnd" | "FillPattern" | "FillGradientEnabled" | "Color")
}

/// What was at `addr`, as the two cells of a row: the `Value` says which kind of thing it was, whether it had a value, its unit and its value; the `Prompt` holds its formula.
fn encode(doc: &Document, at: &ShapeRef, addr: &CellAddr) -> (String, String) {
    let Some(sheet) = doc.shape(at).map(|s| &s.sheet) else { return ("S0||".to_owned(), String::new()) };
    match sheet.lookup(addr) {
        Lookup::Found(cell) => {
            let (kind, formula) = match &cell.formula {
                FormulaSlot::Local(f) => ('F', f.source.to_string()),
                FormulaSlot::Inherit => ('I', String::new()),
                FormulaSlot::NoFormula => ('N', String::new()),
                FormulaSlot::Absent => ('C', String::new()),
            };
            let held = u8::from(cell.value.is_some());
            let unit = cell.unit.as_deref().unwrap_or("");
            let value = cell.value.as_ref().map_or("", |v| v.text());
            (format!("{kind}{held}|{unit}|{value}"), formula)
        }
        _ => {
            // Nothing there: what was missing, the cell, its row or its section.
            let absent = match (&addr.section, &addr.row) {
                (Some(key), Some(RowKey::Ix(ix))) => match sheet.section(key) {
                    None => 'S',
                    Some(section) if !section.rows.iter().any(|r| r.ix == Some(*ix)) => 'R',
                    Some(_) => 'A',
                },
                _ => 'A',
            };
            (format!("{absent}0||"), String::new())
        }
    }
}

/// The cell a kept row holds, or `None` where there was none.
fn decode(value: &str, formula: &str) -> Option<Cell> {
    let mut parts = value.splitn(3, '|');
    let head = parts.next()?;
    let unit = parts.next()?;
    let text = parts.next()?;
    let mut chars = head.chars();
    let (kind, held) = (chars.next()?, chars.next()? == '1');
    let value = held.then(|| Value::from_text(text));
    let mut cell = match kind {
        'F' => Cell::with_formula(formula, value),
        'I' => Cell { formula: FormulaSlot::Inherit, value, ..Cell::new() },
        'N' => Cell { formula: FormulaSlot::NoFormula, value, ..Cell::new() },
        'C' => Cell { value, ..Cell::new() },
        _ => return None,
    };
    if !unit.is_empty() {
        cell.unit = Some(Arc::from(unit));
    }
    Some(cell)
}

fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// Writes `writes` on the shape at `at`, keeping first what each cell held where nothing is kept for it yet.
pub(super) fn keep_and_write(doc: &mut Document, page: u32, at: &ShapeRef, writes: Vec<(CellAddr, Cell)>) -> Result<(), Problem> {
    let mut kept: Vec<(String, String, String)> = Vec::new();
    for (addr, _) in &writes {
        let Some(name) = kept_name(addr) else { continue };
        if doc.shape(at).is_some_and(|s| user_value(s, &name).is_some()) || kept.iter().any(|(n, ..)| *n == name) {
            continue;
        }
        let (value, formula) = encode(doc, at, addr);
        kept.push((name, value, formula));
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut sheet = shape.counted_sheet();
    for (name, value, formula) in kept {
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(&name), "Value"), string(&value))?;
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(&name), "Prompt"), string(&formula))?;
    }
    for (addr, cell) in writes {
        sheet.set_cell(&addr, cell)?;
    }
    Ok(())
}

/// Puts back what the cells held that the data graphic wrote, and forgets them. → whether anything was kept.
pub(super) fn restore(doc: &mut Document, page: u32, at: &ShapeRef, which: Kept) -> Result<bool, Problem> {
    let found: Vec<(String, CellAddr, String, String)> = {
        let Some(shape) = doc.shape(at) else { return Ok(false) };
        let Some(users) = shape.sheet.section(&SectionKey::new("User", None)) else { return Ok(false) };
        users
            .rows
            .iter()
            .filter_map(|row| {
                let name = row.name.as_deref()?;
                let addr = kept_addr(name)?;
                if which == Kept::Colours && !is_colour(&addr) {
                    return None;
                }
                let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map_or(String::new(), |v| v.text().to_owned());
                Some((name.to_owned(), addr, text("Value"), text("Prompt")))
            })
            .collect()
    };
    if found.is_empty() {
        return Ok(false);
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut sheet = shape.counted_sheet();
    for (_, addr, value, formula) in &found {
        match decode(value, formula) {
            Some(cell) => {
                sheet.set_cell(addr, cell)?;
            }
            None => {
                sheet.remove_cell(addr);
                remove_emptied(&mut sheet, addr, value)?;
            }
        }
    }
    let gone: HashSet<&str> = found.iter().map(|(name, ..)| name.as_str()).collect();
    remove_user_rows(&mut sheet, |name| gone.contains(name))?;
    Ok(true)
}

/// Takes out the row, and the section, that held only the cell the data graphic made in them.
fn remove_emptied(sheet: &mut diacraft_doc::Counted<'_>, addr: &CellAddr, kept: &str) -> Result<(), Problem> {
    let (Some(key), Some(RowKey::Ix(ix))) = (&addr.section, &addr.row) else { return Ok(()) };
    if kept.starts_with('A') {
        return Ok(());
    }
    let empty = |row: &Row| row.ix == Some(*ix) && row.cells.is_empty();
    if sheet.sheet.section(key).is_some_and(|s| s.rows.iter().any(|r| empty(r))) {
        sheet.section_mut(key)?.retain_rows(|r| !empty(r));
    }
    if kept.starts_with('S') {
        sheet.remove_sections(|s| s.name.as_str() == key.name.as_str() && s.rows.is_empty() && s.cells.is_empty());
    }
    Ok(())
}

/// Takes out the `User` rows whose names `gone` says.
pub(super) fn remove_user_rows(sheet: &mut diacraft_doc::Counted<'_>, gone: impl Fn(&str) -> bool) -> Result<(), Problem> {
    let key = SectionKey::new("User", None);
    let any = sheet.sheet.section(&key).is_some_and(|s| s.rows.iter().any(|r| r.name.as_deref().is_some_and(&gone)));
    if any {
        sheet.section_mut(&key)?.retain_rows(|r| !r.name.as_deref().is_some_and(&gone));
        sheet.remove_sections(|s| s.name.as_str() == key.name.as_str() && s.rows.is_empty() && s.cells.is_empty());
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data_graphic/colour/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/data_graphic/colour/kani_proofs.rs"]
mod kani_proofs;
