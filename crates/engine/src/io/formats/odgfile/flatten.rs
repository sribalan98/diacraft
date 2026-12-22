//! The copy of the drawing an `.odg` save hands the writer: **each shape the file does not hold yet is flattened to what a new shape of an `.odg`
//! is**, and the engine's model is not changed. What a flattened shape holds, what is carried and what is said are in `docs/commands/file.md`.
//!
//! The writer writes a new shape as a native element, and the engine's new shapes are not that: an instance holds only its pin, a stencil shape links
//! to its style sheet, formatted text holds rows, and `connector.add` writes no route cell the writer reads. So a flattened shape keeps its links to
//! its master, has the root style's, and holds its frame and style cells as the constants they resolve to, its `Geometry` and `Connection` sections
//! merged with the master's and, for a connector, its route style. Everything else it holds is carried in
//! DiaCraft's data, and the two losses left are classed ([`KINDS`]). Which shapes are flattened is [`flatten`]'s doc. Each step counts against
//! [`MAX_STEPS`], and each copy is charged to the memory a save may hold before it is made ([`Work::charge`]).

mod basis;
mod context;
mod effects;
mod entry;
mod flattened;
pub(crate) mod flattener;
mod shapes;
mod walk;
mod work;

pub(crate) use basis::Basis;

pub(crate) use work::Work;

pub(crate) use flattened::Flattened;

use context::Context;
use flattener::Flattener;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::draw::{PathStyle, Reader as DrawReader};
use crate::formatting::{LookReader, look_eval_ctx};
use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, MAX_SHAPE_DEPTH, Master, Owner, Shape, ShapeList, ShapeRef};
use diacraft_odg::{ShapeIndex, TEXT_OBJECT_ROW};

pub(crate) use effects::shown_effects;

/// The words a refusal of the writer holds when it names an element an undo put back (a page the save took out of the file: `structure.rs`); `save.rs` gives such a refusal the
/// way out that works (a redo), since the undo that put the page back is the change, and undoing again does not save. (A connector of the file glued to a shape an undo put back
/// is no refusal: the writer writes the shape and the glue.)
pub(crate) const PUT_BACK: &str = "put back by an undo";

/// The name of the `User` row the reader gives an object DiaCraft cannot draw and has no picture of (`crates/render/src/painting/picture/placeholder.rs`).
const OBJECT_ROW: &str = "ODFObject";

/// The local names of the elements that make a frame an object: the reader keeps them among the children of the shape it gives the frame.
const OBJECT_ELEMENTS: [&str; 6] = ["object", "object-ole", "applet", "plugin", "floating-frame", "table"];

/// The words of the refusal of **an object that the file does not hold**: a copy of one, or one an undo brought back after a save that deleted it. Whether the object has a
/// replacement picture the shape shows or only a box that says what it is, its element and the files that go with it are not copied yet,
/// so a save could only write a plain shape that has lost them: a box that draws nothing when the file is opened again, or a picture that is no longer the object. **A text box that holds the frame of an object** is the same case, since the model keeps nothing of the
/// frame. Said before any copy of the drawing is made; no name from the file is in it.
pub(crate) const OBJECT_NOT_IN_FILE: &str = "saving does not yet write this change: an object (an embedded object, a table or the like, which DiaCraft shows as its picture or as a labelled box), or a text box that holds one, that is not in the file, a copy of one or one an undo brought back: its element and the files that go with it are not copied yet. Delete it to save";

/// The most steps one flattening may take (shapes visited, cells resolved and audited, rows and their cells copied).
pub(crate) const MAX_STEPS: u64 = 6_000_000;

// The kinds of what a new shape holds that the writer does not carry: a bit each, in what a flattened shape remembers of what a save said of it. The line ends, rounded corners, a
// shadow, a text block that is not the whole shape, shape data, the layer and any other cell or section are carried: the writer writes the line ends, and the rest go in DiaCraft's own data on
// the shape's style.
pub(crate) const TEXT_FORMAT: Lost = 16;
pub(crate) const THEME_LINK: Lost = 1024;

/// What the writer does not carry, by kind: the bit and the words a warning of the save uses. A kind of loss that is not here is not said.
pub(crate) const KINDS: [(Lost, &str); 2] = [
    (TEXT_FORMAT, "text formatting (the character and paragraph settings a style sheet gives the text)"),
    (
        THEME_LINK,
        "the link to the Theme style (the file says one parent, so only a shape whose three links are that style keeps it: this one follows no theme when the file is opened again)",
    ),
];

/// The colour cells the writer has an attribute for.
const COLOUR_CELLS: [&str; 2] = ["FillForegnd", "LineColor"];

