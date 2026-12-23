//! A paste of shapes that came from another drawing: what they refer to outside themselves is brought into this drawing or taken off.
//!
//! Our rule. *Masters* are matched as a stencil's are (`stencil/store/bring.rs`): the drawing's own master that is the same is used, and a
//! master it lacks is added under an `ID` of its own, with the styles, colours, faces and pictures it uses; a pattern master named only by `USE()` is the
//! drawing's master of that name when it has one. *Styles* are found by name and definition, else added under a free `ID`; *colours* by colour, else added
//! under a free number; *faces* by name. *Layers* are matched by name: a shape joins the drawing's layer of the same name, made with its settings when there is
//! none, and a locked layer takes no new member. *Pictures* the drawing holds already are its own; another one is added under a part name no
//! picture of the drawing has, within what a drawing's pictures may hold. A formula that names, by name or by `Pages[..]`, `Masters[..]` or
//! `Styles!`, something that did not come with the shapes is made the constant of its cached value, as one that names a shape by `ID` that did not come is.
//! A master that a copy of this drawing's puts back, the drawing having lost it since, comes the same way ([`put_back`]). The styles, colours and faces the
//! copied shapes hold of their own and the drawing lost come back too, under the `ID`s, numbers and names they had.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::sync::Arc;

use diacraft_doc::{Cell, ColorEntry, Document, FaceName, FormulaSlot, MAX_SHAPE_DEPTH, Master, Media, Shape, ShapeList, Style, Value};

use super::{Contents, Entry, Foreign, each_shape};
use crate::draw::pictures::{self, MAX_DRAWING_MEDIA_BYTES};
use crate::draw::{Problem, data_graphic, layers, remap};
use crate::stencil::{Copying, bring_shapes, used_by};

/// What a paste of another drawing's shapes uses in place of the copy's entries.
pub(super) struct Adopted {
    pub entries: Vec<Entry>,
    /// What it says: what it left off, in words.
    pub notes: Vec<String>,
}

/// The drawing's pictures of one length: those not yet hashed, and the others by a keyed hash of their bytes.
#[derive(Default)]
struct SameLength {
    unhashed: Vec<Arc<Media>>,
    hashed: HashMap<u64, Vec<Arc<Media>>>,
}

/// The pictures of the drawing, to give each picture that arrives one of the drawing's own.
struct Pictures {
    /// The drawing's pictures by their length, to find one of the same bytes. A length is hashed only when a picture of it arrives, and an arriving picture is
    /// compared only with those of its hash, not with each of its length.
    held: HashMap<usize, SameLength>,
    hasher: RandomState,
    /// The part names in use, in lower case.
    names: HashSet<String>,
    count: usize,
    bytes: u64,
    /// Each picture of the copy, by its allocation, and the drawing's one for it.
    given: HashMap<usize, Arc<Media>>,
}

impl Pictures {
    fn of(doc: &Document) -> Result<Pictures, Problem> {
        let mut out = Pictures { held: HashMap::new(), hasher: RandomState::new(), names: HashSet::new(), count: 0, bytes: 0, given: HashMap::new() };
        for media in pictures::distinct(doc)? {
            out.count = out.count.saturating_add(1);
            out.bytes = out.bytes.saturating_add(media.bytes.len() as u64);
            out.names.insert(media.part.to_ascii_lowercase());
            out.held.entry(media.bytes.len()).or_default().unhashed.push(media);
        }
        Ok(out)
    }

    /// The drawing's picture of the same bytes as `media`.
    fn same(&mut self, media: &Media) -> Option<Arc<Media>> {
        let list = self.held.get_mut(&media.bytes.len())?;
        for held in list.unhashed.drain(..) {
            list.hashed.entry(self.hasher.hash_one(&held.bytes[..])).or_default().push(held);
        }
        let found = list.hashed.get(&self.hasher.hash_one(&media.bytes[..]))?.iter().find(|held| {
            crate::tally::draw::picture_compared();
            held.bytes == media.bytes
        });
        found.map(Arc::clone)
    }

