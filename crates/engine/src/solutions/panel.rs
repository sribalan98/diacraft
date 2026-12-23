//! **Residential electrical panels**: what the engine does with the
//! enclosures, breakers, fillers, symbols and directory of a drawing. A shape is a part of a panel by the word its `User.DiaCraftPart` row holds,
//! whatever its master; only a page's top-level shapes are parts.
//!
//! **The truth is the cells.** No rule keeps a list of its own: which space a breaker has and which circuit a symbol names are worked out from the
//! shapes each time, so a file that comes back from another program with new shape ids still works. A rule reads a part's own cells, writes only
//! cells of parts of the same document and never trusts them. `enclosure`, `spaces` and `nearest`,
//! `circuits` and `directory` are run by `follow` after an edit that changed a part, within the limits its doc gives, and
//! [`inspect`] answers `panel.inspect`.

mod circuits;
mod directory;
mod enclosure;
mod nearest;
mod spaces;

pub use enclosure::{COLUMNS, WIDTH};

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CHUNK, Document, Owner, Page, Shape, ShapeList, ShapeRef};
use enclosure::{Budget, PageParts, Word, read_page, word_of};
use serde::Serialize;
use spaces::{Seats, standing};

use crate::draw::Problem;
use crate::draw::Reader;
use crate::session::Followed;

/// The most cells the rules of one edit write.
const MAX_WRITES: usize = 16_384;
/// The most directories one edit writes: a directory's text is the whole list, which may be tens of thousands of characters, so their number bounds what an edit adds to the drawing.
const MAX_DIRECTORY_WRITES: usize = 64;

/// What `panel.inspect` answers.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Inspection {
    pub enclosures: Vec<Enclosure>,
    pub symbols: Vec<Symbol>,
    pub conflicts: Vec<Conflict>,
    /// Whether a limit stopped the reading.
    pub cut: bool,
}

/// One enclosure and what its spaces hold.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Enclosure {
    pub id: u32,
    pub page: u32,
    /// 8, 12 or 24.
    pub spaces: u32,
    pub used: Vec<Space>,
    pub free: Vec<u32>,
}

/// A space that a part is in.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Space {
    pub space: u32,
    /// The part's shape `ID`.
    pub part: u32,
    /// The part's word (`breaker-1`, `breaker-2`, `filler`).
    pub kind: String,
    pub circuit: String,
    pub load: String,
}

/// A schematic symbol and the breakers it names.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Symbol {
    pub id: u32,
    pub page: u32,
    pub circuit: String,
    pub spaces: Vec<u32>,
    /// Whether two or more breakers have the circuit's name.
    pub ambiguous: bool,
}

/// A part on a space that another holds, with no free space that fits it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Conflict {
    pub id: u32,
    pub space: u32,
    /// The shape `ID` of the part that holds the space.
    pub taken_by: u32,
}

/// What the rules of one edit write, and what they say.
struct Edits {
    notes: Vec<String>,
    writes: usize,
    directories: usize,
    cut: bool,
    /// Whether a part was put back where it was, which may leave the drawing as it was ([`Followed::put_back`]).
    put_back: bool,
}

/// The parts of one page and the ones that are in a space.
struct PageSurvey {
    id: u32,
    parts: PageParts,
    seats: Seats,
}

/// The parts of the pages of a drawing.
struct Survey {
    pages: Vec<PageSurvey>,
    cut: bool,
}

/// Shapes of a list with their places in it.
type Placed<'a> = Vec<(usize, &'a Arc<Shape>)>;

impl Edits {
    fn new() -> Edits {
        Edits { notes: Vec::new(), writes: MAX_WRITES, directories: MAX_DIRECTORY_WRITES, cut: false, put_back: false }
    }

    /// Whether `cells` more cells may be written.
    fn allow(&mut self, cells: usize) -> bool {
        match self.writes.checked_sub(cells) {
            Some(rest) => {
                self.writes = rest;
                true
            }
            None => {
                self.cut = true;
                false
            }
        }
    }

    /// Whether one more directory may be written, which is one more cell.
    fn allow_directory(&mut self) -> bool {
        match self.directories.checked_sub(1) {
            Some(rest) => {
                self.directories = rest;
                self.allow(1)
            }
            None => {
                self.cut = true;
                false
            }
        }
    }

    /// The words of the edit, and a word of the limit that stopped a rule.
    fn finish(mut self, read_cut: bool) -> Vec<String> {
        if read_cut {
            self.notes.push("A limit of the panel rules was reached: some parts of the drawing were not read.".to_owned());
        }
        if self.cut {
            self.notes.push("A limit of the panel rules was reached: some parts of the drawing were not updated.".to_owned());
        }
        self.notes
    }
}