/// The cells of the place of a label that the engine writes on a connector when it routes it (the label stays upright on its middle leg): the writer
/// has no attribute for them, the reader makes none, and a connector that holds no text has no label for them to place, so the copy of such a connector has
/// none (a connector with a text keeps them, and a change of one is the writer's refusal in words).
const LABEL_CELLS: [&str; 8] = ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtAngle", "TxtWidth", "TxtHeight", "TextBkgnd"];

/// One shape flattened by a save.
#[derive(Clone, Debug)]
struct Made {
    source: Arc<Shape>,
    flat: Arc<Shape>,
    lost: Lost,
    master: Option<Arc<Master>>,
    glued: bool,
    style: Option<PathStyle>,
    /// What the page selected of a theme (`theme::SELECTORS`): a shape that follows the `Theme` style through its master changes nothing of its own, or of the master, when its page takes a
    /// theme, and its copy holds the link or the look as constants by what the page selects ([`Flattener::carried_link`]).
    selection: [u32; 7],
}

/// What a flattening made.
#[derive(Debug, Default)]
pub(crate) struct Flat {
    /// The document the writer is given: the model with the shapes flattened. `None` when no shape needed it (the model itself is given).
    pub doc: Option<Document>,
    /// The shapes flattened, which the next save may give again.
    pub made: Flattened,
    /// What is not carried, in words, for the warnings of the save.
    pub notes: Vec<String>,
    /// What it cost: the shapes it visited, the shapes it flattened, the copies it gave again and the steps it took.
    pub visited: u64,
    pub flattened: u64,
    pub reused: u64,
    pub steps: u64,
    /// The bytes of the shapes of the model that the copy replaced: still in the model, so beside what the writer counts.
    pub replaced: u64,
    /// The figure each group of the drawing draws itself ([`group_figures`]), for the writer to write as one more member of the group.
    pub figures: diacraft_odg::GroupFigures,
    /// The shapes whose text is hidden (`HideText` works out to a number that is not 0), for the writer to write as no characters ([`walk::walk`]).
    pub hidden_text: diacraft_odg::HiddenText,
    /// The glue ids of the groups whose connection rows are the four side middles in an order of their own ([`walk::walk`]).
    pub group_sides: diacraft_odg::GroupSides,
    /// What the shapes show of the effect cells that they do not hold themselves, for the writer to make their extrusion from ([`effects::shown_effects`]).
    pub shown_effects: diacraft_odg::ShownEffects,
    /// The bytes those hold, beside what the writer counts.
    pub shown_effects_held: u64,
}

/// What the basis says of one page.
#[derive(Clone, Copy)]
enum PageBasis<'a> {
    Index(&'a diacraft_odg::PageShapes),
    Model,
}

/// What a save knows of the members of the groups it flattens: what an earlier save flattened, and the members this one does.
struct Members<'a> {
    before: &'a Flattened,
    noted: RefCell<Vec<(u32, Lost)>>,
}

/// Shapes by their place on a page, each to take the place of the one there.
type Placed = Vec<(usize, Arc<Shape>)>;

/// The shapes of one page that are replaced by others (by their place on it), and the page's place in the document.
type Swaps = (usize, Placed);

/// The bits (`KINDS`) of what a shape holds that the writer has no attribute for.
pub(crate) type Lost = u16;

/// How [`constants_with`] copies a member: its place in the group and the member, giving the copy when it is not the member itself.
type MemberCopy<'f> = dyn FnMut(usize, &Arc<Shape>, &mut Work) -> Result<Option<Arc<Shape>>, String> + 'f;

impl PageBasis<'_> {
    /// Whether the file's own markup for `name` of the shape `id` is the value the constant `cell` holds. With no file there is no markup to ask.
    fn native_cell_is(&self, id: u32, name: &str, cell: &Cell) -> bool {
        match self {
            PageBasis::Index(page) => page.native_cell_is(id, name, cell),
            PageBasis::Model => false,
        }
    }

    /// Whether the shape is the file's: the index holds it, or (with no file) it holds the data of one.
    fn holds(&self, shape: &Shape) -> bool {
        match self {
            PageBasis::Index(page) => page.ordinal(shape.id).is_some(),
            PageBasis::Model => shape.ext.get().is_some_and(|data| data.odf != diacraft_doc::OdfShape::default()),
        }
    }
}

/// Whether the element called `name` (as the file wrote it, prefix and all) is one that makes a frame an object. **The local name decides, and no namespace**: the model
/// keeps an element's name as written and has lost the declarations of the ancestors that bound its prefix, so a frame that binds `draw` to another prefix is told by what
/// follows the colon. That errs toward refusing: a picture frame that keeps a child of another namespace with one of these local names is refused too.
fn is_object_element(name: &str) -> bool {
    let local = name.rsplit_once(':').map_or(name, |(_, local)| local);
    OBJECT_ELEMENTS.contains(&local)
}

