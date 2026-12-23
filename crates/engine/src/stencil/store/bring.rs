//! Master matching, and bringing a master from one document into another, for a drop from an opened stencil and a paste between drawings: the one
//! place that decides whether two masters are the same ([`find_same_master`]) and copies one in with what it depends on ([`bring_master`]).
//!
//! The rules are `docs/commands/stencils.md`; the specs say only that a move "must
//! carry its styles and any theme, and map IDs". A style is added when the target's differs, a face goes by `NameU`, themes
//! are not copied, `USE()` is not followed, a master's shape names no master, and a reference to a part of the stencil's file
//! refuses the master (`refs.rs`). The target makes the copy's part and relationship (it has no `r:id`); what its slot keeps is copied and charged as
//! its shapes' kept parts are (`Survey::master_slot`). **Cost:** an unchanged shape is shared (an `Arc`), every node, cell and style is charged to
//! [`MAX_BRING_NODES`] and a master past it is refused before anything changes, a recursive walk stops at [`MAX_SHAPE_DEPTH`], and the style walk is
//! iterative.

mod cells;
mod copying;
mod fingerprint;
mod identity;
mod maps;
mod meter;
mod print;
mod refusal;
mod styles;

pub use identity::Identity;
pub use refusal::Refusal;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, ColorEntry, Document, FaceName, FormulaSlot, Kept, Links, MAX_COLOR_ENTRIES, MAX_MASTERS, MAX_SHAPE_DEPTH, Master, Passthrough, RawAttrs,
    RawNode, Row, Section, Shape, ShapeList, Sheet, Style, Text, TextPart, Value,
};

use crate::stencil::{refs, unique};
use cells::{calls_use, plain_index};
pub(crate) use copying::Copying;
use maps::Maps;
use meter::Meter;
use styles::Styles;

/// The most shapes, cells, rows and styles one copy visits, all together. Real masters hold a few hundred; the largest the reader will take
/// holds millions, and this stops a copy of one from holding the engine.
const MAX_BRING_NODES: usize = 3_000_000;

/// The most shapes, cells, rows and styles the paste of a copy from another drawing visits, all together: the most shapes a copy holds, with their cells.
pub(crate) const MAX_PASTE_NODES: usize = 40_000_000;

/// The most face names a drawing's table holds after a copy.
pub(crate) const MAX_FACES: usize = 4_096;

/// The links a sheet's attributes may keep as text (`LineStyle="03"`), and that a rewritten link must not leave behind: raw wins on a write.
const LINK_ATTRS: [&str; 3] = ["LineStyle", "FillStyle", "TextStyle"];

/// The cells that hold a colour: a whole number above 23 in one of them is an entry of the colour table.
const COLOUR_CELLS: [&str; 11] = [
    "FillForegnd",
    "FillBkgnd",
    "ShdwForegnd",
    "ShdwBkgnd",
    "LineColor",
    "TextBkgnd",
    "Color",
    "GradientStopColor",
    "GlowColor",
    "BevelContourColor",
    "BevelDepthColor",
];

/// The cells of a `Character` row that name a face.
const FACE_CELLS: [&str; 3] = ["Font", "AsianFont", "ComplexScriptFont"];

/// What a copy did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Brought {
    /// The master's `ID` in the target.
    pub(crate) id: u32,
    /// Whether it was copied in (and not found).
    pub(crate) added: bool,
    pub(crate) styles_added: usize,
    pub(crate) colours_added: usize,
    pub(crate) faces_added: usize,
    /// Things a person should know about the copy, in words.
    pub(crate) notes: Vec<String>,
}

// ---------------------------------------------------------------------------------------------------------------------------- the plan

/// What a copy will add, worked out against the target and not yet written.
struct Plan {
    /// The master to add, with its `ID` and `UniqueID` still to be given.
    master: Master,
    styles: Vec<Style>,
    colours: Vec<ColorEntry>,
    faces: Vec<FaceName>,
    notes: Vec<String>,
}

/// What the master's shapes and the styles they reach use.
struct Survey {
    meter: Meter,
    links: BTreeSet<u32>,
    colours: BTreeSet<u32>,
    faces: BTreeSet<String>,
    pictures: usize,
    uses: usize,
    /// Whether a shape of the master carries a `Master` or `MasterShape` (a hostile master part), which the copy must not.
    strips_masters: bool,
    /// Whether a picture a shape shows is carried (a paste from another drawing): only a relationship it names is then a reference to a part.
    carries_pictures: bool,
}

/// What shapes and masters of `from` use outside themselves: the styles they reach (dependencies first), and the colour numbers and faces their cells and those styles name.
pub(crate) struct Used {
    pub(crate) styles: Vec<Arc<Style>>,
    pub(crate) colours: BTreeSet<u32>,
    pub(crate) faces: BTreeSet<String>,
}

