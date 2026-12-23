//! Where the name of a placeholder is found: in the cell's own properties, then in each
//! ancestor's up to the page's root cell, then in the file's `vars`, and last among the names draw.io predefines.
//!
//! **The properties come first**, so that a property that is called `page` or `id` is what a person who wrote it meant; the predefined names are the answer for a name no property has.
//! A name found in the text's own cell is a field of the shape (the caller makes the row `Prop.<row>`), and every other find is a text, copied at import.
//!
//! **Work.** A lookup is charged its name (its bytes, which the hash and the one compare that confirms a find walk) and one step for each cell it looks in, before it looks. A cell's properties
//! are found by **the hash of their names**, in an index made once for the cell and the page and charged by the bytes of the names it hashes, so that a wrapper of 300,000 properties asked
//! 300,000 names is a hash each and not a search that compares names byte by byte. A name longer than [`MAX_NAME_BYTES`] is found nowhere: no label of a read holds one. The walk up the
//! parents stops at the model's depth, which the reader of the cells already holds the chain to, so a hostile chain is 200 steps a name and the caller keeps each name's answer for the label.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::hash::{BuildHasher, RandomState};

use crate::error::DrawioError;
use crate::limits::MAX_CELL_DEPTH;
use crate::read::cells::{Cell, CellId, Graph};
use crate::report::{Reading, Unit};

/// The longest name of a property that a placeholder can name, in bytes: past it a property is never found by name (its row is made all the same), so that no compare of two names costs
/// more than this.
pub(in crate::model) const MAX_NAME_BYTES: usize = 4_096;

/// The most steps up the parents one lookup takes: the depth the cells are held to, and the layer and the root above them.
const MAX_UP: usize = MAX_CELL_DEPTH + 4;

/// The most bytes of a cell's id that `%id%` copies.
const MAX_ID_BYTES: usize = 4_096;

/// What the name of a placeholder stands for.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::model) enum Found<'a> {
    /// The text's own cell holds a property of this name, at this place among its properties: the shape has a row for it, and the placeholder is a field of it.
    Own(usize),
    /// A property of an ancestor, of the page's root cell or of the file: its value, to be copied.
    Text(&'a str),
    /// `%id%`, `%width%` and `%height%`: made from the cell, to be copied.
    Made(String),
    /// `%page%`: the page's name, a field.
    PageName,
    /// `%pagenumber%`: the page's place among the pages, a field.
    PageNumber,
    /// `%pagecount%`: how many pages the drawing has, a field.
    PageCount,
    /// `%filename%`: the name of the drawing's file, a field.
    FileName,
    /// `%date%`, `%time%` and `%timestamp%`: a text that needs a clock, which a read does not have.
    Clock,
    /// Nothing has this name.
    Nowhere,
}

/// The cell a lookup starts from and what it can see.
pub(in crate::model) struct Ask<'a> {
    pub(in crate::model) graph: &'a Graph,
    pub(in crate::model) vars: &'a [(String, String)],
    /// The cell whose label is read, as the file has it.
    pub(in crate::model) cell: &'a Cell,
    pub(in crate::model) cid: CellId,
    /// The cell is the shape being made: its properties are the shape's rows, and a placeholder that names one is a field. Else its properties are copied like an ancestor's.
    pub(in crate::model) own: bool,
}

/// The indexes of property lists by name, for the page being read and for the file's `vars`.
#[derive(Default)]
pub(in crate::model) struct Lookups {
    /// By the index of the cell in the page's list.
    cells: HashMap<usize, Index>,
    /// The same for the file's `vars`, made once.
    vars: Option<Index>,
    /// The hasher of the names: its keys are the process's own, so that no file can make names that collide.
    state: RandomState,
}

/// The places of a property list's names: the first property of each hash of a name.
type Index = HashMap<u64, u32>;

impl Lookups {
    /// Forgets the indexes of the page that was read: the next page's cells are other cells.
    pub(in crate::model) fn new_page(&mut self) {
        self.cells.clear();
    }

    /// The place of the property asked for (its name and its hash) in the properties of the cell at `key`, making the cell's index on the first ask.
    fn in_cell(
        &mut self,
        reading: &mut Reading<'_>,
        key: usize,
        props: &[(String, String)],
        asked: (&str, u64),
    ) -> Result<Option<usize>, DrawioError> {
        let at = match self.cells.entry(key) {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(room) => room.insert(index(reading, props, &self.state)?),
        };
        search(reading, at, props, asked)
    }

