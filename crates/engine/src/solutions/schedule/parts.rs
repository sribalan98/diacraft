//! What the schedule builders share: the writes of one build, gathered by shape and made at once with one recalculation; reading a shape's cells; the shapes beside a shape that are tied to it
//! (`User.<tie>` holds its `ID`), and the copies of them a paste names by their own `ID`s; dropping the hidden parts a build is made of; and the members a build makes of its own.

mod cellbox;
mod writes;

pub(crate) use cellbox::Cellbox;

pub(crate) use writes::Writes;

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::cells_of;
use diacraft_doc::{
    Cell, CellAddr, CellName, Document, FormulaSlot, Links, MAX_SHAPE_DEPTH, Master, Owner, Row, RowKey, Rows, Section, SectionKey, Shape, ShapeList,
    ShapeRef, ShapeType, Sheet, SheetRef, Text, TextPart, Value,
};

use crate::draw::{self, Problem, require_shape};
use crate::stencil::{self, MasterSpec, number_text};

/// The `User` rows that hold the `ID` of a shape as a plain number: the frame a part of a Gantt chart belongs to, the timeline a mark or a milestone stands on, and the shape a synchronized one
/// follows. No formula can name them, for an `.odg` holds no formula of one shape that reads another.
const ID_ROWS: [&str; 3] = ["GanttChart", "Timeline", "Follows"];

/// One page's shapes by `ID`, found in one walk of it, and one reader for every cell read of them.
pub(crate) struct PageRead<'a> {
    page: u32,
    at: HashMap<u32, ShapeRef>,
    reader: draw::Reader<'a>,
}

impl<'a> PageRead<'a> {
    pub(crate) fn new(doc: &'a Document, page: u32) -> PageRead<'a> {
        PageRead { page, at: page_shapes(doc, page), reader: draw::Reader::new(doc) }
    }

    /// Shape `id`, if it is on the page.
    pub(crate) fn shape(&self, id: u32) -> Option<&'a Arc<Shape>> {
        self.reader.resolver().shape(self.at.get(&id)?)
    }

    /// The master a shape is an instance of, among the built-in ones: its id.
    pub(crate) fn master_id(&self, id: u32) -> Option<&'static str> {
        let shape = self.shape(id)?;
        let master = self.reader.resolver().master(shape.master?)?;
        let guid = master.raw.get("BaseID").or(master.unique_id.as_deref())?;
        let stencil = stencil::builtin_stencil(stencil::stencil_of_guid(guid)?)?;
        stencil.masters().iter().find(|spec| spec.identities().iter().any(|own| own.eq_ignore_ascii_case(guid.trim()))).map(|spec| spec.id)
    }

    /// The cell `addr` of shape `id` as the shape holds it or inherits it: its value's text and its unit.
    pub(crate) fn text_of(&self, id: u32, addr: &CellAddr) -> Option<(String, Option<String>)> {
        let at = self.at.get(&id)?;
        let found = self.reader.resolver().resolve(&SheetRef::Shape(at.clone()), addr)?;
        let cell = found.value.cell?;
        Some((cell.value.as_ref()?.text().to_owned(), cell.unit.as_deref().map(str::to_owned)))
    }

    /// The number the cell `addr` of shape `id` holds or inherits; `None` for no number. A date is its serial.
    pub(crate) fn number_of(&self, id: u32, addr: &CellAddr) -> Option<f64> {
        let (text, unit) = self.text_of(id, addr)?;
        number_from_text(&text, unit.as_deref())
    }

    /// The number of a cell of the shape's own frame (`PinX`, `Width`), worked out.
    pub(crate) fn frame_number(&self, id: u32, name: &str) -> Option<f64> {
        let at = self.at.get(&id)?;
        let n = self.reader.number(&SheetRef::Shape(at.clone()), name);
        n.is_finite().then_some(n)
    }

    /// The page's drawing units to an inch of paper.
    pub(crate) fn units_per_inch(&self) -> f64 {
        draw::units_per_inch(self.reader.doc(), self.page)
    }

    /// The `ID`s of the page's own shapes, in the order of the page.
    pub(crate) fn tops(&self) -> impl Iterator<Item = u32> {
        self.reader.doc().page(self.page).into_iter().flat_map(|p| p.shapes.iter().map(|s| s.id))
    }

    /// Whether the shapes `a` and `b` stand in one list: both on the page, or both members of one group, so that their places are told in one frame.
    pub(crate) fn stand_together(&self, a: u32, b: u32) -> bool {
        matches!((self.at.get(&a), self.at.get(&b)), (Some(a), Some(b)) if holder(a) == holder(b))
    }

    /// The shapes that stand beside `owner` (on the page, or among the members of the group it is in) whose `User.<tie>` holds its `ID`, in the order of their list; the page's own shapes for an
    /// `owner` that is not on the page.
    pub(crate) fn tied(&self, tie: &str, owner: u32) -> Vec<u32> {
        let up = self.at.get(&owner).map_or(&[][..], holder);
        let page = Owner::Page(self.page);
        let list = if up.is_empty() {
            self.reader.doc().page(self.page).map(|p| &p.shapes)
        } else {
            self.reader.resolver().shape(&ShapeRef { owner: page, path: up.to_vec() }).map(|group| &group.children)
        };
        let Some(list) = list else { return Vec::new() };
        let addr = user(tie);
        let mut out = Vec::new();
        for (at, shape) in list.iter().enumerate() {
            let Ok(index) = u32::try_from(at) else { break };
            let mut path = up.to_vec();
            path.push(index);
            let sheet = SheetRef::Shape(ShapeRef { owner: page, path });
            let holds = self
                .reader
                .resolver()
                .resolve(&sheet, &addr)
                .and_then(|found| found.value.cell)
                .and_then(|cell| cell.value.as_ref()?.number())
                .is_some_and(|n| n == f64::from(owner));
            if holds {
                out.push(shape.id);
            }
        }
        out
    }
}