/// Whether the shapes of a list keep the masters they name: a shape of a page does, and a shape of a master part names none (and the reader leaves `Master` and
/// `MasterShape` in `raw` there): a copy that kept them would be written naming the drawing's masters, whichever they are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Masters {
    Kept,
    TakenOut,
}

/// Where a style of the source goes in the target: its `ID` there, or `None` for no link.
type StyleMap = HashMap<u32, Option<u32>>;

impl Survey {
    fn new(budget: usize, carries_pictures: bool) -> Survey {
        Survey {
            meter: Meter { used: 0, budget },
            links: BTreeSet::new(),
            colours: BTreeSet::new(),
            faces: BTreeSet::new(),
            pictures: 0,
            uses: 0,
            strips_masters: false,
            carries_pictures,
        }
    }
}

impl Survey {
    fn cell(&mut self, section: Option<&str>, name: &str, cell: &Cell) -> Result<(), Refusal> {
        if COLOUR_CELLS.contains(&name)
            && let Some(ix) = plain_index(cell)
        {
            self.colours.insert(ix);
        }
        if section == Some("Character") && FACE_CELLS.contains(&name) {
            let face = cell.value.as_ref().map(|v| v.text().trim()).filter(|t| !t.is_empty() && t.parse::<f64>().is_err());
            if let Some(face) = face {
                self.faces.insert(face.to_owned());
            }
        }
        if let FormulaSlot::Local(f) = &cell.formula {
            self.meter.charge(f.source.len() / 32)?;
            if calls_use(&f.source) {
                self.uses += 1;
            }
        }
        Ok(())
    }

