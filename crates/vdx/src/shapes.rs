//! The shapes of a page or a master: their names, their ties to a master, their members, text and picture.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Connect, Connects, FormulaSlot, MAX_SHAPES_PER_PAGE, RawAttrs, Shape, ShapeList, ShapeType, Sheet};
use diacraft_sheetxml::model::cost::push_bytes;
use diacraft_sheetxml::price::{POINTER_BYTES, SHEET_BYTES, arc_str, block};

use crate::error::Error;
use crate::ns::Scope;
use crate::reader::Reader;
use crate::report::{CONNECT_INVALID, ELEMENT_UNKNOWN, GLUE_UNSET, INSTANCE_SPARSE, MASTER_MISSING};
use crate::sheet::SheetRows;
use crate::text::TextRows;
use crate::values::{flag, text_of, whole};

/// What a later shape asks of a shape of a master.
#[derive(Clone, Debug, Default)]
pub(crate) struct Member {
    rows: Arc<SheetRows>,
    /// Whether it shows a picture, which a shape that stands for it then shows too.
    picture: bool,
}

/// A master as its instances need it.
#[derive(Debug, Default)]
pub(crate) struct MasterShapes {
    /// What a summary calls the master.
    pub name: String,
    /// Its shapes, nested ones too.
    pub members: HashMap<u32, Member>,
    /// Its shapes at the top.
    pub top: Vec<u32>,
}

/// The master a shape's members stand for shapes of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Under {
    /// No shape above has a master.
    Nothing,
    /// A shape above names a master the file does not have, which is counted there.
    Missing,
    Master(u32),
    /// The shapes of a master, which have no master themselves.
    InMaster,
}

/// What the shapes of one page or master come to, beside the shapes.
#[derive(Default)]
pub(crate) struct Part {
    /// Every shape, with what a connection or an instance asks of it.
    pub shapes: HashMap<u32, Noticed>,
    count: usize,
}

/// What is kept of a shape while its page or master is read.
pub(crate) struct Noticed {
    pub member: Member,
    name: String,
    /// Whether its begin and its end each have a formula that glues them.
    glued: [bool; 2],
}

/// One shape's place: the levels above it, its siblings before it, and the master its ties are to.
#[derive(Clone, Copy)]
struct Place {
    depth: usize,
    before: usize,
    under: Under,
}

/// A shape's ties to a master, as the model holds them.
#[derive(Clone, Copy)]
struct Tie {
    master: Option<u32>,
    master_shape: Option<u32>,
    /// What its members stand for shapes of.
    below: Under,
    /// The master and the shape of it that this one stands for.
    stands_for: Option<(u32, u32)>,
}

impl MasterShapes {
    /// The shapes an instance lists when it lists them all: everything below the one shape the instance stands for, or every shape of a master that has
    /// several at the top, for which an instance is a group made for it.
    fn expected(&self) -> usize {
        if self.top.len() == 1 { self.members.len().saturating_sub(1) } else { self.members.len() }
    }
}