/// A cell holding a number with no unit.
pub(crate) fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A cell holding a length in inches, every digit kept.
pub(crate) fn length(inches: f64) -> Cell {
    Value::from_number(inches).map_or_else(|| Cell::constant(Value::from_text("0")), Cell::constant).with_unit("IN")
}

/// A cell holding a string.
pub(crate) fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A cell holding a date (`DATE`, as the files hold one): the day of `serial`, at midnight.
pub(crate) fn date(serial: f64) -> Cell {
    let iso = diacraft_calc::serial_to_iso(serial).unwrap_or_else(|| "1899-12-30T00:00:00".to_owned());
    Cell::constant(Value::from_text(&iso)).with_unit("DATE")
}

/// The address of a `User` row's value.
pub(crate) fn user(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

/// The address of a Shape Data row's value.
pub(crate) fn prop(row: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), "Value")
}

/// The path of the list the shape at `at` stands in: empty for the page's list, else the path of its group.
fn holder(at: &ShapeRef) -> &[u32] {
    at.path.split_last().map_or(&[], |(_, up)| up)
}

/// The shapes of page `page` by `ID`, in the first place of each in document order.
fn page_shapes(doc: &Document, page: u32) -> HashMap<u32, ShapeRef> {
    let mut found = HashMap::new();
    let Some(p) = doc.page(page) else { return found };
    let mut stack: Vec<(&ShapeList, usize)> = vec![(&p.shapes, 0)];
    let mut path: Vec<u32> = Vec::new();
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        let depth = stack.len();
        path.truncate(depth.saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        if !shape.del {
            found.entry(shape.id).or_insert(ShapeRef { owner: Owner::Page(page), path: path.clone() });
        }
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    found
}

fn number_from_text(text: &str, unit: Option<&str>) -> Option<f64> {
    let n = if unit.is_some_and(|u| u.eq_ignore_ascii_case("DATE")) {
        diacraft_calc::iso_to_serial(text).or_else(|| text.trim().parse().ok())?
    } else {
        text.trim().parse::<f64>().ok()?
    };
    n.is_finite().then_some(n)
}

/// The cell `addr` of shape `id` of `page` as the shape holds it or inherits it: its value's text and its unit.
pub(crate) fn text_of(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<(String, Option<String>)> {
    let at = require_shape(doc, page, id).ok()?;
    let resolver = diacraft_doc::Resolver::new(doc);
    let found = resolver.resolve(&SheetRef::Shape(at), addr)?;
    let cell = found.value.cell?;
    Some((cell.value.as_ref()?.text().to_owned(), cell.unit.as_deref().map(str::to_owned)))
}

/// The number the cell `addr` of shape `id` holds or inherits; `None` for no number. A date is its serial.
pub(crate) fn number_of(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let (text, unit) = text_of(doc, page, id, addr)?;
    number_from_text(&text, unit.as_deref())
}

/// The number of a cell of the shape's own frame (`PinX`, `Width`), worked out.
pub(crate) fn frame_number(doc: &Document, page: u32, id: u32, name: &str) -> Option<f64> {
    let at = require_shape(doc, page, id).ok()?;
    let n = draw::Reader::new(doc).number(&SheetRef::Shape(at), name);
    n.is_finite().then_some(n)
}

/// The master a shape is an instance of, among the built-in ones: its id.
pub(crate) fn master_id(doc: &Document, page: u32, id: u32) -> Option<&'static str> {
    let at = require_shape(doc, page, id).ok()?;
    let master = doc.master(doc.shape(&at)?.master?)?;
    let guid = master.raw.get("BaseID").or(master.unique_id.as_deref())?;
    let stencil = stencil::builtin_stencil(stencil::stencil_of_guid(guid)?)?;
    stencil.masters().iter().find(|spec| spec.identities().iter().any(|own| own.eq_ignore_ascii_case(guid.trim()))).map(|spec| spec.id)
}

/// The shapes beside `owner` on `page` whose `User.<tie>` holds its `ID` ([`PageRead::tied`]).
pub(crate) fn tied(doc: &Document, page: u32, tie: &str, owner: u32) -> Vec<u32> {
    PageRead::new(doc, page).tied(tie, owner)
}

/// The rows of [`ID_ROWS`] of `sheet` that name a shape by a plain number: each row's name, the `ID` it names and its cell.
fn ties(sheet: &Sheet) -> Vec<(&'static str, u32, &Cell)> {
    let Some(rows) = sheet.section(&SectionKey::new("User", None)) else { return Vec::new() };
    ID_ROWS
        .iter()
        .filter_map(|name| {
            let cell = rows.row(&RowKey::name(name))?.cells.get("Value")?;
            // A formula that is more than a number says where it points itself: `Sheet.<id>!` is mapped with the others.
            if matches!(&cell.formula, FormulaSlot::Local(f) if f.source.trim().parse::<f64>().is_err()) {
                return None;
            }
            let n = cell.value.as_ref()?.number().filter(|n| *n >= 1.0 && n.fract() == 0.0 && *n < f64::from(u32::MAX))?;
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole number held from 1 to below 2^32 just above")]
            let id = n as u32;
            Some((*name, id, cell))
        })
        .collect()
}

/// The cell of a row of [`ID_ROWS`] that names the shape `id`, with what else `of` holds.
fn tie_cell(of: &Cell, id: u32) -> Cell {
    Cell { formula: FormulaSlot::Absent, value: Some(Value::from_text(&number_text(f64::from(id)))), error: None, ..of.clone() }
}

/// A sheet whose rows of [`ID_ROWS`] name the copies of the shapes they named (`map` gives the `ID` of the copy of each shape copied), and that has no such row for a shape that was not
/// copied. The same sheet (one more reference to it) when no row of its own names a shape.
pub(crate) fn remap_ties(sheet: &Arc<Sheet>, map: &HashMap<u32, u32>) -> Arc<Sheet> {
    let named = ties(sheet);
    if named.is_empty() {
        return Arc::clone(sheet);
    }
    let mut next = (**sheet).clone();
    let mut gone = Vec::new();
    for (name, old, cell) in named {
        let Some(new) = map.get(&old) else {
            gone.push(name);
            continue;
        };
        // The cell is there, so the sheet has room for it.
        if next.set_cell(&user(name), tie_cell(cell, *new)).is_err() {
            return Arc::clone(sheet);
        }
    }
    if !gone.is_empty()
        && let Ok(section) = next.section_mut(&SectionKey::new("User", None))
    {
        section.retain_rows(|row| !row.name.as_deref().is_some_and(|name| gone.contains(&name)));
    }
    Arc::new(next)
}

/// Gives each shape of the instance of `master` just dropped at `at` of `page` its own rows of [`ID_ROWS`], in place of the ones it reads from the master's shape it stands for, which name the
/// master's shapes: each names the shape the drop made for the one named, or holds 0, which names none, when the drop made none.
pub(crate) fn tie_dropped(doc: &mut Document, page: u32, at: &ShapeRef, master: &Master) -> Result<(), Problem> {
    let mut of: HashMap<u32, &Shape> = HashMap::new();
    let mut lists = vec![&master.shapes];
    while let Some(list) = lists.pop() {
        for shape in list.iter().filter(|shape| !shape.del) {
            of.insert(shape.id, shape);
            lists.push(&shape.children);
        }
    }
    if of.values().all(|shape| ties(&shape.sheet).is_empty()) {
        return Ok(());
    }
    // The instance of a master of one shape stands for it; the group made of several stands for none of them.
    let mut tops = master.shapes.iter().filter(|shape| !shape.del);
    let only = match (tops.next(), tops.next()) {
        (Some(one), None) => Some(one.id),
        _ => None,
    };
    // Each shape dropped that stands for a shape of the master: its place, its `ID` and the `ID` of the master's shape.
    let dropped: Vec<(ShapeRef, u32, u32)> = std::iter::once(at.clone())
        .chain(draw::below(doc, at))
        .filter_map(|place| {
            let shape = doc.shape(&place)?;
            let stands_for = if place == *at { only } else { shape.master_shape }?;
            let id = shape.id;
            Some((place, id, stands_for))
        })
        .collect();
    let map: HashMap<u32, u32> = dropped.iter().map(|(_, id, stands_for)| (*stands_for, *id)).collect();
    for (place, _, stands_for) in &dropped {
        let Some(held) = of.get(stands_for) else { continue };
        for (name, named, cell) in ties(&held.sheet) {
            let shape = draw::shape_mut(doc, page, &place.path).ok_or_else(|| Problem::failed("the new shape went away"))?;
            let tied = tie_cell(cell, map.get(&named).copied().unwrap_or(0));
            shape.counted_sheet().set_cell(&user(name), tied).map_err(|why| Problem::failed(why.to_string()))?;
        }
    }
    Ok(())
}

/// The built-in master `id`.
pub(crate) fn spec(id: &str) -> Result<&'static MasterSpec, Problem> {
    stencil::find_master(id).ok_or_else(|| Problem::failed(format!("the built-in master {id} is missing")))
}