/// Whether `shape` is an **object**: a foreign shape (a picture frame) that the reader read from a frame that holds an object, or any shape whose text holds the frame of one.
/// A picture frame with **no picture** has the `User` row `ODFObject`, which names it for the box that stands for it; one **with a picture** (its replacement,
/// which the shape shows) has no row, and its object's element is among the children the shape keeps; a shape whose **text holds the frame of an object** has the row
/// [`TEXT_OBJECT_ROW`], which the reader gives it because the model keeps nothing of that frame. Only the shape's own sections and (for a picture frame) top-level kept
/// children are looked at, each charged a step in `work` before it is looked at, so that many copies of a shape that holds a great deal are refused by the cap and are not
/// walked one by one without a limit. **A shape that is not a picture frame is charged its sections** and the rows of its `User` section, since any shape's `User` section can
/// hold the row of a text.
pub(crate) fn is_object(shape: &Shape, work: &mut Work) -> Result<bool, String> {
    // **A callout, a dimension line and a 3-D scene are no object here**: they have no entry of the package, and a copy of one is written
    // as its own element again from the element the shape holds ([`diacraft_odg::write::holds_object_element`]). A form control, an embedded object and a table stay refused.
    if diacraft_odg::write::holds_object_element(shape) {
        return Ok(false);
    }
    let foreign = shape.kind == diacraft_doc::ShapeType::Foreign;
    for section in shape.sheet.sections.iter() {
        work.tick(1)?;
        if section.name.as_str() != "User" {
            continue;
        }
        work.tick(section.rows.len() as u64)?;
        let marks = |name: &str| name == TEXT_OBJECT_ROW || (foreign && name == OBJECT_ROW);
        if section.rows.iter().any(|r| r.name.as_deref().is_some_and(marks)) {
            return Ok(true);
        }
    }
    if !foreign {
        return Ok(false);
    }
    // The children the `.odg` reader keeps are in the `odf` slot of the shape, and what the model made itself may be in `passthrough`: both are looked at.
    let odf = shape.ext.get().map(|d| &d.odf.kept.kept);
    work.tick((shape.passthrough.len() + odf.map_or(0, |k| k.len())) as u64)?;
    let is_object = |p: &diacraft_doc::Placed| matches!(&p.node, diacraft_doc::RawNode::Element(e) if is_object_element(&e.name));
    Ok(shape.passthrough.iter().any(is_object) || odf.is_some_and(|k| k.iter().any(is_object)))
}

/// Flattens the shapes of `doc` that the file `held` does not hold, and those in `before` that changed. `room` is the memory the copies may take, and
/// `flat_file` says the file is a flat one (`.fodg`).
///
/// A shape an earlier save flattened that **has not changed since** (the very shape of the model it was made from, in a drawing whose styles, themes
/// and colours are the very ones, whose master is the very master and whose connector is glued and drawn as it was) is given the copy that save made,
/// at a step, and is not flattened again: otherwise a drawing of 45,000 new shapes saved, then 10,000 more, would be refused, since every save would
/// flatten every shape it had ever flattened. A shape of the file as it was read is never touched but for the colours a person chose ([`constants`])
/// and a group of it whose members were all made again ([`written_anew`]). Lookups of a shape's place in the index and in what was flattened are by
/// `ID` in a map, and the copy of the document shares everything the save does not change.
pub(crate) fn flatten(doc: &Document, held: &ShapeIndex, before: &Flattened, room: u64, flat_file: bool) -> Result<Flat, String> {
    flatten_on(doc, Basis::File(held, flat_file), before, &mut Work::new(MAX_STEPS, room))
}

/// Whether the shape of the page's top level is flattened as a new one: the file does not hold it, or it is a group of the file that the writer writes anew ([`written_anew`])
/// and that no save flattened (`flattened_before`; one a save did is judged by that copy). **An object the file does not hold** (a copy, or one an undo brought back) is refused, with a
/// picture or without: what the file has of an object is not copied. Only a foreign shape is looked into, so a drawing of plain shapes costs no step more.
fn written_as_new(shape: &Shape, held: PageBasis<'_>, flattened_before: bool, work: &mut Work) -> Result<bool, String> {
    if held.holds(shape) {
        return Ok(!flattened_before && written_anew(shape, held, work)?);
    }
    if is_object(shape, work)? {
        return Err(OBJECT_NOT_IN_FILE.to_owned());
    }
    Ok(true)
}