    /// Elements kept as the file had them (what the model has no field for) that name a part of the package by a relationship: a copy would
    /// carry a reference to a part the drawing does not have. Counted as pictures are. The namespace is judged by its URI (`refs.rs`).
    /// **`owners` are the attributes of the typed elements the nodes are kept in**, the outermost first (a shape's `raw`, then a foreign object's
    /// attributes): their `xmlns:` declarations are in scope for the nodes, and stay so for the whole walk.
    fn kept_nodes<'a>(&mut self, owners: &[&'a RawAttrs], nodes: impl Iterator<Item = &'a RawNode>) -> Result<(), Refusal> {
        let mut nodes = nodes.peekable();
        if nodes.peek().is_none() {
            return Ok(());
        }
        let mut scope = refs::Scope::new();
        for attrs in owners {
            self.meter.charge(attrs.len())?;
            scope.enter_outer(attrs).map_err(|_| Refusal::KeptTooComplex)?;
        }
        self.walk(&mut scope, nodes)
    }

    /// Walks kept nodes in `scope`, which holds the declarations of the elements they are kept in. **Iterative, with one scope for the whole walk**:
    /// an element's declarations are pushed when it is entered and taken back when it is left, so an element of K declarations and N children costs
    /// K and N and not K times N, and the declarations are charged to the meter and capped. **A node is charged when it is put on the walk's
    /// stack**, so a wide element is refused by the meter before its children are stacked and not after. The scope is as it was when the walk ends.
    fn walk<'a>(&mut self, scope: &mut refs::Scope<'a>, nodes: impl Iterator<Item = &'a RawNode>) -> Result<(), Refusal> {
        /// What the walk still has to do: enter a node, or leave the element whose bindings are cut back to a mark.
        enum Step<'a> {
            Enter(&'a RawNode),
            Leave(usize),
        }
        let mut work: Vec<Step<'a>> = Vec::new();
        for node in nodes {
            self.meter.charge(1)?;
            crate::tally::stencil::steps_pushed(1);
            work.push(Step::Enter(node));
        }
        while let Some(step) = work.pop() {
            let node = match step {
                Step::Leave(mark) => {
                    scope.cut_back(mark);
                    continue;
                }
                Step::Enter(node) => node,
            };
            // The node was charged when it was stacked: an element's attributes are charged now, and its children before they are stacked.
            if let RawNode::Element(element) = node {
                self.meter.charge(element.attrs.len())?;
                let mark = scope.mark();
                scope.enter(&element.attrs).map_err(|_| Refusal::KeptTooComplex)?;
                if scope.any_relationship(&element.attrs) {
                    self.pictures += 1;
                }
                if !element.children.is_empty() {
                    self.meter.charge(element.children.len())?;
                    work.push(Step::Leave(mark));
                    crate::tally::stencil::steps_pushed(element.children.len());
                    work.extend(element.children.iter().map(Step::Enter));
                } else {
                    scope.cut_back(mark);
                }
            }
        }
        Ok(())
    }

    /// The elements, comments and instructions a typed element keeps besides what the model has a field for, with `owners` as for [`Survey::kept_nodes`].
    fn kept_parts<'a>(&mut self, kept: &'a Passthrough, owners: &[&'a RawAttrs]) -> Result<(), Refusal> {
        if kept.is_empty() {
            return Ok(());
        }
        self.kept_nodes(owners, kept.iter().map(|p| &p.node))
    }

    /// Kept elements of a typed element of a sheet, walked in the sheet's `scope`.
    fn kept_parts_in<'a>(&mut self, scope: &mut refs::Scope<'a>, kept: &'a Passthrough) -> Result<(), Refusal> {
        if kept.is_empty() {
            return Ok(());
        }
        self.walk(scope, kept.iter().map(|p| &p.node))
    }

    /// **What the copy keeps of the master's own slot** (`Master::leave_package` has taken out what names a place in the stencil's package): the nodes its `Shapes` and its `Connects` hold beside
    /// the shapes and the rows, the prefixes the root of its part declared, whether its row had a `PageSheet`, its ODF data and unknown `.diacraft` content.
    /// Each entry is charged and its attributes and nodes walked as every other kept part is, before the copy keeps them: the meter bounds them, and a relationship among them is
    /// counted in `pictures` (the caller takes them out, `refs::leave_package_for_another`, and says so). The prefixes of the root are in scope for every entry, as they are in the part.
    fn master_slot(&mut self, master: &Master) -> Result<(), Refusal> {
        let Some(slot) = master.ext.get() else { return Ok(()) };
        let root = slot.vsdx.0.iter().find(|(key, _)| &**key == "MasterContents").map(|(_, kept)| &kept.raw);
        for (key, kept) in &slot.vsdx.0 {
            self.meter.charge(1)?;
            // The root's own attributes are its own, and not an outer element's.
            self.kept_entry(if &**key == "MasterContents" { None } else { root }, kept)?;
        }
        self.kept_entry(None, &slot.odf)?;
        self.kept_entry(None, &slot.native)
    }

    /// One entry of a slot: its attributes and its nodes, with the declarations of `outer` (the root of the part it is in) in scope.
    fn kept_entry<'a>(&mut self, outer: Option<&'a RawAttrs>, kept: &'a Kept) -> Result<(), Refusal> {
        if kept.raw.is_empty() && kept.kept.is_empty() {
            return Ok(());
        }
        let mut scope = refs::Scope::new();
        if let Some(outer) = outer {
            self.meter.charge(outer.len())?;
            scope.enter_outer(outer).map_err(|_| Refusal::KeptTooComplex)?;
        }
        self.enter_attrs(&mut scope, &kept.raw)?;
        self.kept_parts_in(&mut scope, &kept.kept)
    }

    /// Attributes kept as the file had them: a relationship among them is a reference to a part, as an element's is.
    fn kept_attrs(&mut self, attrs: &RawAttrs) -> Result<(), Refusal> {
        if attrs.is_empty() {
            return Ok(());
        }
        self.meter.charge(attrs.len())?;
        if refs::attrs_refer(attrs).map_err(|_| Refusal::KeptTooComplex)? {
            self.pictures += 1;
        }
        Ok(())
    }

    /// Puts the declarations of an element of a sheet in the sheet's `scope`, and counts a relationship among its own attributes, judged with the
    /// declarations of every element above it in the sheet. The caller takes them back (`Scope::cut_back`) when it leaves the element.
    fn enter_attrs<'a>(&mut self, scope: &mut refs::Scope<'a>, attrs: &'a RawAttrs) -> Result<(), Refusal> {
        if attrs.is_empty() {
            return Ok(());
        }
        self.meter.charge(attrs.len())?;
        // Its own attributes are judged with its own declarations, which the copy gives back with them, and those of the elements above it, which
        // may only add a relationship binding (`Scope::enter_outer`). For what is kept below it, its declarations are an outer element's too.
        let mark = scope.mark();
        scope.enter(attrs).map_err(|_| Refusal::KeptTooComplex)?;
        if scope.any_relationship(attrs) {
            self.pictures += 1;
        }
        scope.cut_back(mark);
        scope.enter_outer(attrs).map_err(|_| Refusal::KeptTooComplex)?;
        Ok(())
    }

    /// Everything a cell keeps that the model has no field for, with the declarations of the cell in scope for it and taken back after.
    fn kept_by_cell<'a>(&mut self, scope: &mut refs::Scope<'a>, cell: &'a Cell) -> Result<(), Refusal> {
        if cell.raw.is_empty() && cell.extra.is_none() {
            return Ok(());
        }
        let mark = scope.mark();
        self.enter_attrs(scope, &cell.raw)?;
        if let Some(extra) = &cell.extra {
            self.kept_parts_in(scope, &extra.passthrough)?;
        }
        scope.cut_back(mark);
        Ok(())
    }

    /// `outer` is the attributes of the element the sheet is the sheet of (a shape's, a style's, a master's). **One scope serves the whole sheet**: the
    /// declarations of that element, then of the sheet, a section, a row and a cell, each in nesting order and taken back when its element is left, so
    /// that a binding to the relationships namespace on any element above a kept node in the same sheet counts, and one on a sibling is not seen.
    /// **These are outer declarations (`Scope::enter_outer`): they only add**, since the writer need not give them back at the element, and
    /// one that binds a prefix to another namespace does not lift the closed default (`r:id` under an `r` rebound there is still a relationship). The
    /// shapes above the sheet's (a group) are not followed.
    fn sheet<'a>(&mut self, sheet: &'a Sheet, outer: &'a RawAttrs, with_links: bool) -> Result<(), Refusal> {
        if with_links {
            self.links.extend([sheet.links.line, sheet.links.fill, sheet.links.text].into_iter().flatten());
        }
        self.meter.charge(1 + sheet.cells.len())?;
        let mut scope = refs::Scope::new();
        self.meter.charge(outer.len())?;
        scope.enter_outer(outer).map_err(|_| Refusal::KeptTooComplex)?;
        self.enter_attrs(&mut scope, &sheet.raw)?;
        self.kept_parts_in(&mut scope, &sheet.passthrough)?;
        for (name, cell) in &sheet.cells {
            self.cell(None, name.as_str(), cell)?;
            self.kept_by_cell(&mut scope, cell)?;
        }
        for section in &sheet.sections {
            let mark = scope.mark();
            self.section(&mut scope, section)?;
            scope.cut_back(mark);
        }
        Ok(())
    }

    fn section<'a>(&mut self, scope: &mut refs::Scope<'a>, section: &'a Section) -> Result<(), Refusal> {
        self.meter.charge(1 + section.cells.len())?;
        self.enter_attrs(scope, &section.raw)?;
        self.kept_parts_in(scope, &section.passthrough)?;
        let section_name = section.name.as_str();
        for (name, cell) in &section.cells {
            self.cell(Some(section_name), name.as_str(), cell)?;
            self.kept_by_cell(scope, cell)?;
        }
        for row in &section.rows {
            self.meter.charge(1 + row.cells.len())?;
            let mark = scope.mark();
            self.enter_attrs(scope, &row.raw)?;
            self.kept_parts_in(scope, &row.passthrough)?;
            for (name, cell) in &row.cells {
                self.cell(Some(section_name), name.as_str(), cell)?;
                self.kept_by_cell(scope, cell)?;
            }
            scope.cut_back(mark);
        }
        Ok(())
    }

    /// The text of a shape keeps elements the model has no field for (`TextPart::Raw`).
    fn kept_by_text<'a>(&mut self, text: &'a Text, owner: &'a RawAttrs) -> Result<(), Refusal> {
        // By reference: the nodes are walked where they are, and a large one is charged as it is walked and not copied first.
        self.kept_nodes(&[owner], text.parts.iter().filter_map(|part| if let TextPart::Raw(node) = part { Some(node) } else { None }))
    }

    fn shapes<'a>(&mut self, list: &'a ShapeList) -> Result<(), Refusal> {
        let mut work: Vec<(&'a ShapeList, usize)> = vec![(list, 1)];
        while let Some((level, depth)) = work.pop() {
            for shape in level.iter() {
                self.meter.charge(1)?;
                self.sheet(&shape.sheet, &shape.raw, true)?;
                self.kept_parts(&shape.passthrough, &[&shape.raw])?;
                self.kept_attrs(&shape.raw)?;
                if let Some(text) = &shape.text {
                    self.kept_by_text(text, &shape.raw)?;
                }
                if let Some(foreign) = &shape.foreign {
                    self.kept_parts(&foreign.passthrough, &[&shape.raw, &foreign.attrs])?;
                    self.kept_attrs(&foreign.attrs)?;
                    if foreign.rel_id.is_some() || (foreign.picture.is_some() && !self.carries_pictures) {
                        self.pictures += 1;
                    }
                }
                if shape.master.is_some()
                    || shape.master_shape.is_some()
                    || shape.raw.get("Master").is_some()
                    || shape.raw.get("MasterShape").is_some()
                {
                    self.strips_masters = true;
                }
                if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                    work.push((&shape.children, depth + 1));
                }
            }
        }
        Ok(())
    }
}