/// Drops the master `id` of the stencil `stencil` centred at (`x`, `y`) drawing units, its `ID` above `above`, on the layers it names → the new shape's `ID`.
pub(crate) fn drop_part(doc: &mut Document, page: u32, stencil: &str, id: &str, (x, y): (f64, f64), above: u32) -> Result<u32, Problem> {
    let spec = spec(id)?;
    let info = draw::drop_shape_from(doc, page, spec, (x, y), above, draw::Follow::Page, Some(stencil))?;
    Ok(info.id)
}

/// Deletes the shapes `ids` of `page`, if any.
pub(crate) fn delete(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let ids: Vec<u32> = ids.iter().copied().collect::<BTreeSet<u32>>().into_iter().collect();
    if ids.is_empty() {
        return Ok(());
    }
    draw::delete_shapes(doc, page, &ids).map(|_| ())
}

/// [`delete`] of the parts `ids` of a chart that is about to be built again, writing the shapes `written` too: none of either may be on a locked layer, asked before the first
/// write.
pub(crate) fn delete_unlocked(doc: &mut Document, page: u32, written: &[u32], ids: &[u32]) -> Result<(), Problem> {
    draw::layers::refuse_locked(doc, page, &[written, ids].concat())?;
    draw::layers::refuse_locked_in_group(doc, page, ids, "deleted")?;
    delete(doc, page, ids)
}