/// "5", "5 and 7" or "3, 5 and 9".
fn listed(spaces: &[u32]) -> String {
    let words: Vec<String> = spaces.iter().map(u32::to_string).collect();
    match words.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// Reads the parts of every page of `doc`, within the limits.
fn survey(doc: &Document) -> Survey {
    let reader = Reader::new(doc);
    let mut budget = Budget::new();
    let pages = doc
        .pages
        .iter()
        .map(|page| {
            let parts = read_page(&reader, doc, page.id, &mut budget);
            let seats = standing(&parts);
            PageSurvey { id: page.id, parts, seats }
        })
        .collect();
    Survey { pages, cut: budget.cut }
}

/// The shapes of `now` that are not in `was` (an edit replaced, added or took them away), and the ones of `was` not in `now`, each with its place in its list. The chunks the two lists
/// share are passed over, so a page of many shapes costs what the edit touched.
fn differing<'a>(now: &'a ShapeList, was: &'a ShapeList) -> (Placed<'a>, Placed<'a>) {
    fn outside<'a>(list: &'a ShapeList, other: &ShapeList) -> Placed<'a> {
        let shared: HashSet<*const Vec<Arc<Shape>>> = other.chunk_arcs().iter().map(Arc::as_ptr).collect();
        list.chunk_arcs()
            .iter()
            .enumerate()
            .filter(|(_, chunk)| !shared.contains(&Arc::as_ptr(chunk)))
            .flat_map(|(c, chunk)| chunk.iter().enumerate().map(move |(i, shape)| (c.saturating_mul(CHUNK).saturating_add(i), shape)))
            .collect()
    }
    let (mut now_out, mut was_out) = (outside(now, was), outside(was, now));
    let was_held: HashSet<*const Shape> = was_out.iter().map(|(_, s)| Arc::as_ptr(s)).collect();
    let now_held: HashSet<*const Shape> = now_out.iter().map(|(_, s)| Arc::as_ptr(s)).collect();
    now_out.retain(|(_, s)| !was_held.contains(&Arc::as_ptr(s)));
    was_out.retain(|(_, s)| !now_held.contains(&Arc::as_ptr(s)));
    (now_out, was_out)
}

/// Whether any of `shapes` of page `page` (by their places in its list) is a part of a panel.
fn holds_a_part<'a>(doc: &Document, page: u32, shapes: impl IntoIterator<Item = (usize, &'a Arc<Shape>)>) -> bool {
    let reader = Reader::new(doc);
    shapes.into_iter().take(enclosure::MAX_PAGE_SHAPES).any(|(index, shape)| {
        let Ok(index) = u32::try_from(index) else { return false };
        let at = ShapeRef { owner: Owner::Page(page), path: vec![index] };
        word_of(&reader, &at, shape).is_some()
    })
}

/// The pages an edit changed a part of, and whether it changed any at all (a page that went with its parts is one). A page the edit did not touch is passed over, and on a page it did,
/// only the shapes it changed are asked for the marker, so that a drawing with no part costs almost nothing.
fn changed_parts(after: &Document, before: &Document) -> (Vec<u32>, bool) {
    let mut pages = Vec::new();
    let was: std::collections::HashMap<u32, &Arc<Page>> = before.pages.iter().map(|p| (p.id, p)).collect();
    for page in after.pages.iter() {
        let changed = match was.get(&page.id) {
            Some(old) if page.shapes.is_same_list_as(&old.shapes) => false,
            Some(old) => {
                let (new_shapes, old_shapes) = differing(&page.shapes, &old.shapes);
                holds_a_part(after, page.id, new_shapes) || holds_a_part(before, page.id, old_shapes)
            }
            None => holds_a_part(after, page.id, page.shapes.iter().enumerate()),
        };
        if changed {
            pages.push(page.id);
        }
    }
    let now: HashSet<u32> = after.pages.iter().map(|p| p.id).collect();
    let gone = before.pages.iter().filter(|p| !now.contains(&p.id)).any(|p| holds_a_part(before, p.id, p.shapes.iter().enumerate()));
    let any = gone || !pages.is_empty();
    (pages, any)
}

