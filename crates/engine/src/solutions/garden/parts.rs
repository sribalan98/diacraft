//! Reading the parts of a raised bed garden off a page: the plants, the beds and the language of the page's Planting Key. **The truth is the
//! cells**: nothing is kept between edits, and a file may hold any value in any row, so each is checked here and nowhere else. A rule asks no more than this of a shape.

mod bed;
mod held;
mod page_parts;

pub(super) use page_parts::PageParts;

pub(super) use bed::Bed;

pub(super) use held::Held;

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, SheetRef};

use jiff::civil::Date;

use crate::draw::Reader;
use crate::schedule::dates;
use crate::schedule::parts::{prop, user};

/// The most top-level shapes of a page the rules read (design, "Limits and hostile input").
pub(super) const MAX_PAGE_SHAPES: usize = 5_000;
/// The most characters of a name that are compared or shown.
pub(super) const MAX_NAME_CHARS: usize = 120;
/// The longest text of a row that is read, in bytes: the rows hold a marker word, numbers, dates and a colour. A longer one is not read, so that what one file holds is never copied
/// for each of the thousands of shapes that may inherit it.
const MAX_VALUE_BYTES: usize = 256;
/// The longest unit of a row that is read: a unit is a short code (`IN_F`, `DATE`, `STR`).
const MAX_UNIT_BYTES: usize = 32;
/// How many characters of a name are looked through for the 120 that are kept: leading spaces are not many.
const MAX_NAME_SCAN: usize = 1_000;
/// The longest spacing that is used, in inches.
pub(super) const MAX_SPACING: f64 = 1_200.0;
/// The greatest block number a file's row is read as.
pub(super) const MAX_BLOCK_NUMBER: u32 = 1_000_000;
/// The greatest block row and column a file's row is read as.
const MAX_BLOCK_CELL: u32 = 1_000;
/// The longest days of germination a packet is read as.
const MAX_GERMINATION: u16 = 3_650;
/// The colour a plant's tint is until the rule gives its variety one.
pub(super) const DEFAULT_TINT: [u8; 3] = [112, 146, 86];

/// The `User` row whose text says what part a shape is.
const PART_ROW: &str = "DiaCraftPart";
/// The words of `User.DiaCraftPart` the garden reads.
pub(super) const PART_BED: &str = "bed";
pub(super) const PART_KEY: &str = super::key::PART_WORD;

/// What a part is to the garden's rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Plant,
    Bed,
    Key,
}

/// One plant of a page.
#[derive(Clone, Debug)]
pub(super) struct Plant {
    /// Its `ID`.
    pub id: u32,
    /// Its place among the page's top-level shapes, from the back.
    pub index: u32,
    /// `Prop.Variety`, trimmed and cut to [`MAX_NAME_CHARS`].
    pub name: String,
    /// The name as it is compared (letter case aside); empty for a plant that is a variety of its own.
    pub key: String,
    pub spacing: Option<Held>,
    pub sown: Option<Held>,
    pub germ_min: Option<Held>,
    pub germ_max: Option<Held>,
    pub tint: Option<Held>,
    /// `User.Block`, `User.BlockRow`, `User.BlockColumn`; block 0 is none.
    pub block: u32,
    pub row: u32,
    pub column: u32,
    pub pin: (f64, f64),
    pub width: f64,
}

impl Plant {
    /// The spacing in the drawing's inches, `None` when it is not set or not usable.
    pub(super) fn spacing_inches(&self) -> Option<f64> {
        self.spacing.as_ref()?.number().filter(|n| *n > 0.0 && *n <= MAX_SPACING)
    }

    /// The sowing date; `None` for a date never set.
    pub(super) fn sown_date(&self) -> Option<Date> {
        let held = self.sown.as_ref()?;
        dates::parse(&held.text)
    }

    /// The days of germination from and to, when both are whole numbers from 0 to 3,650 and from is not above to.
    pub(super) fn germination(&self) -> Option<(u16, u16)> {
        let whole = |h: &Option<Held>| {
            let n = h.as_ref()?.number()?;
            // The cast is exact: the number is a whole one from 0 to the limit.
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "checked to be a whole number within u16 just before")]
            (n >= 0.0 && n <= f64::from(MAX_GERMINATION) && n.fract() == 0.0).then_some(n as u16)
        };
        let (from, to) = (whole(&self.germ_min)?, whole(&self.germ_max)?);
        (from <= to).then_some((from, to))
    }

    /// The window the seeds should come up in: `None` when the date or the days are missing or a date is past what is held. Days of 0 and 0 together are days that were
    /// never set (both rows hold 0 until a packet's values replace them).
    pub(super) fn window(&self) -> Option<(Date, Date)> {
        let (sown, (from, to)) = (self.sown_date()?, self.germination().filter(|days| *days != (0, 0))?);
        Some((dates::add_days(sown, i64::from(from))?, dates::add_days(sown, i64::from(to))?))
    }

    /// The tint as red, green and blue; the files' default when the row holds no colour.
    pub(super) fn tint_rgb(&self) -> [u8; 3] {
        self.tint.as_ref().and_then(|h| Rgba::from_hex(h.text.trim())).map_or(DEFAULT_TINT, |c| [c.r, c.g, c.b])
    }
}

/// The word of the part the shape at `sheet` is, from its own or its master's `User.DiaCraftPart` row.
pub(super) fn kind_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<Kind> {
    let word = held(reader, sheet, &user(PART_ROW))?;
    match word.text.trim() {
        super::PLANT_PART => Some(Kind::Plant),
        PART_BED => Some(Kind::Bed),
        PART_KEY => Some(Kind::Key),
        _ => None,
    }
}