    /// The place of the property asked for among the file's `vars`.
    fn in_vars(&mut self, reading: &mut Reading<'_>, vars: &[(String, String)], asked: (&str, u64)) -> Result<Option<usize>, DrawioError> {
        if self.vars.is_none() {
            self.vars = Some(index(reading, vars, &self.state)?);
        }
        match &self.vars {
            Some(at) => search(reading, at, vars, asked),
            None => Ok(None),
        }
    }

    /// What `name` stands for, seen from the cell `ask` names: its own properties, the ancestors', the page's root cell's, the file's, and then the predefined names. Charged before it looks.
    pub(in crate::model) fn find<'a>(&mut self, reading: &mut Reading<'_>, ask: &Ask<'a>, name: &str) -> Result<Found<'a>, DrawioError> {
        reading.charge(Unit::LabelSteps, u64::try_from(name.len()).unwrap_or(u64::MAX).saturating_add(1))?;
        if name.len() <= MAX_NAME_BYTES {
            // The name is hashed once, whatever the number of cells it is looked for in.
            let asked = (name, self.state.hash_one(name));
            let (mut at, mut up) = (Some(ask.cid), 0usize);
            while let Some(id) = at {
                if up > MAX_UP {
                    break;
                }
                up += 1;
                reading.charge(Unit::LabelSteps, 1)?;
                let Some(cell) = ask.graph.cell(id) else { break };
                if let Some(user) = cell.user.as_deref().filter(|u| !u.props.is_empty())
                    && let Some(i) = self.in_cell(reading, id.index(), &user.props, asked)?
                {
                    let value = user.props.get(i).map_or("", |p| p.1.as_str());
                    return Ok(if ask.own && id == ask.cid { Found::Own(i) } else { Found::Text(value) });
                }
                at = cell.parent;
            }
            if !ask.vars.is_empty()
                && let Some(i) = self.in_vars(reading, ask.vars, asked)?
            {
                return Ok(Found::Text(ask.vars.get(i).map_or("", |p| p.1.as_str())));
            }
        }
        Ok(predefined(ask, name))
    }
}

/// The index of a property list: the first position of each hash of a name that is short enough. Charged by the properties and the bytes of the names it hashes before it is made, which is
/// all of its work: no name is compared with another.
fn index(reading: &mut Reading<'_>, props: &[(String, String)], state: &RandomState) -> Result<Index, DrawioError> {
    let bytes: u64 = props.iter().map(|p| u64::try_from(p.0.len().min(MAX_NAME_BYTES)).unwrap_or(u64::MAX)).sum();
    reading.charge(Unit::LabelSteps, u64::try_from(props.len()).unwrap_or(u64::MAX).saturating_add(bytes))?;
    let mut at: Index = HashMap::new();
    at.try_reserve(props.len()).map_err(|_| DrawioError::out_of_memory())?;
    for (i, (name, _)) in props.iter().enumerate() {
        if name.len() <= MAX_NAME_BYTES
            && let Ok(i) = u32::try_from(i)
        {
            at.entry(state.hash_one(name.as_str())).or_insert(i);
        }
    }
    Ok(at)
}

/// The place of the property `name` in `props`, by `hash`, the hash of the name (made once for the name, and not once for each cell the lookup passes): the first of that name. One compare
/// confirms a find, as long as the name, which the lookup was charged for.
fn search(reading: &mut Reading<'_>, index: &Index, props: &[(String, String)], (name, hash): (&str, u64)) -> Result<Option<usize>, DrawioError> {
    reading.charge(Unit::LabelSteps, 1)?;
    let found = index.get(&hash).and_then(|i| usize::try_from(*i).ok());
    Ok(found.filter(|i| props.get(*i).is_some_and(|p| p.0 == name)))
}

/// A number of px as text: the shortest that reads back as it.
fn px_text(n: f64) -> String {
    if n.is_finite() { format!("{n}") } else { "0".to_owned() }
}

/// A prefix of `text` of at most `max` bytes, cut where a character ends.
pub(in crate::model) fn cut(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text.get(..end).unwrap_or("")
}

/// The names draw.io predefines, for a name no property has.
fn predefined<'a>(ask: &Ask<'a>, name: &str) -> Found<'a> {
    let size = |pick: fn(&crate::read::geom::Geometry) -> f64| ask.cell.geometry.as_deref().map_or(0.0, pick);
    match name {
        "id" => Found::Made(cut(&ask.cell.id, MAX_ID_BYTES).to_owned()),
        "width" => Found::Made(px_text(size(|g| g.width))),
        "height" => Found::Made(px_text(size(|g| g.height))),
        "page" => Found::PageName,
        "pagenumber" => Found::PageNumber,
        "pagecount" => Found::PageCount,
        "filename" => Found::FileName,
        "date" | "time" | "timestamp" => Found::Clock,
        _ => Found::Nowhere,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/contents/lookup/tests.rs"]
mod tests;