/// Follows an edit with the panel's rules: `after` is the copy of the drawing the edit made, `before` the drawing as the edit found it, and `floor` gives, for a
/// page, the `ID` a new shape of it must be above (the rules make no shape). The rules' words go into the command's answer under `follow_notes`. A page the edit did not touch is
/// passed over, and a drawing with nothing to write is left as it is, so that an edit that changed nothing is no step. An error refuses the edit.
///
/// **Limits**: at most 5,000 top-level shapes of a page, 64 enclosures, 4,096 parts and 1,024 symbols are read, and one edit writes at most
/// [`MAX_WRITES`] cells; each Panel Directory holds the whole list, so one edit writes at most [`MAX_DIRECTORY_WRITES`] of them (the next edit writes
/// the rest). A notice says when a limit stopped a rule. A number that is not finite makes a shape no part, and every name is cut to 120 characters.
pub(crate) fn follow(after: &mut Document, before: &Document, _floor: &dyn Fn(u32) -> u32) -> Result<Followed, Problem> {
    let (pages, any) = changed_parts(after, before);
    if !any {
        return Ok(Followed::default());
    }
    // The drawing as the edit left it, to tell after the rules which parts they wrote; kept only when a layer of some page is locked.
    let edited = after.pages.iter().any(|p| crate::draw::layers::has_locked_layer(after, p.id)).then(|| after.clone());
    let mut edits = Edits::new();
    let (mut old_budget, mut budget) = (Budget::new(), Budget::new());
    for page in pages {
        spaces::follow_page(after, before, page, &mut old_budget, &mut budget, &mut edits)?;
    }
    let mut found = survey(after);
    circuits::follow(after, before, &mut found, &mut edits)?;
    // The directory is written from the circuits as the symbols' rules left them.
    directory::follow(after, &found, &mut edits)?;
    if let Some(edited) = edited {
        refuse_locked_writes(before, &edited, after)?;
    }
    let cut = old_budget.cut || budget.cut || found.cut;
    let put_back = edits.put_back;
    Ok(Followed { notes: edits.finish(cut), put_back, ..Followed::default() })
}

/// The rules write no part of a panel on a locked layer: refuses the edit when one they found, in the drawing `before` it, is written by them. `edited` is
/// the drawing as the edit left it and `after` as the rules left it. The Panel Directory is left out: it is the list the rules make of the other parts.
fn refuse_locked_writes(before: &Document, edited: &Document, after: &Document) -> Result<(), Problem> {
    for page in survey(before).pages {
        let found: Vec<u32> = page.parts.parts.iter().filter(|p| p.word != Word::Directory).map(|p| p.id).collect();
        crate::draw::layers::refuse_locked_changes(edited, after, page.id, &found)?;
    }
    Ok(())
}

/// What `panel.inspect` answers for page `only`, or for every page: the enclosures and what their spaces hold, the symbols and the spaces of the breakers they name (on any page), and
/// the parts on a space that another holds. It reads the drawing and writes nothing.
pub fn inspect(doc: &Document, only: Option<u32>) -> Inspection {
    let found = survey(doc);
    let circuits = circuits::circuits(&found);
    let mut out = Inspection { cut: found.cut, ..Inspection::default() };
    for page in found.pages.iter().filter(|page| only.is_none_or(|id| id == page.id)) {
        let by_id: std::collections::HashMap<u32, &enclosure::Part> = page.parts.parts.iter().map(|p| (p.id, p)).collect();
        for grid in &page.parts.grids {
            let mut enclosure = Enclosure { id: grid.id, page: page.id, spaces: grid.spaces, used: Vec::new(), free: Vec::new() };
            for space in 1..=grid.spaces {
                match page.seats.taken.get(&(grid.id, space)).and_then(|id| by_id.get(id)) {
                    Some(part) => enclosure.used.push(Space {
                        space,
                        part: part.id,
                        kind: part.word.word().to_owned(),
                        circuit: part.circuit.clone(),
                        load: part.load.clone(),
                    }),
                    None => enclosure.free.push(space),
                }
            }
            out.enclosures.push(enclosure);
        }
        for part in &page.parts.parts {
            if part.word.is_symbol() {
                let circuit = circuits.get(&circuits::key(&part.circuit)).filter(|_| !part.circuit.is_empty());
                out.symbols.push(Symbol {
                    id: part.id,
                    page: page.id,
                    circuit: part.circuit.clone(),
                    spaces: circuit.map_or_else(Vec::new, |c| c.spaces.clone()),
                    ambiguous: circuit.is_some_and(|c| c.breakers > 1),
                });
            } else if !page.seats.of.contains_key(&part.id)
                && let Some(at) = spaces::aimed(&page.parts, part)
                && let Some((space, holder)) = at.place.spaces().find_map(|s| page.seats.taken.get(&(at.grid, s)).map(|holder| (s, *holder)))
            {
                out.conflicts.push(Conflict { id: part.id, space, taken_by: holder });
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/solutions/panel/tests.rs"]
mod tests;