    fn take(&mut self, media: &Arc<Media>) -> Result<Arc<Media>, Problem> {
        let at = Arc::as_ptr(media) as usize;
        if let Some(found) = self.given.get(&at) {
            return Ok(Arc::clone(found));
        }
        let made = match self.same(media) {
            Some(held) => held,
            None => {
                let total = self.bytes.saturating_add(media.bytes.len() as u64);
                if total > MAX_DRAWING_MEDIA_BYTES {
                    return Err(Problem::failed(format!(
                        "the pictures of a drawing hold at most {} MiB between them, and the pictures pasted would make more",
                        MAX_DRAWING_MEDIA_BYTES / (1024 * 1024)
                    )));
                }
                let extension = pictures::extension_of(media);
                let mut n = self.count;
                let part = loop {
                    n = n.checked_add(1).ok_or_else(|| Problem::failed("no picture names are left"))?;
                    let name = format!("media/image{n}.{extension}");
                    if !self.names.contains(&name) {
                        break name;
                    }
                };
                let made = Arc::new(Media {
                    part: Arc::from(part.as_str()),
                    content_type: Arc::clone(&media.content_type),
                    bytes: Arc::clone(&media.bytes),
                });
                self.names.insert(part);
                self.count = self.count.saturating_add(1);
                self.bytes = total;
                self.held.entry(made.bytes.len()).or_default().unhashed.push(Arc::clone(&made));
                made
            }
        };
        self.given.insert(at, Arc::clone(&made));
        Ok(made)
    }

    /// `shape` and its members showing the drawing's pictures.
    fn shape(&mut self, shape: &Arc<Shape>, depth: usize) -> Result<Arc<Shape>, Problem> {
        if depth >= MAX_SHAPE_DEPTH {
            return Err(Problem::failed("shapes are nested too deeply"));
        }
        let mut changed: Option<Shape> = None;
        if let Some(foreign) = &shape.foreign
            && let Some(media) = &foreign.picture
        {
            let given = self.take(media)?;
            if !Arc::ptr_eq(&given, media) {
                let mut data = (**foreign).clone();
                data.picture = Some(given);
                changed.get_or_insert_with(|| (**shape).clone()).foreign = Some(Arc::new(data));
            }
        }
        if !shape.children.is_empty() {
            let members = shape.children.iter().map(|m| self.shape(m, depth + 1)).collect::<Result<Vec<_>, _>>()?;
            if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
                changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members);
            }
        }
        Ok(changed.map_or_else(|| Arc::clone(shape), Arc::new))
    }
}

/// `shape` and its members naming the drawing's masters: `map` gives the drawing's `ID` for each master of the copy. A shape whose master did not come names none, and neither do the members
/// that stood for shapes of it (`inside` says whether the group above stands for a master that came).
fn with_masters(shape: &Arc<Shape>, map: &HashMap<u32, u32>, inside: bool, depth: usize) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("shapes are nested too deeply"));
    }
    let (master, master_shape, inside) = match shape.master {
        Some(held) => match map.get(&held) {
            Some(given) => (Some(*given), shape.master_shape, true),
            None => (None, None, false),
        },
        None if inside => (None, shape.master_shape, true),
        None => (None, None, false),
    };
    let members = shape.children.iter().map(|m| with_masters(m, map, inside, depth + 1)).collect::<Result<Vec<_>, _>>()?;
    let same =
        master == shape.master && master_shape == shape.master_shape && shape.children.iter().zip(&members).all(|(was, now)| Arc::ptr_eq(was, now));
    if same {
        return Ok(Arc::clone(shape));
    }
    let mut copy = (**shape).clone();
    copy.master = master;
    copy.master_shape = master_shape;
    if !members.is_empty() {
        copy.children = ShapeList::from_vec(members);
    }
    Ok(Arc::new(copy))
}