/// Whether the writer writes `shape`, a group of the file, anew (`diacraft_odg::write`'s replaced groups): it has members, and the file holds none of them at any depth, as when a
/// command made every one again (the Planting Key showing other parts, `orgchart.change_family`, Change Shape). Its element goes and another is made, so the engine flattens it as a new shape and
/// names it as a new group (`new_group_names`): a `draw:g` with no name has no key to find its data by. **A group of the file as it was read costs no step**: its first member is the file's, and the
/// visit of the group pays for the look. Past it, a step for each member looked at, and a group deeper than the model allows (`MAX_SHAPE_DEPTH`) is no group a command made, so it is left as it is.
/// With no file (`PageBasis::Model`) there is no group of the file to write anew.
fn written_anew(shape: &Shape, held: PageBasis<'_>, work: &mut Work) -> Result<bool, String> {
    if !matches!(held, PageBasis::Index(_)) || shape.children.iter().find(|m| !m.del).is_none_or(|first| held.holds(first)) {
        return Ok(false);
    }
    let mut groups: Vec<(&Shape, usize)> = vec![(shape, 1)];
    while let Some((group, depth)) = groups.pop() {
        if depth > MAX_SHAPE_DEPTH {
            return Ok(false);
        }
        for member in group.children.iter() {
            work.tick(1)?;
            if member.del {
                continue;
            }
            if held.holds(member) {
                return Ok(false);
            }
            if member.has_members() {
                groups.try_reserve(1).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
                groups.push((member, depth.saturating_add(1)));
            }
        }
    }
    Ok(true)
}

/// [`flatten`] for a save from the model alone ([`Basis::Model`]): `before` is what an earlier save flattened (none for a drawing no `.odg` has stood on). **`DrawingSizeType` is kept**: the
/// model writer carries a page cell no attribute holds in DiaCraft's own document file, and a drawing that comes back from the file has its preset size.
pub(crate) fn flatten_model(doc: &Document, before: &Flattened, room: u64) -> Result<Flat, String> {
    flatten_on(doc, Basis::Model, before, &mut Work::new(MAX_STEPS, room))
}

/// What the save says once of what a copy lost that an earlier save did not (`previous`), by kind, counting the shape at `at`.
fn note_lost(dropped: &mut HashMap<Lost, (u64, (u32, u32))>, previous: Lost, lost: Lost, at: (u32, u32)) {
    let fresh = lost & !previous;
    for (bit, _) in KINDS {
        if fresh & bit != 0 {
            let slot = dropped.entry(bit).or_insert((0, at));
            slot.0 = slot.0.saturating_add(1);
        }
    }
}

/// What a save into the file does with a shape of the top level that the file holds and that no save flattened itself: `Some(false)` flattens it (an earlier save flattened it as a member of a
/// group), `Some(true)` walks it for the members it flattens ([`holds_members_to_flatten`]), and `None` leaves it.
fn held_again(shape: &Shape, held: PageBasis<'_>, before: &Flattened, page: u32) -> Option<bool> {
    if before.inside.contains_key(&(page, shape.id)) {
        return Some(false);
    }
    (matches!(held, PageBasis::Index(_)) && holds_members_to_flatten(shape, held, before, page)).then_some(true)
}

/// Whether the group of the file `shape` holds, at any depth, a member the save flattens: one the file does not hold (a new shape put into it) or one an earlier save flattened.
/// One look at each member, no deeper than the model allows.
fn holds_members_to_flatten(shape: &Shape, held: PageBasis<'_>, before: &Flattened, page: u32) -> bool {
    let mut groups: Vec<(&Shape, usize)> = vec![(shape, 1)];
    while let Some((group, depth)) = groups.pop() {
        for member in group.children.iter() {
            // (A deleted-member marker is no shape of the file or of the model.)
            if member.del {
                continue;
            }
            if !held.holds(member) || before.was_flattened(page, member.id) {
                return true;
            }
            if depth < MAX_SHAPE_DEPTH && !member.children.is_empty() {
                groups.push((member, depth.saturating_add(1)));
            }
        }
    }
    false
}

/// The flattening, for either [`Basis`].
pub(crate) fn flatten_on(doc: &Document, held: Basis<'_>, before: &Flattened, work: &mut Work) -> Result<Flat, String> {
    let mut flat = flatten_shapes(doc, held, before, work)?;
    memberless_groups_as_shapes(doc, before, &mut flat);
    Ok(flat)
}