impl Reader<'_> {
    /// Reads the shapes of `el`, a `Shapes` element at `depth`, after those in `into`.
    pub(crate) fn shapes(
        &mut self,
        part: &mut Part,
        el: &El,
        sc: &Scope,
        depth: usize,
        under: Under,
        into: &mut Vec<Arc<Shape>>,
    ) -> Result<(), Error> {
        for child in el.elements() {
            let Some(inside) = self.ours(sc, child, "Shape")? else { continue };
            // A member the instance deletes is no shape of the new drawing.
            if flag(child, "Del") {
                continue;
            }
            let place = Place { depth, before: into.len(), under };
            let shape = self.shape(part, child, &inside, place)?;
            into.push(Arc::new(shape));
        }
        Ok(())
    }

    fn shape(&mut self, part: &mut Part, el: &El, sc: &Scope, place: Place) -> Result<Shape, Error> {
        self.admit(part, place)?;
        let id = match el.attr("ID").and_then(whole) {
            Some(id) => id,
            None => {
                self.notes.bad_value("ID", el.attr("ID").unwrap_or_default());
                0
            }
        };
        let names = [el.attr("Name"), el.attr("NameU")];
        let strings = names.iter().flatten().fold(0u64, |sum, name| sum.saturating_add(arc_str(name.len())));
        self.sheets.take_bytes(
            block(std::mem::size_of::<Shape>())
                .saturating_add(SHEET_BYTES)
                .saturating_add(push_bytes(place.before, POINTER_BYTES))
                .saturating_add(block(std::mem::size_of::<(u32, Noticed)>()).saturating_mul(2))
                .saturating_add(strings),
        )?;
        let tie = self.tie(el, place.under);
        let owner: String = names[1].or(names[0]).map_or_else(|| format!("{id}"), |name| name.chars().take(60).collect());
        let (sheet, rows) = self.sheet(el, sc)?;
        let rows = Arc::new(rows);
        let mut children = Vec::new();
        let mut text = None;
        let mut foreign = None;
        for child in el.elements() {
            let (inside, space) = crate::ns::enter(sc, child)?;
            if space != crate::ns::Space::Core {
                continue;
            }
            match child.local() {
                // Two lists of members are read as one: none of them is lost.
                "Shapes" => self.shapes(part, child, &inside, place.depth.saturating_add(1), tie.below, &mut children)?,
                "Text" if text.is_none() => {
                    let master = self.member(tie.stands_for).map(|member| Arc::clone(&member.rows));
                    let made = self.text(child, &inside, TextRows { own: &rows, master: master.as_deref() }, &owner)?;
                    text = Some(Arc::new(made));
                }
                "ForeignData" if foreign.is_none() && el.attr("Type") == Some("Foreign") => foreign = Some(self.picture(child)?),
                "Text" | "ForeignData" => self.notes.note(ELEMENT_UNKNOWN, child.local()),
                "Data1" | "Data2" | "Data3" if !text_of(child).is_empty() => self.notes.note(ELEMENT_UNKNOWN, child.local()),
                _ => {}
            }
        }
        let kind = self.kind_of(el, !children.is_empty(), tie);
        // A picture is the shape's own, or the one of the master's shape it stands for. With neither there is none to show: the frame, the cells and the text stay.
        let shown = match &foreign {
            Some(picture) => picture.is_some(),
            None => self.member(tie.stands_for).is_some_and(|member| member.picture),
        };
        let kind = if kind == ShapeType::Foreign && !shown { ShapeType::Shape } else { kind };
        let mut raw = RawAttrs::new();
        self.keep_attributes(el, &["UniqueID"], &mut raw)?;
        let member = Member { rows, picture: kind == ShapeType::Foreign };
        part.shapes.entry(id).or_insert_with(|| Noticed { member, name: owner, glued: glued(&sheet) });
        let [name, name_u] = names.map(|name| name.map(Arc::from));
        Ok(Shape {
            id,
            name,
            name_u,
            kind,
            master: tie.master,
            master_shape: tie.master_shape,
            text,
            foreign: foreign.flatten().map(Arc::new),
            children: ShapeList::from_vec(children),
            sheet: Arc::new(sheet),
            raw,
            ..Shape::default()
        })
    }

    /// Counts one more shape, before anything is made for it.
    fn admit(&mut self, part: &mut Part, place: Place) -> Result<(), Error> {
        if place.depth > self.limits.group_depth {
            return Err(Error::TooMuch { what: "groups inside one another", most: self.limits.group_depth as u64 });
        }
        if self.shapes_left == 0 {
            return Err(Error::TooMuch { what: "shapes", most: self.limits.shapes as u64 });
        }
        if part.count >= MAX_SHAPES_PER_PAGE {
            return Err(Error::TooMuch { what: "shapes on one page", most: MAX_SHAPES_PER_PAGE as u64 });
        }
        self.shapes_left = self.shapes_left.saturating_sub(1);
        part.count = part.count.saturating_add(1);
        self.sheets.take_items(1)?;
        Ok(())
    }

    /// The shape a tie to a master stands for.
    fn member(&self, stands_for: Option<(u32, u32)>) -> Option<&Member> {
        let (master, shape) = stands_for?;
        self.masters.get(&master)?.members.get(&shape)
    }

    /// What `Master` and `MasterShape` say of a shape: a number that names nothing is dropped and counted, and the shape is a plain one.
    fn tie(&mut self, el: &El, under: Under) -> Tie {
        let plain = Tie { master: None, master_shape: None, below: under, stands_for: None };
        if under == Under::InMaster {
            return plain;
        }
        if let Some(written) = el.attr("Master") {
            let Some((id, held)) = whole(written).and_then(|id| self.masters.get(&id).map(|held| (id, held))) else {
                self.notes.note(MASTER_MISSING, written);
                return Tie { below: Under::Missing, ..plain };
            };
            let stands_for = if let [only] = held.top.as_slice() { Some((id, *only)) } else { None };
            let (expected, name) = (held.expected(), &held.name);
            // Asked by the number listed, and not by which: one that names no shape of the master is counted by itself.
            if listed(el, expected) < expected {
                self.notes.note(INSTANCE_SPARSE, name);
            }
            return Tie { master: Some(id), master_shape: None, below: Under::Master(id), stands_for };
        }
        let Some(written) = el.attr("MasterShape") else { return plain };
        let found = match under {
            Under::Master(master) => whole(written)
                .filter(|shape| self.masters.get(&master).is_some_and(|held| held.members.contains_key(shape)))
                .map(|shape| (master, shape)),
            _ => None,
        };
        match found {
            Some((_, shape)) => Tie { master_shape: Some(shape), stands_for: found, ..plain },
            None => {
                // Under a master the file does not have, the shape that names it is counted, and not each of its members again.
                if under != Under::Missing {
                    self.notes.note(MASTER_MISSING, written);
                }
                plain
            }
        }
    }

    /// The type of a shape: its word, or what it holds where the word is none of the four. An instance of a master with several shapes at the top is
    /// the group made for it.
    fn kind_of(&mut self, el: &El, has_members: bool, tie: Tie) -> ShapeType {
        let word = el.attr("Type");
        match ShapeType::read(word) {
            ShapeType::Unspecified | ShapeType::Other(_) => {
                if let Some(word) = word {
                    self.notes.bad_value("Type", word);
                }
                let several = tie.master.and_then(|id| self.masters.get(&id)).is_some_and(|held| held.top.len() > 1);
                if has_members || several { ShapeType::Group } else { ShapeType::Shape }
            }
            kind => kind,
        }
    }

    /// Reads `Connects` into `into`: a connection that names a shape the page does not have is counted and left out, and an end that no formula glues is
    /// counted once.
    pub(crate) fn connects(&mut self, part: &Part, el: &El, sc: &Scope, into: &mut Vec<Connect>) -> Result<(), Error> {
        let mut unset: HashSet<(u32, usize)> = HashSet::new();
        for child in el.elements() {
            let Some(_) = self.ours(sc, child, "Connect")? else { continue };
            let (from, to) = (child.attr("FromSheet").unwrap_or_default(), child.attr("ToSheet").unwrap_or_default());
            let shape = |written: &str| whole(written).filter(|id| part.shapes.contains_key(id));
            let (Some(from_sheet), Some(to_sheet)) = (shape(from), shape(to)) else {
                let short = |text: &str| text.chars().take(16).collect::<String>();
                self.notes.note(CONNECT_INVALID, &format!("FromSheet={} ToSheet={}", short(from), short(to)));
                continue;
            };
            let cells = [child.attr("FromCell"), child.attr("ToCell")];
            let strings = cells.iter().flatten().fold(0u64, |sum, cell| sum.saturating_add(arc_str(cell.len())));
            self.sheets.take_items(1)?;
            self.sheets.take_bytes(push_bytes(into.len(), std::mem::size_of::<Connect>()).saturating_add(strings))?;
            let [from_cell, to_cell] = cells.map(|cell| cell.map(Arc::from));
            let from_part = child.attr("FromPart").and_then(whole);
            let to_part = child.attr("ToPart").and_then(whole);
            let connect = Connect { from_sheet, from_cell, from_part, to_sheet, to_cell, to_part, ..Connect::default() };
            if let Some(end) = end_of(&connect)
                && let Some(noticed) = part.shapes.get(&from_sheet)
                && noticed.glued.get(end) == Some(&false)
                && unset.insert((from_sheet, end))
            {
                self.notes.note(GLUE_UNSET, &noticed.name);
            }
            into.push(connect);
        }
        Ok(())
    }

    /// A list of connections as the model shares it.
    pub(crate) fn connects_of(list: Vec<Connect>) -> Connects {
        Connects::from_vec(list)
    }
}