/// The drawing's master of each master of the copy, brought in where it lacks one.
fn masters(
    doc: &mut Document,
    from: &Document,
    foreign: &Foreign,
    shapes: &[Arc<Shape>],
    notes: &mut Vec<String>,
) -> Result<HashMap<u32, u32>, Problem> {
    let mut instanced: HashSet<u32> = HashSet::new();
    for shape in shapes {
        each_shape(shape, |s| {
            instanced.extend(s.master);
            Ok(())
        })?;
    }
    // The drawing's masters by their names, which a pattern named by `USE()` is looked for among (`USE` finds a master by `NameU` or `UniqueID`).
    let names: HashSet<Arc<str>> = doc.masters.iter().flat_map(|m| [m.name_u.clone(), m.unique_id.clone()]).flatten().collect();
    let mut map = HashMap::new();
    let mut copying = Copying::of_pasted();
    for (position, master) in from.masters.iter().enumerate() {
        // A data graphic definition is brought by its name, once the shapes are here (`data_graphic::bring_definitions`).
        if data_graphic::definition::is_definition(master) {
            continue;
        }
        let patterned =
            !instanced.contains(&master.id) && [master.name_u.as_ref(), master.unique_id.as_ref()].into_iter().flatten().any(|n| names.contains(n));
        if patterned {
            continue;
        }
        let identity =
            foreign.identity(master.id).ok_or_else(|| Problem::failed("the shapes are damaged: a master of theirs says nothing of itself"))?;
        let brought = copying.bring(doc, from, position, identity).map_err(|why| {
            let name = master.name_u.as_deref().or(master.name.as_deref()).unwrap_or("");
            Problem::failed(format!("the master \"{}\" cannot be pasted: {why}", crate::text::shown(name, 64)))
        })?;
        notes.extend(brought.notes);
        map.insert(master.id, brought.id);
    }
    Ok(map)
}

/// Gives the drawing back the styles, colours and faces that the shapes of a copy of its own name and it no longer holds, from `from`, what it held of them when the shapes were
/// copied: each under the `ID`, number or name it had. What the drawing holds under them stays as it is, so nothing is held twice and no change made since the copy is undone.
fn restore_parts(doc: &mut Document, from: &Document, entries: &[Entry]) -> Result<(), Problem> {
    let shapes = ShapeList::from_vec(entries.iter().map(|e| Arc::clone(&e.shape)).collect());
    // Shapes that cannot be read through for what they use are pasted as they are.
    let Ok(used) = used_by(from, &shapes, &[]) else { return Ok(()) };
    let held: HashSet<u32> = doc.styles.iter().map(|s| s.id).collect();
    for style in used.styles.iter().filter(|s| !held.contains(&s.id)) {
        doc.add_style(Style::clone(style)).map_err(|why| Problem::failed(format!("the shapes cannot be pasted: {why}")))?;
    }
    let numbers: HashSet<u32> = doc.colors.iter().map(|c| c.ix).collect();
    let colours: Vec<ColorEntry> = from.colors.iter().filter(|c| used.colours.contains(&c.ix) && !numbers.contains(&c.ix)).cloned().collect();
    if !colours.is_empty() {
        Arc::make_mut(&mut doc.colors).extend(colours);
    }
    let names: HashSet<Arc<str>> = doc.fonts.iter().map(|f| Arc::clone(&f.name_u)).collect();
    let faces: Vec<FaceName> = from.fonts.iter().filter(|f| used.faces.contains(&*f.name_u) && !names.contains(&f.name_u)).cloned().collect();
    if !faces.is_empty() {
        Arc::make_mut(&mut doc.fonts).extend(faces);
    }
    Ok(())
}

/// `from` with each style that the drawing still holds as the drawing has it, so that what is brought from it finds that style and adds no second one. A style is still held when
/// the drawing has one of its `ID` with its names or its sheet.
fn with_styles_held(doc: &Document, from: &Document) -> Result<Document, Problem> {
    let mut held: HashMap<u32, &Arc<Style>> = HashMap::new();
    for style in doc.styles.iter() {
        held.entry(style.id).or_insert(style);
    }
    let mut from = from.clone();
    for at in 0..from.styles.len() {
        let Some(was) = from.styles.get(at) else { continue };
        let still = held.get(&was.id).copied().filter(|now| (now.name_u == was.name_u && now.name == was.name) || now.sheet == was.sheet);
        if let Some(now) = still.map(Arc::clone) {
            from.styles.set(at, now).map_err(|_| Problem::failed("a style went away"))?;
        }
    }
    Ok(from)
}