/// **A group with no members that draws something of its own, a figure or words, is written as the plain shape** (Convert to Group of a plain shape makes one): a `draw:g` holds its
/// members and neither, so the copy the writer is given holds it as the shape it draws, and the save says so. A group with no members that draws nothing (an empty `draw:g` of a file) is left as
/// it is. One walk of the shapes, no deeper than the model allows.
fn memberless_groups_as_shapes(doc: &Document, before: &Flattened, flat: &mut Flat) {
    flat.made.memberless = before.memberless.clone();
    let source = flat.doc.as_ref().unwrap_or(doc);
    let mut found: Vec<(u32, Vec<u32>, u32)> = Vec::new();
    for page in source.pages.iter() {
        let mut stack: Vec<(&ShapeList, Vec<u32>)> = vec![(&page.shapes, Vec::new())];
        while let Some((list, base)) = stack.pop() {
            for (i, shape) in list.iter().enumerate() {
                let Ok(i) = u32::try_from(i) else { break };
                let draws = shape.text.is_some() || shape.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry");
                if crate::draw::is_memberless_group(shape) && draws {
                    let mut path = base.clone();
                    path.push(i);
                    found.push((page.id, path, shape.id));
                } else if !shape.children.is_empty() && base.len() < MAX_SHAPE_DEPTH {
                    let mut path = base.clone();
                    path.push(i);
                    stack.push((&shape.children, path));
                }
            }
        }
    }
    if found.is_empty() {
        return;
    }
    let mut fresh: Vec<(u32, u32)> = Vec::new();
    for (page, _, shape) in &found {
        if flat.made.memberless.insert((*page, *shape)) {
            fresh.push((*page, *shape));
        }
    }
    let mut out = flat.doc.take().unwrap_or_else(|| doc.clone());
    for (page, path, _) in &found {
        if let Some(shape) = crate::draw::shape_mut(&mut out, *page, path) {
            shape.kind = diacraft_doc::ShapeType::Shape;
        }
    }
    flat.doc = Some(out);
    let Some(&(first_page, first)) = fresh.first() else { return };
    let n = fresh.len();
    let (groups, were, as_what) =
        if n == 1 { ("group with no members", "was", "a plain shape") } else { ("groups with no members", "were", "plain shapes") };
    flat.notes.push(format!(
        "{n} {groups} {were} written as {as_what} (the first is shape {first} on page {first_page}): an .odg file holds no group without members, so it is a plain shape when the file is opened again"
    ));
}

/// The shapes of the drawing that are flattened ([`flatten_on`]).
fn flatten_shapes(doc: &Document, held: Basis<'_>, before: &Flattened, work: &mut Work) -> Result<Flat, String> {
    let mut flat = Flat::default();
    let context = Context::of(doc);
    let same_context = before.context.as_ref().is_some_and(|c| c.is(doc));
    let masters: HashMap<u32, &Arc<Master>> = doc.masters.iter().map(|m| (m.id, m)).collect();
    let mut picked = shapes::new_picked(before);
    let mut eval = look_eval_ctx();
    // A deleted-member marker is no shape of the drawing and is copied as it is: the writer gives it no element and keeps it in DiaCraft's data.
    let look = LookReader::new(doc, &mut eval);
    let draw = DrawReader::new(doc);
    flat.figures = shapes::figures(doc, (&look, &draw, &masters), work)?;
    shapes::hidden_walk(doc, (&look, &draw, &masters), &mut flat, work)?;
    shapes::shown_bevels(doc, &mut flat, work)?;
    let (theme, from_vsdx) = shapes::theme_and_vsdx(doc);
    let ctx = shapes::Ctx { doc, held, before, look: &look, draw: &draw, masters: &masters, same_context, theme, from_vsdx };
    shapes::pick_pages(&ctx, &mut picked, &mut flat, work)?;
    let Some(out) = shapes::apply_page_cells(&ctx, &mut picked, &mut flat, work) else {
        return Ok(flat);
    };
    let styles = shapes::style_sheets(doc, &picked, work)?;
    shapes::flatten_picked(&ctx, picked, &styles, context, &mut flat, out, work)?;
    Ok(flat)
}