/// Gives `read` the text the value cell at `addr` holds or inherits, borrowed from the drawing where it is saved there, with the cell's unit; `None` for no cell.
fn read_text<R>(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr, read: impl FnOnce(&str) -> R) -> Option<(R, Option<Arc<str>>)> {
    let found = reader.resolver().resolve(sheet, addr)?;
    if found.value.cell.is_none() && found.formula.cell.is_none() {
        return None;
    }
    let unit = found.value.cell.and_then(|c| c.unit.clone());
    if reader.worked().needs_working_out(sheet, addr, &found) {
        // The evaluator's own limits bound what a formula gives.
        let text = reader.worked().text_of(sheet, addr, &found)?;
        return Some((read(&text), unit));
    }
    let text = found.value.cell?.value.as_ref()?.text();
    Some((read(text), unit))
}

/// What the value cell at `addr` holds or inherits; `None` for no cell, and for a text or a unit longer than a row of these holds.
pub(super) fn held(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<Held> {
    let (text, unit) = read_text(reader, sheet, addr, |text| (text.len() <= MAX_VALUE_BYTES).then(|| text.to_owned()))?;
    if unit.as_ref().is_some_and(|u| u.len() > MAX_UNIT_BYTES) {
        return None;
    }
    Some(Held { text: text?, unit })
}

/// The name a plant's `Prop.Variety` holds: trimmed and cut to [`MAX_NAME_CHARS`], whatever its length.
fn name_of(reader: &Reader<'_>, sheet: &SheetRef) -> String {
    let cut = |text: &str| {
        let end = text.char_indices().nth(MAX_NAME_SCAN).map_or(text.len(), |(at, _)| at);
        text.get(..end).unwrap_or_default().trim().chars().take(MAX_NAME_CHARS).collect::<String>().trim_end().to_owned()
    };
    read_text(reader, sheet, &prop("Variety"), cut).map_or_else(String::new, |(name, _)| name)
}

/// A whole number from 0 to `most` that a `User` row holds, else 0.
fn whole(reader: &Reader<'_>, sheet: &SheetRef, row: &str, most: u32) -> u32 {
    let n = held(reader, sheet, &user(row)).and_then(|h| h.number());
    match n {
        // The cast is exact: a whole number within `u32`.
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "checked to be a whole number within u32 just before")]
        Some(n) if n >= 0.0 && n <= f64::from(most) && n.fract() == 0.0 => n as u32,
        _ => 0,
    }
}

/// The plant at `sheet`, whose shape `ID` is `id` and whose place on the page is `index`, or `None` for one whose pin, width or spacing is not a finite number.
fn plant_of(reader: &Reader<'_>, sheet: &SheetRef, id: u32, index: u32) -> Option<Plant> {
    let pin = (reader.number(sheet, "PinX"), reader.number(sheet, "PinY"));
    let width = reader.number(sheet, "Width");
    if !(pin.0.is_finite() && pin.1.is_finite() && width.is_finite()) {
        return None;
    }
    let spacing = held(reader, sheet, &prop("Spacing"));
    if spacing.as_ref().is_some_and(|h| h.text.trim().parse::<f64>().is_ok_and(|n| !n.is_finite())) {
        return None;
    }
    let name = name_of(reader, sheet);
    Some(Plant {
        id,
        index,
        key: name.to_lowercase(),
        name,
        spacing,
        sown: held(reader, sheet, &prop("Sown")),
        germ_min: held(reader, sheet, &prop("GermMin")),
        germ_max: held(reader, sheet, &prop("GermMax")),
        tint: held(reader, sheet, &user("Tint")),
        block: whole(reader, sheet, "Block", MAX_BLOCK_NUMBER),
        row: whole(reader, sheet, "BlockRow", MAX_BLOCK_CELL),
        column: whole(reader, sheet, "BlockColumn", MAX_BLOCK_CELL),
        pin,
        width,
    })
}

/// Reads the plants, the beds and the key's language of page `page`: its first [`MAX_PAGE_SHAPES`] top-level shapes.
pub(super) fn read(doc: &Document, page: u32) -> PageParts {
    let mut out = PageParts::default();
    let Some(p) = doc.page(page) else { return out };
    let reader = Reader::new(doc);
    let mut language = None;
    for (at, shape) in p.shapes.iter().enumerate() {
        if at >= MAX_PAGE_SHAPES {
            out.cut = true;
            break;
        }
        let Ok(index) = u32::try_from(at) else { break };
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(page), index));
        match kind_of(&reader, &sheet) {
            Some(Kind::Plant) => out.plants.extend(plant_of(&reader, &sheet, shape.id, index)),
            Some(Kind::Bed) => out.beds.push(Bed {
                id: shape.id,
                index,
                pose: reader.pose(&sheet),
                width: reader.number(&sheet, "Width"),
                height: reader.number(&sheet, "Height"),
                length: held(&reader, &sheet, &prop("BedLength")),
                breadth: held(&reader, &sheet, &prop("BedWidth")),
            }),
            Some(Kind::Key) if language.is_none() => {
                language = held(&reader, &sheet, &prop("Language")).map(|h| dates::language(&h.text));
            }
            Some(Kind::Key) | None => {}
        }
    }
    out.language = language.unwrap_or(0);
    out
}
