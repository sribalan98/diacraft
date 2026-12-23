//! One read of a page for the container commands: the top-level shapes by `ID`, the containers among them, and what a shape's ties and box are.
//!
//! **Only the shapes of one list take part.** A container and its members are shapes of the page: a shape inside a group is not a member, and
//! a group is one shape that may be one. The commands that group shapes read the list inside a group too ([`Page::read_in`]): the ties between two shapes of one group hold there.
//!
//! **The work of a command is one budget** ([`Work`], [`MAX_WORK`] steps), shared by every read of the page the command makes: a shape visited, a tie read, a box measured and a
//! container looked at for each eight a shape is tried against are steps, charged before the work is done. A budget that is spent is an error in words wherever it is met, and
//! never an answer: a box that could not be measured is not "no box", and a container that could not be looked at is not "no container". The
//! budget is the edit's (`Session::edit_if` enters [`EditWork`]), so the reads that `draw::move_each`, the command and the fitting make add up; a library caller outside an
//! edit has one for each read.

mod edit_work;
mod rect;
mod unique;
mod work;

pub(crate) use edit_work::EditWork;
pub(crate) use rect::Rect;
pub(super) use unique::Unique;
pub(super) use work::Work;

use std::cell::{Cell as Counter, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, MAX_SHAPES_PER_PAGE, Owner, RowKey, ShapeRef, ShapeType, SheetRef};

use super::settings::Settings;
use crate::draw::layers::{Layer, Locks};
use crate::draw::ties::{IN_CONTAINER, IN_LIST, LIST_MEMBERS, MAX_TIE_MARKS, MEMBERS, ON_EDGE, Ties};
use crate::draw::{Problem, Reader, units_per_inch};

/// The steps of work one container command may do: a shape visited, a tie read, a box measured are a step each (a box, a few). A page at its cap of shapes and a container that
/// holds all of them are within it; a refusal says so.
pub const MAX_WORK: usize = 8_000_000;

thread_local! {
    /// The budget of the edit that is running on this thread, shared by every [`Work`] made while it runs.
    static EDIT: RefCell<Option<Rc<Counter<usize>>>> = const { RefCell::new(None) };
}

/// The most categories a row is read for.
pub(super) const MAX_CATEGORIES: usize = 32;

/// The bytes of a category row one step of the budget pays for: the words are split and parsed by their bytes.
const CATEGORY_BYTES_PER_STEP: usize = 16;

/// Why the ties of a shape are not read: its `Relationships` formula holds more than a list of calls, or names more shapes than are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Odd {
    NotAList,
    TooMany,
}

/// What a candidate container is, looked at once for the page read: its box, whether it is locked, whether it takes members, whether its ties are a list that can be
/// rewritten, and whether its own list names a locked layer (it is then left as it is).
#[derive(Clone, Copy, Debug)]
pub(super) struct Candidate {
    pub rect: Option<Rect>,
    pub locked: bool,
    pub takes: bool,
    pub usable: bool,
    pub on_locked_layer: bool,
}

/// What a page holds of containers, read once.
pub(super) struct Page<'a> {
    pub(super) doc: &'a Document,
    pub(super) reader: Reader<'a>,
    pub(super) id: u32,
    /// Drawing units to a paper inch.
    pub(super) k: f64,
    /// The path of the shape whose list this is: empty for the page's own list.
    parent: Vec<u32>,
    /// Where each shape of the list is in it, by `ID` (the first of an `ID` the list repeats).
    index: HashMap<u32, usize>,
    /// The `ID`s of the shapes that are containers (typed `Container` or `List`, or holding members), in drawing order.
    pub(super) containers: Vec<u32>,
    container_set: HashSet<u32>,
    pub(super) work: Work,
    candidates: RefCell<HashMap<u32, Candidate>>,
    /// The page's locked layers, read when first asked, and what reading the shapes' lists has cost.
    locks: RefCell<Locks>,
    /// The containers on a locked layer that a command passed over, each once, in the order they were met: what its answer notes.
    passed: RefCell<Unique>,
    /// What each shape's own or inherited `User.msvStructureType` says, for the shapes that say `Container` or `List` (read in the walk of the page).
    typed: HashMap<u32, &'static str>,
    /// What a file's own cells make of the swimlanes of the page, found when first asked and kept for the read.
    pub(super) file: RefCell<super::lists::FileParts>,
}

