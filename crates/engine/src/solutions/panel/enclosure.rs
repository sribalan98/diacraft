//! What a part of a panel is, read from its cells, and the grid of an enclosure's spaces.
//!
//! **The grid** is DiaCraft's own residential equipment (the sample the release carries): an enclosure is [`WIDTH`] wide and [`FIXED_HEIGHT`] plus a [`ROW_PITCH`] for each row of two
//! spaces high; odd spaces stand in the left column and even ones in the right, numbered from the top; the middle of a space is at [`COLUMNS`] from the left edge and at
//! [`FIRST_ROW`](grid::FIRST_ROW) plus a row pitch for each row above it below the top edge. Every measure is a share of the enclosure's own box, so that a page of another scale changes nothing:
//! `sx` is the box's width over [`WIDTH`] and `sy` its height over the height of the enclosure the stencil draws.
//!
//! **Hostile input.** A file can hold any text in any cell. A number that is not finite or is past [`MAX_COORD`] makes the shape none of ours, a name is cut to [`MAX_NAME_CHARS`]
//! characters with every control character a space, and a `User.Spaces` other than 8, 12 or 24 makes the shape no enclosure.

mod grid;
mod page_parts;
mod place;
mod word;

pub use grid::{COLUMNS, WIDTH};
#[cfg_attr(not(test), expect(unused_imports, reason = "read by the engine's tests"))]
pub(crate) use grid::{FIXED_HEIGHT, ROW_PITCH};

pub(super) use page_parts::PageParts;

pub(super) use grid::Grid;
pub(super) use place::Place;

pub(super) use crate::draw::route::distance;
pub(super) use word::Word;

use diacraft_doc::{CellAddr, Document, RowKey, SectionKey, Shape, ShapeRef, SheetRef};

use crate::draw::MAX_COORD;
use crate::draw::Reader;
use crate::draw::route::P;

/// The most characters of a circuit's or a load's name that is shown or compared.
pub(super) const MAX_NAME_CHARS: usize = 120;
/// What two places, or a pin and the middle of a space, are the same within: inches.
pub(super) const SAME: f64 = 1.0e-7;
/// What a distance or a reach is allowed beyond its figure, for the last digits of a sum.
const SLACK: f64 = 1.0e-6;

/// The most top-level shapes of a page a rule reads.
pub(super) const MAX_PAGE_SHAPES: usize = 5_000;
/// The most enclosures, parts and symbols a rule reads.
pub(super) const MAX_ENCLOSURES: usize = 64;
pub(super) const MAX_PARTS: usize = 4_096;
pub(super) const MAX_SYMBOLS: usize = 1_024;

/// A part of a panel that is no enclosure.
#[derive(Clone, Debug)]
pub(super) struct Part {
    pub id: u32,
    pub at: ShapeRef,
    pub word: Word,
    /// The pin on the page (a part is a top-level shape); `None` for one that is not a number on the page, which is no part for the spaces.
    pub pin: Option<P>,
    /// Whether the shape is turned.
    pub turned: bool,
    /// Whether a `GUARD` protects its pin, so that a rule leaves it where it is.
    pub held: bool,
    /// `User.Conflict` is 1.
    pub conflict: bool,
    /// `Prop.Circuit`, cut.
    pub circuit: String,
    /// `Prop.Load`, cut.
    pub load: String,
}

/// How many of each thing the rules may still read in one edit or query (design, "Limits and hostile input"), and whether a limit stopped the reading.
#[derive(Clone, Copy, Debug)]
pub(super) struct Budget {
    enclosures: usize,
    parts: usize,
    symbols: usize,
    pub cut: bool,
}

impl Budget {
    pub(super) fn new() -> Budget {
        Budget { enclosures: MAX_ENCLOSURES, parts: MAX_PARTS, symbols: MAX_SYMBOLS, cut: false }
    }