/// The highest `ID` the page holds, nested shapes counted, or `above` if higher.
pub(crate) fn highest(doc: &Document, page: u32, above: u32) -> u32 {
    draw::page_stats(doc, page).map_or(above, |(high, _)| high.max(above))
}

fn row(ix: Option<u32>, name: Option<&str>, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let cells = cells_of(cells.into_iter().map(|(name, cell)| (CellName::new(name), cell)));
    Arc::new(Row { ix, name: name.map(Arc::from), row_type: row_type.map(Arc::from), cells, ..Row::default() })
}

fn section(name: &str, ix: Option<u32>, flags: Vec<(&str, Cell)>, rows: Vec<Arc<Row>>) -> Arc<Section> {
    let cells = cells_of(flags.into_iter().map(|(name, cell)| (CellName::new(name), cell)));
    Arc::new(Section { cells, rows: Rows::from(rows), ..Section::new(name, ix) })
}

/// A formula with the value it gives now, in inches.
fn worked(formula: &str, value: f64) -> Cell {
    Cell::with_formula(formula, Value::from_number(value)).with_unit("IN")
}

/// The shape of a member a build makes, `id` its `ID`: a box (a `Geometry` section of its outline), its fill and line, and its words in the format it asks. Every formula holds the value it
/// gives, so the shape is whole when it is put on the page.
pub(crate) fn member_shape(id: u32, b: &Cellbox) -> Shape {
    let (w, h) = b.size;
    let mut cells: Vec<(&str, Cell)> = vec![
        ("PinX", length(b.at.0)),
        ("PinY", length(b.at.1)),
        ("Width", length(w)),
        ("Height", length(h)),
        ("LocPinX", worked("Width*0.5", w / 2.0)),
        ("LocPinY", worked("Height*0.5", h / 2.0)),
        ("Angle", number(0.0)),
        ("FlipX", number(0.0)),
        ("FlipY", number(0.0)),
        ("TxtPinX", worked("Width*0.5", w / 2.0)),
        ("TxtPinY", worked("Height*0.5", h / 2.0)),
        ("TxtWidth", worked("Width*1", w)),
        ("TxtHeight", worked("Height*1", h)),
        ("TxtLocPinX", worked("TxtWidth*0.5", w / 2.0)),
        ("TxtLocPinY", worked("TxtHeight*0.5", h / 2.0)),
        ("VerticalAlign", number(f64::from(b.align.1))),
        ("LeftMargin", Cell::constant(Value::from_text(&number_text(1.5 / 72.0))).with_unit("PT")),
        ("RightMargin", Cell::constant(Value::from_text(&number_text(1.5 / 72.0))).with_unit("PT")),
        ("TopMargin", Cell::constant(Value::from_text(&number_text(1.0 / 72.0))).with_unit("PT")),
        ("BottomMargin", Cell::constant(Value::from_text(&number_text(1.0 / 72.0))).with_unit("PT")),
        ("FillPattern", number(if b.fill.is_some() { 1.0 } else { 0.0 })),
        ("LinePattern", number(if b.line_pt > 0.0 { 1.0 } else { 0.0 })),
        ("LineWeight", Cell::constant(Value::from_text(&number_text(b.line_pt.max(0.0) / 72.0))).with_unit("PT")),
    ];
    if let Some(fill) = &b.fill {
        // A colour written `#RRGGBB` is a constant, as a file holds one: a member a build makes holds no formula that waits for a recalculation.
        cells.push(("FillForegnd", Cell::constant(Value::from_text(fill))));
    }
    let mut sheet = Sheet {
        links: Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells: cells_of(cells.into_iter().map(|(name, cell)| (CellName::new(name), cell))),
        ..Sheet::default()
    };
    let v = |n: f64| length(n);
    let outline = vec![
        row(Some(1), None, Some("MoveTo"), vec![("X", v(0.0)), ("Y", v(0.0))]),
        row(Some(2), None, Some("LineTo"), vec![("X", worked("Width*1", w)), ("Y", v(0.0))]),
        row(Some(3), None, Some("LineTo"), vec![("X", worked("Width*1", w)), ("Y", worked("Height*1", h))]),
        row(Some(4), None, Some("LineTo"), vec![("X", v(0.0)), ("Y", worked("Height*1", h))]),
        row(Some(5), None, Some("LineTo"), vec![("X", v(0.0)), ("Y", v(0.0))]),
    ];
    let flags = vec![("NoFill", number(0.0)), ("NoLine", number(0.0)), ("NoShow", number(0.0)), ("NoSnap", number(0.0))];
    let character = row(
        Some(0),
        None,
        None,
        vec![
            ("Size", Cell::constant(Value::from_text(&number_text(b.points / 72.0))).with_unit("PT")),
            ("Style", number(if b.bold { 1.0 } else { 0.0 })),
        ],
    );
    let paragraph = row(Some(0), None, None, vec![("HorzAlign", number(f64::from(b.align.0)))]);
    let mut sections = vec![
        section("Geometry", Some(0), flags, outline),
        section("Character", None, Vec::new(), vec![character]),
        section("Paragraph", None, Vec::new(), vec![paragraph]),
    ];
    if !b.user.is_empty() {
        let rows = b.user.iter().map(|(name, n)| row(None, Some(name), None, vec![("Value", number(*n))])).collect();
        sections.push(section("User", None, Vec::new(), rows));
    }
    for s in sections {
        sheet.push_section(s);
    }
    let text = (!b.text.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(b.text.as_str()))], ..Text::default() }));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), text, ..Shape::new(id) }
}