impl<'a> Page<'a> {
    /// Reads page `page`: one walk of its list, charged. A page with more shapes than the model allows is refused.
    pub(super) fn read(doc: &'a Document, page: u32) -> Result<Page<'a>, Problem> {
        Page::read_in(doc, page, &[])
    }

    /// Reads the list inside the shape at `parent` of page `page` (the page's own when it is empty), as [`Page::read`] reads the page's.
    pub(super) fn read_in(doc: &'a Document, page: u32, parent: &[u32]) -> Result<Page<'a>, Problem> {
        let p = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
        let shapes = if parent.is_empty() {
            &p.shapes
        } else {
            let holder = ShapeRef { owner: Owner::Page(page), path: parent.to_vec() };
            &doc.shape(&holder).ok_or_else(|| Problem::failed("the group went away"))?.children
        };
        if shapes.len() > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        let reader = Reader::new(doc);
        let work = Work::new();
        let mut index: HashMap<u32, usize> = HashMap::with_capacity(shapes.len());
        let mut containers: Vec<u32> = Vec::new();
        let mut typed: HashMap<u32, &'static str> = HashMap::new();
        for (at, shape) in shapes.iter().enumerate() {
            work.charge(1)?;
            index.entry(shape.id).or_insert(at);
            if shape.kind == ShapeType::Guide || index.get(&shape.id) != Some(&at) {
                continue;
            }
            // A shape that has neither a master nor a user row of its own cannot be one: no read of its cells.
            let may = shape.master.is_some() || shape.sheet.sections.iter().any(|s| s.name.as_str() == "User");
            let own_ties = shape.sheet.cell("Relationships").is_some();
            if !may && !own_ties {
                continue;
            }
            work.charge(4)?;
            let path = parent.iter().copied().chain([u32::try_from(at).unwrap_or(u32::MAX)]).collect();
            let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path });
            let kind = typed_container(&reader, &sheet);
            if let Some(kind) = kind {
                typed.insert(shape.id, kind);
            }
            let is = kind.is_some() || (own_ties && Self::reads_members(&reader, &sheet));
            if is {
                containers.push(shape.id);
            }
        }
        let container_set = containers.iter().copied().collect();
        Ok(Page {
            doc,
            reader,
            id: page,
            k: units_per_inch(doc, page),
            parent: parent.to_vec(),
            index,
            containers,
            container_set,
            work,
            candidates: RefCell::new(HashMap::new()),
            locks: RefCell::new(Locks::default()),
            passed: RefCell::new(Unique::new()),
            typed,
            file: RefCell::new(super::lists::FileParts::default()),
        })
    }