/// A GUID as it is compared: trimmed, in capitals.
pub(crate) fn guid_key(text: &str) -> String {
    text.trim().to_ascii_uppercase()
}

fn same_guid(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// The `ID` of the master of `doc` that is the same as `source` by its ids (`docs/commands/stencils.md`), if there is one.
pub fn find_same_master(doc: &Document, source: &Master, identity: Identity) -> Option<u32> {
    let (unique, base) = (source.unique_id.as_deref(), source.raw.get("BaseID"));
    if identity.unique_is_unique
        && let Some(u) = unique
    {
        let found = doc.masters.iter().find(|m| {
            m.unique_id.as_deref().is_some_and(|x| same_guid(x, u)) && !matches!((base, m.raw.get("BaseID")), (Some(a), Some(b)) if !same_guid(a, b))
        });
        if let Some(m) = found {
            return Some(m.id);
        }
    }
    if identity.base_is_unique
        && let Some(b) = base
    {
        let mut first = None;
        for m in doc.masters.iter() {
            if m.raw.get("BaseID").is_some_and(|x| same_guid(x, b)) {
                if source.name_u.is_some() && m.name_u == source.name_u {
                    return Some(m.id);
                }
                first.get_or_insert(m.id);
            }
        }
        return first;
    }
    None
}

/// Brings master `position` of `from` into `doc`: the master of `doc` that is the same, or a copy added with what it depends on (
/// `docs/commands/stencils.md`: styles, colour table entries and faces). `doc` may be changed when this fails after it has begun to add; it fails
/// before then for every reason but a limit met while adding, which is checked first, so a caller that edits a copy (as `Session::edit` does) loses
/// nothing.
pub(crate) fn bring_master(doc: &mut Document, from: &Document, position: usize, identity: Identity) -> Result<Brought, Refusal> {
    bring_with(doc, from, position, identity, MAX_BRING_NODES)
}

/// [`bring_master`] with a meter of `budget` nodes, which a test sets small.
pub(crate) fn bring_with(doc: &mut Document, from: &Document, position: usize, identity: Identity, budget: usize) -> Result<Brought, Refusal> {
    Copying::new(budget, false).bring(doc, from, position, identity)
}

/// A colour as the tables compare it: trimmed, in capitals.
fn rgb_key(rgb: &str) -> String {
    rgb.trim().to_ascii_uppercase()
}

/// The colour numbers of `used` in the target: found by colour, else the same number if it is free, else the lowest free. **Both tables are
/// indexed once** (a table holds up to 4,096 entries and `used` up to as many numbers as the meter lets cells be visited, so a scan of a
/// table for each number would be a million times four thousand compares): the work is the two tables' lengths and the numbers used.
fn plan_colours(doc: &Document, from: &Document, used: &BTreeSet<u32>, meter: &mut Meter) -> Result<(HashMap<u32, u32>, Vec<ColorEntry>), Refusal> {
    let examined = from.colors.len().saturating_add(doc.colors.len());
    meter.charge(examined.saturating_add(used.len()))?;
    crate::tally::stencil::colour_table_examined(examined);
    let mut source: HashMap<u32, &ColorEntry> = HashMap::with_capacity(from.colors.len());
    for entry in from.colors.iter() {
        source.entry(entry.ix).or_insert(entry);
    }
    let mut by_rgb: HashMap<String, u32> = HashMap::with_capacity(doc.colors.len());
    for entry in doc.colors.iter() {
        by_rgb.entry(rgb_key(&entry.rgb)).or_insert(entry.ix);
    }
    let mut map: HashMap<u32, u32> = HashMap::new();
    let mut added: Vec<ColorEntry> = Vec::new();
    let mut taken: HashSet<u32> = doc.colors.iter().map(|e| e.ix).collect();
    for &ix in used {
        let Some(wanted) = source.get(&ix) else { continue };
        let key = rgb_key(&wanted.rgb);
        if let Some(known) = by_rgb.get(&key) {
            map.insert(ix, *known);
            continue;
        }
        if doc.colors.len().saturating_add(added.len()) >= MAX_COLOR_ENTRIES {
            return Err(Refusal::Limit("colour table entries"));
        }
        let at = if taken.contains(&ix) { (24..=253).find(|n| !taken.contains(n)).ok_or(Refusal::ColourTableFull)? } else { ix };
        taken.insert(at);
        map.insert(ix, at);
        by_rgb.insert(key, at);
        added.push(ColorEntry { ix: at, rgb: Arc::clone(&wanted.rgb) });
    }
    Ok((map, added))
}

/// The faces of `names` that the target lacks and the source has, with the attributes they had. **Every face of a name comes, in the source's order**: the faces an `.odg` declares are several of
/// one family, the name a cell calls a face by, and a text the master holds names one of them by the declaration's own name (GATE1622-CROSS-FONTNAME: one face of the name came, the last, and
/// the names the other declarations gave were left with no face to be written).
fn plan_faces(doc: &Document, from: &Document, names: &BTreeSet<String>) -> Result<Vec<FaceName>, Refusal> {
    let have: HashSet<&str> = doc.fonts.iter().map(|f| &*f.name_u).collect();
    let mut source: HashMap<&str, Vec<&FaceName>> = HashMap::new();
    for face in from.fonts.iter() {
        source.entry(&*face.name_u).or_default().push(face);
    }
    let mut added = Vec::new();
    for name in names {
        if have.contains(name.as_str()) {
            continue;
        }
        if let Some(faces) = source.get(name.as_str()) {
            added.extend(faces.iter().map(|face| (*face).clone()));
        }
    }
    // The cap is on what the copy adds: a drawing that already holds more faces than that can still take a master that names none of them.
    if !added.is_empty() && doc.fonts.len().saturating_add(added.len()) > MAX_FACES {
        return Err(Refusal::Limit("face names"));
    }
    Ok(added)
}

/// The attributes of `raw` but those called `names`.
fn without(raw: &RawAttrs, names: &[&str]) -> RawAttrs {
    if raw.iter().all(|(name, _)| !names.contains(&name)) {
        return raw.clone();
    }
    RawAttrs::from_pairs(raw.iter().filter(|(name, _)| !names.contains(name)))
}

/// The cell with its colour number changed, if it is a colour cell that holds a number the map changes.
fn recolour(name: &str, cell: &Cell, map: &HashMap<u32, u32>) -> Option<Cell> {
    if !COLOUR_CELLS.contains(&name) {
        return None;
    }
    let ix = plain_index(cell)?;
    let new = *map.get(&ix)?;
    if new == ix {
        return None;
    }
    let mut changed = cell.clone();
    changed.value = Some(Value::from_text(&new.to_string()));
    Some(changed)
}

fn recolour_section(section: &Arc<Section>, map: &HashMap<u32, u32>, meter: &mut Meter) -> Result<Option<Section>, Refusal> {
    let mut out: Option<Section> = None;
    meter.charge(section.cells.len())?;
    for (name, cell) in &section.cells {
        if let Some(c) = recolour(name.as_str(), cell, map) {
            out.get_or_insert_with(|| (**section).clone()).cells.insert(name.clone(), c);
        }
    }
    for (at, row) in section.rows.iter().enumerate() {
        meter.charge(1 + row.cells.len())?;
        let mut changed: Option<Row> = None;
        for (name, cell) in &row.cells {
            if let Some(c) = recolour(name.as_str(), cell, map) {
                changed.get_or_insert_with(|| (**row).clone()).cells.insert(name.clone(), c);
            }
        }
        if let Some(row) = changed
            && let Some(slot) = out.get_or_insert_with(|| (**section).clone()).rows.get_mut(at)
        {
            *slot = Arc::new(row);
        }
    }
    Ok(out)
}

/// The sheet with its links `links` and the colour numbers of `map` changed; the very sheet when that changes nothing.
fn remap_sheet(sheet: &Arc<Sheet>, links: Links, map: Option<&HashMap<u32, u32>>, meter: &mut Meter) -> Result<Arc<Sheet>, Refusal> {
    let mut out: Option<Sheet> = None;
    if links != sheet.links {
        let copy = out.get_or_insert_with(|| (**sheet).clone());
        copy.links = links;
        // The old link's text is in `raw` when the file wrote it as `03`: raw wins on a write, so a link rewritten here would revert to it.
        copy.raw = without(&copy.raw, &LINK_ATTRS);
    }
    if let Some(map) = map {
        meter.charge(sheet.cells.len())?;
        for (name, cell) in &sheet.cells {
            if let Some(c) = recolour(name.as_str(), cell, map) {
                out.get_or_insert_with(|| (**sheet).clone()).cells.insert(name.clone(), c);
            }
        }
        for (at, section) in sheet.sections.iter().enumerate() {
            meter.charge(1)?;
            if let Some(changed) = recolour_section(section, map, meter)?
                && let Some(slot) = out.get_or_insert_with(|| (**sheet).clone()).sections.get_mut(at)
            {
                *slot = Arc::new(changed);
            }
        }
    }
    Ok(out.map_or_else(|| Arc::clone(sheet), Arc::new))
}

/// The shapes of `list` as the copy has them: each shape that a link, a colour or the loss of its master changes is a new `Arc`, every other is shared.
fn remap_list(list: &ShapeList, maps: &Maps, meter: &mut Meter, depth: usize, masters: Masters) -> Result<Option<ShapeList>, Refusal> {
    if depth > MAX_SHAPE_DEPTH {
        return Ok(None);
    }
    let mut changed = false;
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
    for shape in list.iter() {
        meter.charge(1)?;
        let sheet = remap_sheet(&shape.sheet, maps.links(shape.sheet.links), maps.recolours.then_some(&maps.colours), meter)?;
        let children = if shape.children.is_empty() { None } else { remap_list(&shape.children, maps, meter, depth + 1, masters)? };
        let loses_a_master = masters == Masters::TakenOut
            && (shape.master.is_some()
                || shape.master_shape.is_some()
                || shape.raw.get("Master").is_some()
                || shape.raw.get("MasterShape").is_some());
        if Arc::ptr_eq(&sheet, &shape.sheet) && children.is_none() && !loses_a_master {
            out.push(Arc::clone(shape));
            continue;
        }
        changed = true;
        let mut copy = Shape::clone(shape);
        if masters == Masters::TakenOut {
            copy.master = None;
            copy.master_shape = None;
            copy.raw = without(&copy.raw, &["Master", "MasterShape"]);
        }
        copy.sheet = sheet;
        if let Some(children) = children {
            copy.children = children;
        }
        out.push(Arc::new(copy));
    }
    Ok(changed.then(|| ShapeList::from_vec(out)))
}

/// Works out what bringing `source` into `doc` adds, and the master to add, without changing `doc`.
fn plan(doc: &Document, from: &Document, source: &Master, copy: &mut Copying) -> Result<Plan, Refusal> {
    if doc.masters.len() >= MAX_MASTERS {
        return Err(Refusal::Limit("masters"));
    }
    let carried = copy.carried;
    let mut sv = Survey::new(copy.meter.budget, carried);
    sv.meter = copy.meter;
    sv.sheet(&source.sheet, &source.raw, true)?;
    sv.kept_attrs(&source.raw)?;
    sv.kept_parts(&source.passthrough, &[&source.raw])?;
    // The `Connect` rows the master holds keep what they have no field for too.
    for connect in source.connects.iter() {
        sv.meter.charge(1)?;
        sv.kept_attrs(&connect.raw)?;
    }
    sv.shapes(&source.shapes)?;
    // What the stencil's file holds beside the master is that file's and not this drawing's: the name of the master's part in the package it was read from, the `Rel` of its row and the
    // attributes of its part's root but the prefixes it declared. The drawing's package names its own parts, and two masters from two stencils would otherwise name one. What is
    // the master's own stays: the nodes its `Shapes` and `Connects` hold beside the shapes, and whether its row had a `PageSheet`. **What stays is charged and walked before it is kept**
    // (`Survey::master_slot`): it is the master's content as its shapes are. **A reference among it to a part of the stencil's package is taken out, and the answer says so**
    // (`refs::leave_package_for_another`): the master's part in the drawing has no row for it, and the rest of what the master keeps is worth keeping.
    let mut master = source.clone();
    master.leave_package();
    let pictures = sv.pictures;
    sv.master_slot(&master)?;
    let in_slot = sv.pictures.saturating_sub(pictures);
    sv.pictures = pictures;
    let stripped = if in_slot > 0 { refs::leave_package_for_another(&mut master) } else { 0 };
    if sv.pictures > 0 {
        return Err(Refusal::Pictures(sv.pictures));
    }
    let roots = sv.links.clone();
    let reached = copy.styles.reach(from, &roots, &mut sv)?;
    // The styles the master reaches are looked at too: a relationship kept in one of them is a reference to a part the drawing will not have.
    if sv.pictures > 0 {
        return Err(Refusal::Pictures(sv.pictures));
    }
    let (colour_map, colours) = plan_colours(doc, from, &sv.colours, &mut sv.meter)?;
    let faces = plan_faces(doc, from, &sv.faces)?;
    let (style_map, styles) = copy.styles.plan(doc, &reached, &roots, &colour_map, &mut sv.meter)?;
    let recolours = colour_map.iter().any(|(a, b)| a != b);
    let maps = Maps { styles: style_map, colours: colour_map, recolours };
    // The copy's `ID` is the one the drawing gives it: the text of the stencil's (`ID="05"`) is in `raw`, which wins on a write, so it is not kept.
    master.raw = without(&source.raw, &["ID"]);
    if !maps.is_identity(&roots) || sv.strips_masters {
        master.sheet = remap_sheet(&source.sheet, maps.links(source.sheet.links), maps.recolours.then_some(&maps.colours), &mut sv.meter)?;
        if let Some(shapes) = remap_list(&source.shapes, &maps, &mut sv.meter, 1, Masters::TakenOut)? {
            master.shapes = shapes;
        }
    }
    let mut notes = Vec::new();
    if stripped > 0 {
        notes.push(left_out_words(stripped, "the stencil's"));
    }
    if sv.uses > 0 && !carried {
        notes.push("formulas of this master call USE() to name other masters, which are not copied".to_owned());
    }
    copy.meter = sv.meter;
    Ok(Plan { master, styles, colours, faces, notes })
}

/// What `shapes` (with their members) and `masters` use of `from`: what a copy that crosses to another drawing carries of its styles, colour table and face names.
pub(crate) fn used_by(from: &Document, shapes: &ShapeList, masters: &[Arc<Master>]) -> Result<Used, Refusal> {
    let mut sv = Survey::new(MAX_PASTE_NODES, true);
    sv.shapes(shapes)?;
    for master in masters {
        sv.sheet(&master.sheet, &master.raw, true)?;
        sv.shapes(&master.shapes)?;
    }
    let roots = sv.links.clone();
    let mut copied = Styles::default();
    let reached = copied.reach(from, &roots, &mut sv)?;
    let styles = copied.sources(&reached);
    Ok(Used { styles, colours: sv.colours, faces: sv.faces })
}

/// The shapes of a copy from `from`, which hold no master of `doc`'s but their own, with the styles, colours and faces they use brought into `doc` as a master's are: each
/// style link and colour number of theirs is the one of `doc`. `doc` may be changed when this fails after it has begun to add, which a caller that edits a copy loses nothing by.
pub(crate) fn bring_shapes(doc: &mut Document, from: &Document, shapes: &ShapeList) -> Result<ShapeList, Refusal> {
    let mut sv = Survey::new(MAX_PASTE_NODES, true);
    sv.shapes(shapes)?;
    let roots = sv.links.clone();
    let mut copied = Styles::default();
    let reached = copied.reach(from, &roots, &mut sv)?;
    let (colour_map, colours) = plan_colours(doc, from, &sv.colours, &mut sv.meter)?;
    let faces = plan_faces(doc, from, &sv.faces)?;
    let (style_map, styles) = copied.plan(doc, &reached, &roots, &colour_map, &mut sv.meter)?;
    let recolours = colour_map.iter().any(|(a, b)| a != b);
    let maps = Maps { styles: style_map, colours: colour_map, recolours };
    let mapped = if maps.is_identity(&roots) { None } else { remap_list(shapes, &maps, &mut sv.meter, 1, Masters::Kept)? };
    for style in styles {
        doc.add_style(style).map_err(|_| Refusal::Limit("styles"))?;
    }
    if !colours.is_empty() {
        Arc::make_mut(&mut doc.colors).extend(colours);
    }
    if !faces.is_empty() {
        Arc::make_mut(&mut doc.fonts).extend(faces);
    }
    Ok(mapped.unwrap_or_else(|| shapes.clone()))
}

/// The words that say a master's references to parts of the package it came from were left out (`refs::leave_package_for_another`): `whose` is the package's owner ("the stencil's").
pub(crate) fn left_out_words(n: usize, whose: &str) -> String {
    format!(
        "{n} reference(s) to parts of {whose} file in what the master keeps beside its shapes were left out: the drawing does not have those parts, so they would lead nowhere"
    )
}

/// The `UniqueID` of the copy: the source's if the target holds none like it, else one of ours that it does not. **"Like it" is the first three groups**: the VSDX
/// application keeps no more of a `UniqueID`, so a master whose `UniqueID` starts as the copy's is the same master there, and the copy gets one of its own then (a hash of the source's, of a
/// version 4 form, whose first three groups no master of the target has). A text that is no GUID of five groups is held whole.
pub(in crate::stencil) fn unique_id_for(doc: &Document, source: Option<&str>) -> Option<Arc<str>> {
    let source = source?;
    let taken: HashSet<String> = doc.masters.iter().filter_map(|m| m.unique_id.as_deref()).map(unique::prefix_key).collect();
    if !taken.contains(&unique::prefix_key(source)) {
        return Some(Arc::from(source));
    }
    // A hash that lands on a taken prefix is tried again; the tries are as many as there are masters and a few more, so that a hostile drawing cannot hold the loop.
    let tries = u64::try_from(taken.len()).unwrap_or(u64::MAX).saturating_add(64);
    (1..=tries).map(|n| unique::renewed(source, n)).find(|g| !taken.contains(&unique::prefix_key(g))).map(|g| Arc::from(g.as_str()))
}

/// Writes the plan into `doc`.
fn apply(doc: &mut Document, plan: Plan) -> Result<Brought, Refusal> {
    let Plan { mut master, styles, colours, faces, notes } = plan;
    let id = doc.masters.iter().map(|m| m.id).max().map_or(Some(1), |h| h.checked_add(1)).ok_or(Refusal::Limit("master ids"))?.max(1);
    master.id = id;
    let plan_unique = master.unique_id.clone();
    master.unique_id = unique_id_for(doc, master.unique_id.as_deref());
    let mut notes = notes;
    if let (Some(was), Some(now)) = (plan_unique.as_deref(), master.unique_id.as_deref())
        && was != now
    {
        // A `UniqueID` is renewed when the target would hold it twice (the first three groups are all the VSDX application keeps), and the copy says so.
        notes.push(format!(
            "the drawing already has a master whose UniqueID starts as {}, so the copy has {}",
            crate::text::shown(was, 64),
            crate::text::shown(now, 64)
        ));
    }
    let brought = Brought { id, added: true, styles_added: styles.len(), colours_added: colours.len(), faces_added: faces.len(), notes };
    for style in styles {
        doc.add_style(style).map_err(|_| Refusal::Limit("styles"))?;
    }
    if !colours.is_empty() {
        Arc::make_mut(&mut doc.colors).extend(colours);
    }
    if !faces.is_empty() {
        Arc::make_mut(&mut doc.fonts).extend(faces);
    }
    doc.add_master(master).map_err(|_| Refusal::Limit("masters"))?;
    Ok(brought)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/bring/tests.rs"]
mod tests;