/// **The figure each group of `doc` draws itself, as the writer writes it** (`diacraft_odg::WriteOptions::group_figures`): by the `ID` of the page and of the
/// group, a sheet of the group's frame, turn, `DisplayMode` and style cells (the fill and the line it shows) and of its `Geometry` sections once its master's are merged in, each cell with the
/// value it works out to for the group ([`Flattener::figure`]). A group's own `Geometry` is most often its master's (a face's disc, a cylinder's body), which the model holds on the master and the
/// writer, which reads the model's cells as they are, does not reach: the engine works it out for it. Groups at every depth of every page are looked at, a step each; one with no `Geometry` gives
/// none. A group's figure that cannot be worked out within a shape's caps (more sections or rows than a save writes) gives none: the group is written as it is, its figure riding in its entry.
/// Each sheet made is charged to the copy's memory ([`Work::charge`]) as a flattened shape is.
fn group_figures<'d, 'c>(
    doc: &'d Document,
    (look, draw, masters): (&LookReader<'d, 'c>, &DrawReader<'d>, &HashMap<u32, &'d Arc<Master>>),
    work: &mut Work,
) -> Result<HashMap<(u32, u32), Arc<Shape>>, String> {
    let mut out = HashMap::new();
    let (glued, styles, names) = (HashSet::new(), HashMap::new(), HashMap::new());
    for page in &doc.pages {
        if page.shapes.iter().all(|s| s.children.is_empty()) {
            continue;
        }
        let one = Flattener {
            look,
            draw,
            page: page.id,
            pos: 0,
            glued: &glued,
            masters,
            styles: &styles,
            theme: None,
            themed_page: crate::theme::selection_of(doc, page.id).unwrap_or_default().is_themed(),
            group_names: &names,
            page_held: PageBasis::Model,
            from_vsdx: false,
            members: None,
        };
        let mut stack: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
        for (pos, shape) in page.shapes.iter().enumerate().rev() {
            stack.push((ShapeRef::top(Owner::Page(page.id), u32::try_from(pos).map_err(|_| "a page has too many shapes".to_owned())?), shape));
        }
        while let Some((at, shape)) = stack.pop() {
            work.tick(1)?;
            if !shape.has_members() || at.path.len() > MAX_SHAPE_DEPTH {
                continue;
            }
            if let Some(figure) = one.figure(shape, &at, work)? {
                // The shape is held beside the drawing for the save: charged as a copy is, by the measure of `hold.rs`, before it is kept.
                let bytes = work.price(&figure);
                work.charge(0, bytes)?;
                let figure = Arc::new(figure);
                out.try_reserve(1).map_err(|_| "there is not enough memory to save the groups' own figures".to_owned())?;
                out.insert((page.id, shape.id), figure);
            }
            for (place, member) in shape.children.iter().enumerate().rev() {
                stack.push((at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?), member));
            }
        }
    }
    Ok(out)
}

/// The names the new groups of a page are given: a group's data, `ID` and link to a master are found in DiaCraft's
/// document file by the group's `draw:name`, which must be unique among the page's groups, so each new group (those under a shape of `positions`, the top-level shapes
/// the copy makes) that has no name, or has one another group of the page has, **and that DiaCraft's document file carries data for** (a cell or a section of its own that
/// the file's markup does not give a group, a link to a master, or an `ID` another shape names, `diacraft_odg::groups_needing_a_key`) is named `Group_<ID>` (`Group_<ID>_2` and so on when
/// a group of the page has that name already). **A group that holds no data stays as it is**: a `draw:g` the file had with no name, which only its members fill, is written with none, as the
/// file had it, and a group a person makes with nothing on it needs no key either. A group with a name of its own that is unique keeps it. **A group of the file written anew**
/// (`written_anew`) is among the new shapes and is named by the same rule: its name is of its `ID`, which it keeps, so a later save writes the same one. Nothing is done
/// for a page with no new group; each shape of the page is a step, and so is each of the walk that finds the groups that need a name.
fn new_group_names(
    page: &diacraft_doc::Page,
    positions: &[(usize, bool)],
    held: PageBasis<'_>,
    before: &Flattened,
    work: &mut Work,
) -> Result<HashMap<u32, Arc<str>>, String> {
    let starved = || "there is not enough memory to save the new shapes".to_owned();
    let mut names: HashMap<u32, Arc<str>> = HashMap::new();
    if !positions.iter().any(|(p, _)| page.shapes.get(*p).is_some_and(|s| s.has_members())) {
        return Ok(names);
    }
    let new_tops: HashSet<usize> = positions.iter().filter(|(_, mixed)| !mixed).map(|(p, _)| *p).collect();
    // Every group of the page in pre-order, with whether it is new (under a new shape of the top level), and how many groups have each name.
    let mut counts: HashMap<&str, u32> = HashMap::new();
    let mut groups: Vec<(u32, Option<&str>, bool)> = Vec::new();
    // Each with whether it is under a new shape of the top level, and whether it is on the top level itself.
    let mut stack: Vec<(&Arc<Shape>, bool, bool)> = Vec::new();
    stack.try_reserve(page.shapes.len()).map_err(|_| starved())?;
    stack.extend(page.shapes.iter().enumerate().rev().map(|(at, s)| (s, new_tops.contains(&at), true)));
    while let Some((shape, under, top)) = stack.pop() {
        work.tick(1)?;
        if !shape.has_members() {
            continue;
        }
        let name = shape.name_u.as_deref();
        let count = counts.entry(name.unwrap_or_default()).or_insert(0);
        *count = count.saturating_add(1);
        // A group of the file moved into a new group is the file's still, and is never renamed: in a save into the file, a group is new when the file lacks it, or an earlier
        // save flattened it, or it is a shape of the top level the copy makes.
        let new = match held {
            PageBasis::Model => under,
            PageBasis::Index(_) => (top && under) || !held.holds(shape) || before.was_flattened(page.id, shape.id),
        };
        groups.try_reserve(1).map_err(|_| starved())?;
        groups.push((shape.id, name, new));
        stack.try_reserve(shape.children.len()).map_err(|_| starved())?;
        stack.extend(shape.children.iter().rev().map(|c| (c, under, false)));
    }
    // Which groups need a key at all: one that holds no data is left as it is. The walk is charged here, in the steps of this copy, and past the room it is refused as any other is.
    let keys = diacraft_odg::groups_needing_a_key(page, work.cap.saturating_sub(work.steps));
    work.tick(keys.steps)?;
    if keys.over {
        work.tick(u64::MAX)?;
    }
    let mut taken: HashSet<String> = HashSet::new();
    for (id, name, new) in groups {
        let unique = name.is_some_and(|n| !n.is_empty() && counts.get(n) == Some(&1));
        if !new || unique || !keys.ids.contains(&id) {
            continue;
        }
        let mut candidate = format!("Group_{id}");
        let mut again = 1u32;
        while counts.contains_key(candidate.as_str()) || taken.contains(&candidate) {
            again = again.saturating_add(1);
            candidate = format!("Group_{id}_{again}");
        }
        taken.insert(candidate.clone());
        names.insert(id, Arc::from(candidate.as_str()));
    }
    Ok(names)
}