    /// What the shape's `User.msvStructureType` says, `Container` or `List`, read in the walk of the page: `None` for any other value, or none.
    pub(super) fn typed(&self, id: u32) -> Option<&'static str> {
        self.typed.get(&id).copied()
    }

    fn reads_members(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
        let found = reader.resolver().resolve(sheet, &CellAddr::direct("Relationships"));
        Ties::of_cell(found.and_then(|f| f.formula.cell)).lists_members()
    }

    /// Whether the list has a shape with this `ID`.
    pub(super) fn has(&self, id: u32) -> bool {
        self.index.contains_key(&id)
    }

    /// The place of the shape in the page's list.
    pub(super) fn at(&self, id: u32) -> Option<usize> {
        self.index.get(&id).copied()
    }

    pub(super) fn shape_ref(&self, id: u32) -> Option<ShapeRef> {
        let at = u32::try_from(self.at(id)?).ok()?;
        Some(ShapeRef { owner: Owner::Page(self.id), path: self.parent.iter().copied().chain([at]).collect() })
    }

    pub(super) fn sheet(&self, id: u32) -> Option<SheetRef> {
        self.shape_ref(id).map(SheetRef::Shape)
    }

    /// Whether the shape is a container (typed `Container` or `List`, or holding members).
    pub(super) fn is_container(&self, id: u32) -> bool {
        self.container_set.contains(&id)
    }

    /// The categories a `User` row of the shape `id` names ([`category_words`]); a row it lacks, an empty one or a number names none. The read is charged by the row's bytes.
    pub(super) fn categories(&self, id: u32, row: &str) -> Result<Vec<String>, Problem> {
        let Some(sheet) = self.sheet(id) else { return Ok(Vec::new()) };
        categories_of(&self.reader, &self.work, &sheet, row)
    }

    /// Whether the structure `id` takes the shape `member` by the categories each names (S-R7 saw an ordinary shape
    /// refused by a list that requires a category, and taken by a container and a list that require none): a shape that says `DoNotContain` joins none; one that names none of the
    /// categories a structure requires (its `msvSDListRequiredCategories` for a list, `msvSDContainerRequiredCategories` for a container), or one it excludes, is not taken by it.
    pub(super) fn admits(&self, id: u32, member: u32) -> Result<bool, Problem> {
        let own = self.categories(member, "msvShapeCategories")?;
        let names = |words: &[String]| words.iter().any(|word| own.iter().any(|o| o.eq_ignore_ascii_case(word)));
        if own.iter().any(|o| o.eq_ignore_ascii_case("DoNotContain")) {
            return Ok(false);
        }
        let (required, excluded) = match self.typed(id) {
            Some("List") => ("msvSDListRequiredCategories", "msvSDListExcludedCategories"),
            _ => ("msvSDContainerRequiredCategories", "msvSDContainerExcludedCategories"),
        };
        let required = self.categories(id, required)?;
        if !required.is_empty() && !names(&required) {
            return Ok(false);
        }
        Ok(!names(&self.categories(id, excluded)?))
    }

    /// Whether the shape is a container that takes new members: typed `Container` (a list holds the members it is given as a sequence: a classifier list takes its own by `items`' steps, the lanes' by `swimlane.insert`), and
    /// not a phase (a phase is a band across the lanes, and a shape dropped over it goes to the lane under it).
    pub(super) fn takes_members(&self, id: u32) -> Result<bool, Problem> {
        self.work.charge(2)?;
        Ok(self.typed(id) == Some("Container") && super::lists::role(self, id)? != super::lists::Role::Phase)
    }

    /// The ties of a shape: `Err(Odd)` inside when its `Relationships` formula is not a plain list of calls. The formula's length is charged before it is read.
    fn read_ties(&self, id: u32) -> Result<Result<Ties, Odd>, Problem> {
        self.work.charge(2)?;
        let Some(sheet) = self.sheet(id) else { return Ok(Ok(Ties::default())) };
        let found = self.reader.resolver().resolve(&sheet, &CellAddr::direct("Relationships"));
        let cell = found.and_then(|f| f.formula.cell);
        if let Some(FormulaSlot::Local(formula)) = cell.map(|c| &c.formula) {
            self.work.charge(formula.source.len() / 16)?;
        }
        let ties = Ties::of_cell(cell);
        self.work.charge(ties.named() / 4)?;
        Ok(if !ties.is_plain() {
            Err(Odd::NotAList)
        } else if ties.truncated {
            Err(Odd::TooMany)
        } else {
            Ok(ties)
        })
    }

    /// The ties of a shape on the page: none when it has none; refused in words when its `Relationships` formula is not a plain list of calls (for a command that would
    /// rewrite them).
    pub(super) fn ties(&self, id: u32) -> Result<Ties, Problem> {
        self.read_ties(id)?.map_err(|odd| match odd {
            Odd::NotAList => Problem::failed(format!(
                "the `Relationships` cell of shape {id} is not a list of ties (a SUM of DEPENDSON calls), and a container command does not rewrite a formula it does not understand"
            )),
            Odd::TooMany => Problem::failed(format!(
                "the `Relationships` cell of shape {id} names more than {MAX_TIE_MARKS} shapes, which is more than DiaCraft reads or rewrites: take some away first"
            )),
        })
    }

    /// Whether the shape's ties can be read and rewritten. An automatic step (a move's membership, a fit) skips a shape that has none it understands, and says nothing.
    pub(super) fn usable(&self, id: u32) -> Result<bool, Problem> {
        Ok(self.read_ties(id)?.is_ok())
    }

    /// The ties of a shape when they can be read and rewritten, `None` when they cannot: what a walk of membership reads, which names nobody for such a shape.
    pub(super) fn plain_ties(&self, id: u32) -> Result<Option<Ties>, Problem> {
        Ok(self.read_ties(id)?.ok())
    }

    /// Whether the shape sits on an edge of the container (codes 7 to 10): a shape whose ties are not a list does not.
    pub(super) fn attached(&self, member: u32, container: u32) -> Result<bool, Problem> {
        Ok(self.read_ties(member)?.is_ok_and(|t| t.ids_on_edge(container)))
    }

    /// The containers a shape is in, among the shapes of the page: its direct ties of kind 4, and the edges it sits on (7 to 10). A shape whose ties are not a list is in none.
    pub(super) fn containers_of(&self, id: u32) -> Result<Vec<u32>, Problem> {
        let Ok(ties) = self.read_ties(id)? else { return Ok(Vec::new()) };
        let mut out = Unique::new();
        for code in std::iter::once(IN_CONTAINER).chain(ON_EDGE) {
            for c in ties.ids(code) {
                if c != id && self.has(c) {
                    out.push(c);
                }
            }
        }
        Ok(out.into_vec())
    }

    /// The members of a container that are shapes of the page, in the order the container lists them. A container whose ties are not a list holds none.
    pub(super) fn members_of(&self, id: u32) -> Result<Vec<u32>, Problem> {
        let Ok(ties) = self.read_ties(id)? else { return Ok(Vec::new()) };
        Ok(ties.ids(MEMBERS).into_iter().filter(|m| *m != id && self.has(*m)).collect())
    }

    /// What a shape holds as a whole: the shapes of a container's list of members (code 1) and then those of a list's (code 2), each once, in the order the shape names them.
    pub(super) fn parts_of(&self, id: u32) -> Result<Vec<u32>, Problem> {
        let Ok(ties) = self.read_ties(id)? else { return Ok(Vec::new()) };
        // Each is named once: a shape that a container and a list both name is one member (a set and not a search of the list; the probes `Unique` counts are for the listings of a container's members).
        let mut seen: HashSet<u32> = HashSet::new();
        let mut out: Vec<u32> = Vec::new();
        for code in [MEMBERS, LIST_MEMBERS] {
            for m in ties.ids(code) {
                if m != id && self.has(m) && seen.insert(m) {
                    out.push(m);
                }
            }
        }
        Ok(out)
    }

    /// The members of a list (code 2), in the order the list names them: the shapes of the page. A shape whose ties are not a list holds none.
    pub(super) fn list_members_of(&self, id: u32) -> Result<Vec<u32>, Problem> {
        let Ok(ties) = self.read_ties(id)? else { return Ok(Vec::new()) };
        Ok(ties.ids(LIST_MEMBERS).into_iter().filter(|m| *m != id && self.has(*m)).collect())
    }

    /// The list that holds a shape (code 5): the first one the shape names that is a shape of the page.
    pub(super) fn list_of(&self, id: u32) -> Result<Option<u32>, Problem> {
        let Ok(ties) = self.read_ties(id)? else { return Ok(None) };
        Ok(ties.ids(IN_LIST).into_iter().find(|l| *l != id && self.has(*l)))
    }

    /// The box a shape's box is on the page. `None` for a shape with no box or one that is not finite; an error when the budget cannot pay for measuring it.
    pub(super) fn bounds(&self, id: u32) -> Result<Option<Rect>, Problem> {
        self.work.charge(8)?;
        let Some(at) = self.shape_ref(id) else { return Ok(None) };
        let sheet = SheetRef::Shape(at.clone());
        let points: Vec<(f64, f64)> = if self.reader.is_one_d(&sheet) {
            let n = |name: &str| self.reader.number(&sheet, name);
            vec![self.reader.parent_to_page(&at, (n("BeginX"), n("BeginY"))), self.reader.parent_to_page(&at, (n("EndX"), n("EndY")))]
        } else {
            self.reader.corners(&at).to_vec()
        };
        if !points.iter().all(|(x, y)| x.is_finite() && y.is_finite()) {
            return Ok(None);
        }
        let Some(first) = points.first().copied() else { return Ok(None) };
        let mut r = Rect { x0: first.0, y0: first.1, x1: first.0, y1: first.1 };
        for (x, y) in points {
            r = r.union(Rect { x0: x, y0: y, x1: x, y1: y });
        }
        Ok(Some(r))
    }

    /// What the container `id` is as a place to put a shape in: looked at once, charged once, and remembered for the rest of the read.
    pub(super) fn candidate(&self, id: u32) -> Result<Candidate, Problem> {
        if let Some(known) = self.candidates.borrow().get(&id) {
            return Ok(*known);
        }
        let found = Candidate {
            rect: self.bounds(id)?,
            locked: Settings::read(self, id)?.locked,
            takes: self.takes_members(id)?,
            usable: self.usable(id)?,
            on_locked_layer: self.locked_layer(id)?.is_some(),
        };
        self.candidates.borrow_mut().insert(id, found);
        Ok(found)
    }

    /// The first locked layer the shape `id`'s own list names, `None` when it names none: the page's table is read once for the page read, and each list read is
    /// charged a step and its bytes to one budget ([`Locks`]).
    pub(super) fn locked_layer(&self, id: u32) -> Result<Option<Layer>, Problem> {
        let Some(at) = self.shape_ref(id) else { return Ok(None) };
        let Some(shape) = self.doc.shape(&at) else { return Ok(None) };
        self.work.charge(1)?;
        self.locks.borrow_mut().of(self.reader.worked(), self.id, shape, || SheetRef::Shape(at.clone()))
    }

    /// Whether the shape `id` is on a locked layer ([`Page::locked_layer`]).
    pub(super) fn on_locked_layer(&self, id: u32) -> Result<bool, Problem> {
        Ok(self.locked_layer(id)?.is_some())
    }

    /// Notes that a command passed over the container `id`, which is on a locked layer.
    pub(super) fn pass_over(&self, id: u32) {
        self.passed.borrow_mut().push(id);
    }

    /// The containers on a locked layer that the command passed over in this read, each once, in the order they were met.
    pub(super) fn passed_over(&self) -> Vec<u32> {
        std::mem::take(&mut *self.passed.borrow_mut()).into_vec()
    }

    /// The shapes inside the containers `ids`, nested ones too: every shape a container or a list holds, and what those hold, each once, in the order they are found. A container among
    /// `ids` is not listed again, and a shape that holds one of its own containers (a cycle in a file) stops the walk there.
    pub(super) fn contents(&self, ids: &[u32]) -> Result<Vec<u32>, Problem> {
        let mut seen: HashSet<u32> = ids.iter().copied().collect();
        let mut out = Unique::new();
        let mut queue: Vec<u32> = ids.iter().rev().copied().collect();
        while let Some(next) = queue.pop() {
            for member in self.parts_of(next)? {
                self.work.charge(1)?;
                if seen.insert(member) {
                    out.push(member);
                    queue.push(member);
                }
            }
        }
        Ok(out.into_vec())
    }
}