/// The masters of a copy of this drawing's, as `ensure_masters` gives them (its map, and the count of references left out). One the drawing still has stays as it is, whatever was
/// changed in it since. One it lacks is put back, and comes as a master of another drawing does: with the styles, colours, faces and pictures of `from`, what the drawing
/// held of them when the shapes were copied. A style the drawing still holds is taken as the drawing has it ([`with_styles_held`]). What the shapes of `entries` hold of their own
/// comes back first ([`restore_parts`]), so that a style a master shares with one of them is the drawing's one.
pub(super) fn put_back(doc: &mut Document, from: &Document, entries: &[Entry], held: &[Arc<Master>]) -> Result<(HashMap<u32, u32>, usize), Problem> {
    restore_parts(doc, from, entries)?;
    let had: HashSet<u32> = doc.masters.iter().map(|m| m.id).collect();
    // The pictures are listed before the masters are back, so that one of theirs takes no name that another picture of the drawing has taken since.
    let mut shows = false;
    for shape in held.iter().flat_map(|m| m.shapes.iter()) {
        each_shape(shape, |s| {
            shows |= s.foreign.as_ref().is_some_and(|f| f.picture.is_some());
            Ok(())
        })?;
    }
    let mut pictures = shows.then(|| Pictures::of(doc)).transpose()?;
    let (map, left_out) = super::ensure_masters(doc, held)?;
    let added: HashSet<u32> = map.values().copied().filter(|id| !had.contains(id)).collect();
    if added.is_empty() {
        return Ok((map, left_out));
    }
    let from = with_styles_held(doc, from)?;
    let places: Vec<usize> = doc.masters.iter().enumerate().filter(|(_, m)| added.contains(&m.id)).map(|(at, _)| at).collect();
    for at in places {
        let Some(mut master) = doc.masters.get(at).map(|m| Master::clone(m)) else { continue };
        if let Some(pictures) = &mut pictures {
            master.shapes = ShapeList::from_vec(master.shapes.iter().map(|s| pictures.shape(s, 1)).collect::<Result<Vec<_>, _>>()?);
        }
        // The page sheet goes as a shape of its own, so that the colours of its layers are the drawing's too.
        let page_sheet = Arc::new(Shape { sheet: Arc::clone(&master.sheet), ..Shape::default() });
        let list = ShapeList::from_vec(std::iter::once(page_sheet).chain(master.shapes.iter().cloned()).collect());
        let brought = bring_shapes(doc, &from, &list).map_err(|why| Problem::failed(format!("the shapes cannot be pasted: {why}")))?;
        let mut brought = brought.iter().cloned();
        if let Some(page_sheet) = brought.next() {
            master.sheet = Arc::clone(&page_sheet.sheet);
        }
        master.shapes = ShapeList::from_vec(brought.collect());
        doc.masters.set(at, Arc::new(master)).map_err(|_| Problem::failed("a master went away"))?;
    }
    Ok((map, left_out))
}