/// The words of the formulas the copy writes as their values ([`Work::formulas_lost`]): none for none.
fn formulas_lost_words(n: u64) -> Option<String> {
    let one = n == 1;
    (n > 0).then(|| {
        format!(
            "{n} formula{} of the shapes' own cells (the place, size or turn of a member of a group or of a line) {} written as the value{} {} give{}: the file read again holds the value{}, not the formula{}",
            if one { "" } else { "s" },
            if one { "is" } else { "are" },
            if one { "" } else { "s" },
            if one { "it" } else { "they" },
            if one { "s" } else { "" },
            if one { "" } else { "s" },
            if one { "" } else { "s" },
        )
    })
}

/// The warnings of what new shapes lost that the writer does not carry, by kind: how many shapes lost it, and the first.
fn lost_notes(dropped: &HashMap<Lost, (u64, (u32, u32))>) -> Vec<String> {
    let mut notes = Vec::new();
    for (bit, what) in KINDS {
        let Some((count, (page, shape))) = dropped.get(&bit).copied() else { continue };
        let (shapes, were) = if count == 1 { ("new shape", "was") } else { ("new shapes", "were") };
        notes.push(format!(
            "{what} of {count} {shapes} {were} not written to the file, which will be missing when it is opened again (the first is shape {shape} on page {page}): the .odg save has no attribute for it yet"
        ));
    }
    notes
}

/// Whether `shape` is a line or connector whose label cells are left out of its copy: it holds no text, **and it stands for no master's shape** (an instance, or a member of a group
/// instance). The cells of a line of that kind come back as the reader gives none, and the line has no label for them to place. **An instance's do not**: its copy is linked to the master, and
/// a line read again takes a cell it does not hold from the master, cached value and all, which is the value at the master's size and scale (a text block 1.5 long in a line of 150 drawing units
/// at 1:100). So the cells an instance holds are carried, as a 2-D shape's are, and the shape read again holds the text block it had. `constants` takes the same rule for a shape of the file,
/// so that an unedited save finds the cells it wrote.
fn labelless(shape: &Shape) -> bool {
    shape.text.is_none() && shape.master.is_none() && shape.master_shape.is_none()
}