    /// Takes one from `left`; marks the reading cut when none is left.
    fn take(left: &mut usize, cut: &mut bool) -> bool {
        match left.checked_sub(1) {
            Some(rest) => {
                *left = rest;
                true
            }
            None => {
                *cut = true;
                false
            }
        }
    }
}

/// Whether two points are the same place.
pub(super) fn same_point(a: P, b: P) -> bool {
    (a.0 - b.0).abs() <= SAME && (a.1 - b.1).abs() <= SAME
}

/// Which enclosure of a page, and which place of it, a part pinned at `pin` is aimed at: the one whose space's middle is nearest the pin within half a pitch; a double-pole
/// breaker takes the two spaces of that column whose common middle is nearest. `None` for a pin within half a pitch of no space. Of two as near, the first enclosure in the page's order
/// and the lower number.
pub(super) fn aim(grids: &[Grid], pin: P, double: bool) -> Option<(usize, Place)> {
    let mut best: Option<(usize, u32, f64)> = None;
    for (index, grid) in grids.iter().enumerate() {
        if let Some((space, distance)) = grid.near_space(pin)
            && best.is_none_or(|(_, _, d)| distance < d - SLACK)
        {
            best = Some((index, space, distance));
        }
    }
    let (index, space, _) = best?;
    if !double {
        return Some((index, Place { first: space, double: false }));
    }
    let grid = grids.get(index)?;
    let column = space.saturating_sub(1) % 2;
    let mut pair: Option<(Place, f64)> = None;
    for place in grid.places(true).filter(|p| p.first.saturating_sub(1) % 2 == column) {
        let far = distance(pin, grid.centre(place));
        if pair.is_none_or(|(_, d)| far < d - SLACK) {
            pair = Some((place, far));
        }
    }
    pair.map(|(place, _)| (index, place))
}