/// The lists of layers of the shapes, rewritten to the drawing's layers of the same names, made where it has none.
pub(crate) fn carry_layers(
    doc: &mut Document,
    page: u32,
    from: &Document,
    from_page: u32,
    shapes: Vec<Arc<Shape>>,
    notes: &mut Vec<String>,
) -> Result<Vec<Arc<Shape>>, Problem> {
    let mut used: BTreeSet<u32> = BTreeSet::new();
    let mut budget = layers::MemberBudget::default();
    for shape in &shapes {
        each_shape(shape, |s| {
            used.extend(layers::shape_layers_charged(s, &mut budget)?);
            Ok(())
        })?;
    }
    if used.is_empty() {
        return Ok(shapes);
    }
    let theirs = layers::read_layers(from, from_page)?;
    let here = layers::read_layers(doc, page)?;
    let mut map: HashMap<u32, u32> = HashMap::new();
    // The layers the page lacks, made together; which of them each of theirs asks for.
    let mut wanted: Vec<layers::Settings> = Vec::new();
    let mut asked: HashMap<&str, usize> = HashMap::new();
    let mut waiting: Vec<(u32, usize)> = Vec::new();
    for layer in theirs.iter().filter(|l| used.contains(&l.ix)) {
        if let Some(found) = here.iter().find(|l| l.name == layer.name) {
            if found.lock {
                notes.push(format!("the layer \"{}\" of the page is locked, and takes no new member", crate::text::shown(&found.name, 64)));
            } else {
                map.insert(layer.ix, found.ix);
            }
            continue;
        }
        let slot = *asked.entry(layer.name.as_str()).or_insert_with(|| {
            wanted.push(layers::Settings {
                name: Some(layer.name.clone()),
                visible: Some(layer.visible),
                print: Some(layer.print),
                active: Some(false),
                lock: Some(layer.lock),
                snap: Some(layer.snap),
                glue: Some(layer.glue),
                colour: Some(layer.colour),
                transparency: Some(layer.transparency),
            });
            wanted.len() - 1
        });
        waiting.push((layer.ix, slot));
    }
    if !wanted.is_empty() {
        let made = layers::add_layers(doc, page, &wanted)?;
        for (their, slot) in waiting {
            if let Some(Ok(ix)) = made.get(slot) {
                map.insert(their, *ix);
            }
        }
        // A name the page cannot take (one an OpenDocument drawing reserves, or none): the shapes are on no layer for it, and it is said.
        notes.extend(made.iter().filter_map(|m| m.as_ref().err()).map(|why| format!("a layer did not come with the shapes: {}", why.message)));
    }
    shapes.iter().map(|s| relayered(s, &map, 0)).collect()
}

fn relayered(shape: &Arc<Shape>, map: &HashMap<u32, u32>, depth: usize) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("shapes are nested too deeply"));
    }
    let mut changed: Option<Shape> = None;
    let held = layers::shape_layers(shape);
    if !held.is_empty() {
        let given: BTreeSet<u32> = held.iter().filter_map(|ix| map.get(ix).copied()).collect();
        let text = given.iter().map(u32::to_string).collect::<Vec<_>>().join(";");
        let mut sheet = (*shape.sheet).clone();
        let was = sheet.cell("LayerMember").cloned().unwrap_or_default();
        let cell = Cell { formula: FormulaSlot::Absent, value: Some(Value::from_text(&text)), error: None, ..was };
        sheet.set_cell(&diacraft_doc::CellAddr::direct("LayerMember"), cell)?;
        changed.get_or_insert_with(|| (**shape).clone()).sheet = Arc::new(sheet);
    }
    if !shape.children.is_empty() {
        let members = shape.children.iter().map(|m| relayered(m, map, depth + 1)).collect::<Result<Vec<_>, _>>()?;
        if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
            changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members);
        }
    }
    Ok(changed.map_or_else(|| Arc::clone(shape), Arc::new))
}

/// Whether the formula `source` names, by something other than what looks after (`Sheet.<id>`, and the master stem and `ID` of a shape of `stems`, copied with no name of its own),
/// what did not come with the shapes: a shape by a name no shape of theirs has, or a page, a master or a style. `ThePage!` and `TheDoc!` are the drawing the shapes are pasted into.
fn names_outside(source: &str, names: &HashSet<String>, stems: &HashMap<u32, Arc<str>>) -> bool {
    if !source.contains('!') {
        return false;
    }
    let Ok(chains) = diacraft_formula::qualifier_chains(source) else { return false };
    chains.iter().any(|chain| {
        let Some(Some(qualifier)) = chain.first() else { return false };
        let path = &qualifier.path;
        let Some(head) = path.first().map(|segment| segment.name.to_ascii_lowercase()) else { return false };
        match head.as_str() {
            "thepage" | "thedoc" => false,
            "pages" | "masters" | "styles" => true,
            "sheet" => false,
            _ => {
                let whole = path.iter().map(|segment| segment.name.to_ascii_lowercase()).collect::<Vec<_>>().join(".");
                !head.starts_with("sheet.") && !names.contains(&whole) && remap::instance_named(path, stems).is_none()
            }
        }
    })
}