/// A colour cell that holds `RGB(r,g,b)` of the colour it shows, as the constant it stands for. A colour a person chooses is written so by the
/// format commands (`F="RGB(r,g,b)"`, `V="#rrggbb"`), which is the colour and no more: the formula names no cell, and a file holds the colour as the
/// attribute of a style. Any other formula in a style cell is a formula (a theme's, say), which the writer refuses in words.
pub(crate) fn constant_colour(cell: &Cell) -> Option<Cell> {
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    let source: &str = &formula.source;
    let inside = source.trim().strip_prefix("RGB(")?.strip_suffix(')')?;
    let mut parts = inside.split(',');
    let mut rgb = [0u8; 3];
    for slot in &mut rgb {
        *slot = parts.next()?.trim().parse::<u8>().ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    let shown = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
    cell.value.as_ref()?.text().eq_ignore_ascii_case(&shown).then(|| Cell { formula: FormulaSlot::Absent, ..cell.clone() })
}

/// The shape with the `RGB(r,g,b)` colours a person chose made constants (see [`constant_colour`]), and its members the same way; `None` when nothing changed, so
/// that a shape the save does not touch is the very shape it was. **A colour cell the file's own markup already says the value of is left as it is**, and so is one
/// that still holds the expression the file gave it or the last save carried: its formula is the file's, beside the attribute, and the writer
/// carries it with its fingerprint. `depth` counts the levels so far, held to the model's own bound.
fn constants(shape: &Arc<Shape>, held: PageBasis<'_>, depth: usize, work: &mut Work) -> Result<Option<Arc<Shape>>, String> {
    constants_with(shape, held, depth, work, &mut |_, member, work| constants(member, held, depth + 1, work))
}

/// [`constants`] of the shape's own cells, with each member copied by `copy_member`.
fn constants_with(
    shape: &Arc<Shape>,
    held: PageBasis<'_>,
    depth: usize,
    work: &mut Work,
    copy_member: &mut MemberCopy<'_>,
) -> Result<Option<Arc<Shape>>, String> {
    work.tick(1)?;
    // A colour cell the file already says the value of holds the file's own formula (a colour DiaCraft wrote with its `RGB(r,g,b)` beside the attribute):
    // it is left as it is, so the formula and its fingerprint stay. A value the file does not say is the person's, and the writer takes a constant for it.
    // **A group's own colours stay as they are**: its cells are written whole in its entry in DiaCraft's document file, the formula beside the
    // value, and its face takes the value; without that, a group read from a file and saved into it would lose the `RGB(r,g,b)` an org chart family gives it, and the save would be an edit of nothing.
    let own_colours: &[&str] = if shape.has_members() { &[] } else { &COLOUR_CELLS };
    let swapped: Vec<(CellName, Cell)> = own_colours
        .iter()
        .filter_map(|name| {
            let cell = shape.sheet.cell(name)?;
            if matches!(held, PageBasis::Index(page) if page.matches_shape_colour_formula(shape.id, name, cell)) {
                return None;
            }
            let constant = constant_colour(cell)?;
            (!held.native_cell_is(shape.id, name, &constant)).then(|| (CellName::new(name), constant))
        })
        .collect();
    // **The colours of the runs stay as they are**: the writer writes the value and carries the formula in DiaCraft's data, so the formula a person or a master gave a run comes back
    // (without that, an org chart name's colour, read from a file and saved into it, would lose its formula and make the save an edit of nothing).
    // The label cells of a connector with no text.
    let unlabelled = labelless(shape) && shape.sheet.cell("BeginX").is_some() && LABEL_CELLS.iter().any(|name| shape.sheet.cell(name).is_some());
    let mut members: Option<Vec<Arc<Shape>>> = None;
    if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
        for (at, member) in shape.children.iter().enumerate() {
            // A deleted-member marker is copied as it is.
            if member.del {
                continue;
            }
            let Some(new) = copy_member(at, member, work)? else { continue };
            if members.is_none() {
                let list = (shape.children.len() as u64).saturating_mul(8);
                work.charge(0, list.saturating_add(shape.children.len() as u64 / diacraft_doc::CHUNK as u64 * 8))?;
                let mut all: Vec<Arc<Shape>> = Vec::new();
                all.try_reserve_exact(shape.children.len()).map_err(|_| "there is not enough memory to save the shapes".to_owned())?;
                all.extend(shape.children.iter().cloned());
                members = Some(all);
            }
            if let Some(slot) = members.as_mut().and_then(|all| all.get_mut(at)) {
                *slot = new;
            }
        }
    }
    if swapped.is_empty() && !unlabelled && members.is_none() {
        return Ok(None);
    }
    // The copy is charged before it is made: a shape whose sheet changes is a second sheet beside the model's, and a group that holds changed members is a
    // second list of them (charging neither would abort the save of a drawing of 175,000 members whose colours a person had chosen).
    let own = if !swapped.is_empty() || unlabelled { work.price(shape) } else { 0 };
    work.charge(own, own.saturating_add(std::mem::size_of::<Shape>() as u64))?;
    let mut copy = Shape::clone(shape);
    if !swapped.is_empty() || unlabelled {
        let mut counted = copy.counted_sheet();
        // (A colour cell the shape holds is put over by its own name: no cell is made, so no node moves.)
        for (name, cell) in swapped {
            counted.sheet.cells.insert(name, cell);
        }
        if unlabelled {
            for name in LABEL_CELLS {
                counted.remove_cell(&CellAddr::direct(name));
            }
        }
    }
    if let Some(all) = members {
        copy.children = ShapeList::from_vec(all);
    }
    Ok(Some(Arc::new(copy)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/flatten/fixtures.rs"]
pub(crate) mod fixtures;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/flatten/probes.rs"]
pub(crate) mod probes;