/// The text of a `User` row of the sheet: `None` for a row it lacks or one with no value.
fn category_text(reader: &Reader<'_>, sheet: &SheetRef, row: &str) -> Option<String> {
    let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    reader.worked().text_of(sheet, &addr, &found)
}

/// The words of a category row: its `;`-separated words that are no number, at most [`MAX_CATEGORIES`] of them, and `DoNotContain` after those if it comes later (a shape that says it
/// joins no container however long its list).
fn category_words(text: &str) -> Vec<String> {
    let mut words = text.split(';').map(str::trim).filter(|word| !word.is_empty() && word.parse::<f64>().is_err());
    let mut out: Vec<String> = words.by_ref().take(MAX_CATEGORIES).map(str::to_owned).collect();
    out.extend(words.find(|word| word.eq_ignore_ascii_case("DoNotContain")).map(str::to_owned));
    out
}

/// The categories a `User` row of the sheet names ([`category_words`]); a row it lacks, an empty one or a number names none. The read is charged by the row's bytes.
pub(super) fn categories_of(reader: &Reader<'_>, work: &Work, sheet: &SheetRef, row: &str) -> Result<Vec<String>, Problem> {
    work.charge(1)?;
    let Some(text) = category_text(reader, sheet, row) else { return Ok(Vec::new()) };
    work.charge(text.len() / CATEGORY_BYTES_PER_STEP)?;
    Ok(category_words(&text))
}

/// Whether a shape's own or inherited `User.msvStructureType` says `Container` or `List`.
pub(super) fn typed_container(reader: &Reader<'_>, sheet: &SheetRef) -> Option<&'static str> {
    let addr = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    // A cell that holds a formula and no saved value is what the formula works out to, as the picture reads it.
    let text = reader.worked().text_of(sheet, &addr, &found)?.trim().to_owned();
    match text.as_str() {
        "Container" => Some("Container"),
        "List" => Some("List"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/container/page/tests.rs"]
mod tests;