fn frozen_names(shape: &Arc<Shape>, names: &HashSet<String>, stems: &HashMap<u32, Arc<str>>, depth: usize) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("shapes are nested too deeply"));
    }
    let outside: Vec<_> = remap::cells(&shape.sheet)
        .into_iter()
        .filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            (cell.value.is_some() && names_outside(&formula.source, names, stems))
                .then(|| (addr, Cell { formula: FormulaSlot::Absent, error: None, ..cell.clone() }))
        })
        .collect();
    let mut changed: Option<Shape> = None;
    if !outside.is_empty() {
        let mut sheet = (*shape.sheet).clone();
        for (addr, cell) in outside {
            sheet.set_cell(&addr, cell)?;
        }
        changed.get_or_insert_with(|| (**shape).clone()).sheet = Arc::new(sheet);
    }
    if !shape.children.is_empty() {
        let members = shape.children.iter().map(|m| frozen_names(m, names, stems, depth + 1)).collect::<Result<Vec<_>, _>>()?;
        if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
            changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members);
        }
    }
    Ok(changed.map_or_else(|| Arc::clone(shape), Arc::new))
}

/// Brings into `doc`, onto `page`, what the shapes of a copy from another drawing use, and gives the shapes that name it.
pub(super) fn adopt(doc: &mut Document, page: u32, c: &Contents, foreign: &Foreign) -> Result<Adopted, Problem> {
    let mut notes = Vec::new();
    let mut pictures = Pictures::of(doc)?;
    let shapes = c.entries.iter().map(|e| pictures.shape(&e.shape, 0)).collect::<Result<Vec<_>, _>>()?;
    let mut from = (*c.from).clone();
    let mut brought: Vec<Arc<Master>> = Vec::with_capacity(c.masters.len());
    for master in &c.masters {
        let members = master.shapes.iter().map(|s| pictures.shape(s, 1)).collect::<Result<Vec<_>, _>>()?;
        let mut master = Master::clone(master);
        master.shapes = ShapeList::from_vec(members);
        brought.push(Arc::new(master));
    }
    from.masters = brought.into_iter().collect();
    let map = masters(doc, &from, foreign, &shapes, &mut notes)?;
    let shapes = shapes.iter().map(|s| with_masters(s, &map, false, 0)).collect::<Result<Vec<_>, _>>()?;
    let list =
        bring_shapes(doc, &from, &ShapeList::from_vec(shapes)).map_err(|why| Problem::failed(format!("the shapes cannot be pasted: {why}")))?;
    let carried: Vec<Arc<Master>> = from.masters.iter().cloned().collect();
    let shapes: Vec<Arc<Shape>> = data_graphic::bring_definitions(doc, &carried, list.iter().cloned().collect())?;
    // The members of a data graphic stand their gap from their shape by a row of the page they are on.
    data_graphic::carry_gap(doc, page, &shapes)?;
    let shapes = carry_layers(doc, page, &from, c.page, shapes, &mut notes)?;
    let mut names: HashSet<String> = HashSet::new();
    for shape in &shapes {
        each_shape(shape, |s| {
            names.extend([&s.name_u, &s.name].into_iter().flatten().map(|n| n.to_ascii_lowercase()));
            Ok(())
        })?;
    }
    let stems = super::instance_stems(c)?;
    let shapes = shapes.iter().map(|s| frozen_names(s, &names, &stems, 0)).collect::<Result<Vec<_>, _>>()?;
    let entries = shapes.into_iter().zip(&c.entries).map(|(shape, e)| Entry { shape, lifted_by: e.lifted_by, leaves: e.leaves.clone() }).collect();
    Ok(Adopted { entries, notes })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/adopt/tests.rs"]
mod tests;