/// The part's word, when `shape` holds the marker: its own or its master's.
pub(super) fn word_of(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> Option<Word> {
    // A shape with no master and no `User` section of its own holds no marker: the resolver is not asked.
    if shape.master.is_none() && shape.sheet.section(&SectionKey::new("User", None)).is_none() {
        return None;
    }
    let text = text_at(reader, at, &CellAddr::in_row("User", None, RowKey::name("DiaCraftPart"), "Value"))?;
    Word::parse(text.trim())
}

/// The text a cell holds, found through the master; `None` for a cell that holds neither a value nor a formula.
fn text_at(reader: &Reader<'_>, at: &ShapeRef, addr: &CellAddr) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let found = reader.resolver().resolve(&sheet, addr)?;
    if found.value.cell.is_none() && found.formula.cell.is_none() {
        return None;
    }
    reader.worked().text_of(&sheet, addr, &found)
}

/// A name as the rules show and compare it: its control characters spaces, trimmed and cut to [`MAX_NAME_CHARS`] characters.
pub(super) fn cut_name(text: &str) -> String {
    let clean: String = text
        .trim_start_matches(|c: char| c.is_whitespace() || c.is_control())
        .chars()
        .take(MAX_NAME_CHARS)
        .map(|c| if c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}') { ' ' } else { c })
        .collect();
    clean.trim().to_owned()
}

/// The name a Shape Data row `row` of the shape holds, cut.
pub(super) fn shape_data(reader: &Reader<'_>, at: &ShapeRef, row: &str) -> String {
    text_at(reader, at, &CellAddr::in_row("Property", None, RowKey::name(row), "Value")).map_or_else(String::new, |t| cut_name(&t))
}

/// The number the cell holds, when it is finite and within [`MAX_COORD`] of 0.
fn bounded(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<f64> {
    let n = reader.number(sheet, name);
    (n.is_finite() && n.abs() <= MAX_COORD).then_some(n)
}

/// Whether the angle is a whole turn (or none).
fn no_turn(angle: f64) -> bool {
    angle.is_finite() && (angle / std::f64::consts::TAU - (angle / std::f64::consts::TAU).round()).abs() * std::f64::consts::TAU <= 1.0e-6
}

/// An enclosure's grid: `None` for a `User.Spaces` other than 8, 12 or 24, a box with no area, a box that is not a number on the page, and an enclosure turned or flipped (its spaces
/// are not square to the page).
fn grid_of(reader: &Reader<'_>, at: &ShapeRef, id: u32) -> Option<Grid> {
    let sheet = SheetRef::Shape(at.clone());
    let count = reader.addr_number(&sheet, &CellAddr::in_row("User", None, RowKey::name("Spaces"), "Value"));
    let spaces = [8_u32, 12, 24].into_iter().find(|n| (count - f64::from(*n)).abs() <= SLACK)?;
    let (width, height) = (bounded(reader, &sheet, "Width")?, bounded(reader, &sheet, "Height")?);
    if width <= SLACK || height <= SLACK || !no_turn(reader.number(&sheet, "Angle")) {
        return None;
    }
    if reader.number(&sheet, "FlipX") != 0.0 || reader.number(&sheet, "FlipY") != 0.0 {
        return None;
    }
    let left = bounded(reader, &sheet, "PinX")? - bounded(reader, &sheet, "LocPinX")?;
    let bottom = bounded(reader, &sheet, "PinY")? - bounded(reader, &sheet, "LocPinY")?;
    // The whole box is within the page's reach, so that a part moved onto a space never goes past it and an edit is never refused for it.
    let within = |edge: f64| edge.is_finite() && edge.abs() <= MAX_COORD;
    [left, bottom, left + width, bottom + height].into_iter().all(within).then_some(Grid { id, left, bottom, width, height, spaces })
}

/// The part at `at`, of the word `word`.
fn part_of(reader: &Reader<'_>, at: ShapeRef, id: u32, word: Word) -> Part {
    let sheet = SheetRef::Shape(at.clone());
    let pin = bounded(reader, &sheet, "PinX").zip(bounded(reader, &sheet, "PinY"));
    let angle = reader.number(&sheet, "Angle");
    let held = ["PinX", "PinY"].into_iter().any(|name| {
        reader.resolver().resolve(&sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some_and(diacraft_doc::Cell::is_guarded))
    });
    let conflict = reader.addr_number(&sheet, &CellAddr::in_row("User", None, RowKey::name("Conflict"), "Value"));
    let circuit = if word.is_breaker() || word.is_symbol() { shape_data(reader, &at, "Circuit") } else { String::new() };
    let load = if word.is_breaker() { shape_data(reader, &at, "Load") } else { String::new() };
    Part { id, word, pin, turned: !no_turn(angle), held, conflict: (conflict - 1.0).abs() <= SLACK, circuit, load, at }
}

/// The parts of page `page`: its top-level shapes that hold a marker of the panel, within the budget.
pub(super) fn read_page(reader: &Reader<'_>, doc: &Document, page: u32, budget: &mut Budget) -> PageParts {
    let mut found = PageParts::default();
    let Some(p) = doc.page(page) else { return found };
    if p.shapes.len() > MAX_PAGE_SHAPES {
        budget.cut = true;
    }
    for (index, shape) in p.shapes.iter().take(MAX_PAGE_SHAPES).enumerate() {
        let Ok(index) = u32::try_from(index) else { break };
        let at = ShapeRef { owner: diacraft_doc::Owner::Page(page), path: vec![index] };
        let Some(word) = word_of(reader, &at, shape) else { continue };
        if word == Word::Enclosure {
            if let Some(grid) = grid_of(reader, &at, shape.id)
                && Budget::take(&mut budget.enclosures, &mut budget.cut)
            {
                found.grids.push(grid);
            }
            continue;
        }
        if word.is_symbol() && !Budget::take(&mut budget.symbols, &mut budget.cut) {
            continue;
        }
        if Budget::take(&mut budget.parts, &mut budget.cut) {
            found.parts.push(part_of(reader, at, shape.id, word));
        }
    }
    found
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/panel/enclosure/tests.rs"]
mod tests;