/// Puts `members` as the members of the group `id` of `page`, in the place of those it has: the members of a calendar a build makes.
pub(crate) fn replace_members(doc: &mut Document, page: u32, id: u32, members: Vec<Arc<Shape>>) -> Result<(), Problem> {
    let at = require_shape(doc, page, id)?;
    // A member that stands for each of the master's own members (its grid, its title band), holding nothing of its own: it inherits them, and their formulas are worked out on this
    // instance, so the grid hides once the instance's `User.Built` is 1. A master member nothing stands for would be drawn with the master's own values (omitted).
    let master_members: Vec<u32> = doc
        .shape(&at)
        .and_then(|shape| doc.master(shape.master?))
        .and_then(|master| master.shapes.iter().next().map(|top| top.children.iter().map(|m| m.id).collect()))
        .unwrap_or_default();
    let mut next = highest(doc, page, 0).max(members.iter().map(|m| m.id).max().unwrap_or(0));
    let path: Vec<u32> = at.path.to_vec();
    let mut held: HashMap<u32, Arc<Shape>> = HashMap::new();
    if let Some(shape) = doc.shape(&at) {
        for child in shape.children.iter() {
            if let Some(stands_for) = child.master_shape {
                held.entry(stands_for).or_insert_with(|| Arc::clone(child));
            }
        }
    }
    let mut all: Vec<Arc<Shape>> = Vec::with_capacity(master_members.len() + members.len());
    for stands_for in &master_members {
        let child = if let Some(kept) = held.get(stands_for) {
            Arc::clone(kept)
        } else {
            next = next.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
            Arc::new(Shape { id: next, master_shape: Some(*stands_for), ..Shape::default() })
        };
        all.push(child);
    }
    all.extend(members);
    let shape = draw::shape_mut(doc, page, &path).ok_or_else(|| Problem::failed("the calendar went away"))?;
    let kept = std::mem::take(shape);
    *shape = Shape { kind: ShapeType::Group, children: diacraft_doc::ShapeList::from_vec(all), ..kept };
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/schedule/parts/tests.rs"]
mod tests;