/// The shapes `el` lists below it, deleted ones too, counted no further than `most`.
fn listed(el: &El, most: usize) -> usize {
    let mut count = 0usize;
    let mut stack: Vec<&El> = vec![el];
    while let Some(next) = stack.pop() {
        for list in next.children_named("Shapes") {
            for shape in list.children_named("Shape") {
                count = count.saturating_add(1);
                if count >= most {
                    return count;
                }
                stack.push(shape);
            }
        }
    }
    count
}

/// The end of a 1-D shape a connection is from: 0 for its begin, 1 for its end, by the cell named or else by the part number.
fn end_of(connect: &Connect) -> Option<usize> {
    match connect.from_cell.as_deref() {
        Some("BeginX" | "BeginY") => Some(0),
        Some("EndX" | "EndY") => Some(1),
        Some(_) => None,
        None => match connect.from_part? {
            7..=9 => Some(0),
            10..=12 => Some(1),
            _ => None,
        },
    }
}

/// Whether each end of a 1-D shape is placed by a formula that glues it, or takes its master's.
fn glued(sheet: &Sheet) -> [bool; 2] {
    let by_formula = |name: &str| {
        sheet.cell(name).is_some_and(|cell| match &cell.formula {
            FormulaSlot::Local(formula) => {
                let source = formula.source.to_ascii_uppercase();
                source.contains("PAR(") || source.contains("GLUE(")
            }
            FormulaSlot::Inherit => true,
            _ => false,
        })
    };
    [by_formula("BeginX") || by_formula("BeginY"), by_formula("EndX") || by_formula("EndY")]
}
