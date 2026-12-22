//! The copy of the drawing a model writer is given for a drawing of the other format ([`given`], [`Given`]): the model writers take the whole model
//! and route what the target cannot say, so this only does what the target needs that the model cannot hold. The drawing the person has is never
//! changed here; a save that adopts the model the file reads as gives it the same cells (`super::adopts_by_working_file`).
//!
//! * `drop_objects` leaves the other format's objects out, each shape showing its picture (`super::hold`). A save to VSDX gives an end glued to the
//!   whole of a shape its glue formulas (`docs/commands/connectors.md`) and a connector the cells that make it routable
//!   On connectors of DiaCraft's alone; [`for_splice`] does the same for a save into a VSDX file.
//! * It gives the field rows (`super::fields`), the text rows (`super::text_rows`, `docs/commands/file.md`) and the unit of a `User`
//!   or `Field` text of a drawing whose units are DiaCraft's to state, the picture box of a picture an `.odg` held
//!   And no style link of an `.odg` instance that is its master's.

mod splice;

pub(crate) use splice::Splice;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Document, Format, Links, MAX_SHAPE_DEPTH, OdfShape, Owner, Page, RawAttrs, Resolver, Shape, ShapeList, ShapeRef, ShapeType,
    SheetRef, Value,
};

use super::Options;
use super::hold::{Left, hold, rewrite_list, rewrite_shapes, without_objects};
use super::{MAX_STEPS, TOO_BIG};
use crate::draw::Reader;
use crate::draw::routable;

/// What the copy handed to a model writer is, and what was done to make it.
#[derive(Debug, Default)]
pub(crate) struct Given {
    /// The copy of the drawing, or `None` when it is given as it is.
    pub doc: Option<Document>,
    /// The objects of the other format that were left out (`drop_objects`).
    pub left: Left,
    /// The shapes that were given the cells of a picture's box.
    pub boxed: u64,
    /// The shapes that were given the glue formulas of an end glued to the whole of a shape.
    pub dressed: u64,
    /// The connectors of DiaCraft's that were given the cells that make them ones the VSDX application routes.
    pub routable: u64,
    /// The shapes whose field rows were given the `Type`, the `Format` or the unit they lacked ([`super::fields`]).
    pub fielded: u64,
    /// The shapes whose text rows past the first were given the cells they lacked ([`super::text_rows`]).
    pub texts: u64,
    /// The shapes read from an `.odg` that were given no style link that is their master's.
    pub unlinked: u64,
    /// The sheets (a shape's, a page's, a master's, the document's) whose `User` or `Field` text was given the unit `STR` it lacked (`diacraft_vsdx::string_units`).
    pub stringed: u64,
}

/// The number a shape's own cell holds.
fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// Whether a shape was read from an `.odg`: it holds the data of an element of one.
fn from_odg(shape: &Shape) -> bool {
    shape.ext.get().is_some_and(|data| data.odf != OdfShape::default())
}

/// A shape that shows a picture it held as an `.odg` frame and has no picture box: it gets the four cells that make the picture fill the shape
/// (`ImgWidth` `Width*1`, `ImgHeight` `Height*1`, the offsets 0). The `.odg` reader gives a frame none, since the
/// frame is the picture, and a `Foreign` shape of a VSDX file draws its picture in the box they say: LibreOffice draws one only with them. `None` for
/// any other shape.
fn boxed(shape: &Shape) -> Option<Shape> {
    let odf = from_odg(shape);
    let picture = shape.foreign.as_ref().is_some_and(|f| f.picture.is_some());
    if shape.kind != ShapeType::Foreign || !odf || !picture || shape.sheet.cell("ImgWidth").is_some() || shape.sheet.cell("ImgHeight").is_some() {
        return None;
    }
    let (width, height) = (number(shape, "Width")?, number(shape, "Height")?);
    let mut own = Shape::clone(shape);
    // The copy's own nodes and its sheet's count the cells, so the four go in as the writers of the model put a cell in.
    let mut counted = own.counted_sheet();
    for (name, cell) in [
        ("ImgOffsetX", Value::from_number(0.0).map(|v| Cell::constant(v).with_unit("IN"))),
        ("ImgOffsetY", Value::from_number(0.0).map(|v| Cell::constant(v).with_unit("IN"))),
        ("ImgWidth", Value::from_number(width).map(|v| Cell::with_formula("Width*1", Some(v)).with_unit("IN"))),
        ("ImgHeight", Value::from_number(height).map(|v| Cell::with_formula("Height*1", Some(v)).with_unit("IN"))),
    ] {
        // A sheet at the most cells it may hold takes no more: the shape is then given no box, as it is without one in the drawing.
        counted.set_cell(&CellAddr::direct(name), cell?).ok()?;
    }
    Some(own)
}

/// The copy of `doc` that the model writer of `target` is given, or none when `doc` is given as it is (see the module documentation).
pub(crate) fn given(doc: &Document, target: Format, options: Options) -> Result<Given, &'static str> {
    let mut out = Given::default();
    let mut steps = 0u64;
    // (A drawing that holds no object has nothing to leave out, which one pass over its parts and shapes says before any copy is made.)
    if options.drop_objects {
        let held = hold(doc)?;
        if (held.object_parts > 0 || held.object_shapes > 0)
            && let Some((without, left)) = without_objects(doc, target)?
        {
            out.doc = Some(without);
            out.left = left;
        }
    }
    if target == Format::Vsdx {
        let mut count = 0u64;
        let mut change = |shape: &Shape| {
            let own = boxed(shape);
            count = count.saturating_add(u64::from(own.is_some()));
            own
        };
        let base = out.doc.as_ref().unwrap_or(doc);
        if let Some(with) = rewrite_shapes(base, true, &mut change, &mut steps)? {
            out.doc = Some(with);
        }
        out.boxed = count;
        // The ends glued to the whole of a shape, which the application drops from a file whose end cells hold no glue formula.
        let base = out.doc.as_ref().unwrap_or(doc);
        let (dressed, with) = dress_whole_glue(base, &mut steps)?;
        out.dressed = dressed;
        if with.is_some() {
            out.doc = with;
        }
        // The connectors of DiaCraft's that the application would not route again.
        let base = out.doc.as_ref().unwrap_or(doc);
        let (routable, with) = dress_routable(base, &mut steps)?;
        out.routable = routable;
        if with.is_some() {
            out.doc = with;
        }
        // The field rows that lack what the file needs: an `.odg`'s, or those of a file of DiaCraft's own (another program's VSDX rows are left
        // whole).
        let base = out.doc.as_ref().unwrap_or(doc);
        let (fielded, with) = super::fields::fit(base, &mut steps)?;
        out.fielded = fielded;
        if with.is_some() {
            out.doc = with;
        }
        // The text rows past the first that hold some of their cells: those of a drawing that came from no VSDX package.
        let base = out.doc.as_ref().unwrap_or(doc);
        let (texts, with) = super::text_rows::fit(base, &mut steps)?;
        out.texts = texts;
        if with.is_some() {
            out.doc = with;
        }
        // The links of an `.odg`'s instances that are their masters'.
        let base = out.doc.as_ref().unwrap_or(doc);
        let (unlinked, with) = without_masters_links(base, &mut steps)?;
        out.unlinked = unlinked;
        if with.is_some() {
            out.doc = with;
        }
        // The text of a `User` or `Field` row that says no unit: an `.odg`'s and another program's.
        let base = out.doc.as_ref().unwrap_or(doc);
        if let Some(fitted) = diacraft_vsdx::string_units(base) {
            out.stringed = fitted.sheets;
            out.doc = Some(fitted.doc);
        }
    }
    Ok(out)
}

/// The drawing a save into a VSDX file writes again, with what its connectors of DiaCraft's lack of what the application needs; `None` when nothing is lacked, or no page is written again. A Save As
/// ([`Splice::SaveAs`]), and a Save after a change ([`Splice::SaveChanged`]), give each whole-shape end that holds plain places its glue formulas ([`dress_whole_glue`]). **A Save As**
/// also gives each connector that lacks them `ObjType` and `GlueType` ([`dress_routable`]); a Save into the file gives neither.
pub(crate) fn for_splice(doc: &Document, splice: Splice) -> Result<Option<Document>, &'static str> {
    let mut steps = 0u64;
    let glued = if splice.glues() { dress_whole_glue(doc, &mut steps)?.1 } else { None };
    if !splice.routes() {
        return Ok(glued);
    }
    let routed = dress_routable(glued.as_ref().unwrap_or(doc), &mut steps)?.1;
    Ok(routed.or(glued))
}

/// The drawing with the cells that make a connector one the VSDX application routes given to each connector of DiaCraft's that lacks them
/// ([`crate::draw::routable::lack_of`], read through inheritance), and how many it gave them to; `None` when there are none (and then the count is
/// 0). The application routes again only a one-dimensional shape whose `ObjType` holds the routable flag,
/// and a connector the `.odg` reader read has none. One walk of each page finds them, and the copy shares everything it does not change.
fn dress_routable(doc: &Document, steps: &mut u64) -> Result<(u64, Option<Document>), &'static str> {
    let reader = Reader::new(doc);
    let mut out: Option<Document> = None;
    let mut count = 0u64;
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { continue };
        let lacking = lacking_on(&reader, page, steps)?;
        if lacking.is_empty() {
            continue;
        }
        let mut change = |shape: &Shape| {
            let own = routable::dressed(shape, *lacking.get(&shape.id)?);
            count = count.saturating_add(u64::from(own.is_some()));
            own
        };
        if let Some(shapes) = rewrite_list(&page.shapes, &mut change, steps, 0)? {
            let mut copy = Page::clone(page);
            copy.shapes = shapes;
            // (`at` is a place in the list.)
            let _ = out.get_or_insert_with(|| doc.clone()).pages.set(at, Arc::new(copy));
        }
    }
    Ok((count, out))
}

/// The links a shape read from an `.odg` keeps of its own, when it stands for a shape of a master (`theirs`, that shape's links) and holds a link that is that shape's: each such link taken off
/// (no link of the master's shape counting as the root's). `None` when it keeps all it has.
fn own_links(shape: &Shape, theirs: Links) -> Option<Links> {
    let keep = |own: Option<u32>, theirs: Option<u32>| own.filter(|id| *id != theirs.unwrap_or(0));
    let own = shape.sheet.links;
    let kept = Links { line: keep(own.line, theirs.line), fill: keep(own.fill, theirs.fill), text: keep(own.text, theirs.text) };
    (kept != own).then_some(kept)
}

/// The drawing with no style link of a shape read from an `.odg` that is the link of the master's shape it stands for, and how many
/// shapes lost one; `None` when there are none (and then the count is 0). The `.odg` reader gives each shape the links its automatic style's parent
/// names, so an instance whose master's shape links the `Theme` style comes back linked to it itself, and the VSDX application reads an instance's
/// own link before its master's cells of that family: it would read the style's `THEMEVAL()` for the line ends, the pattern and
/// the fill the master holds. Such a link says nothing in DiaCraft, where a shape with no link of its own follows its master shape's
/// (step 3). One walk of each page finds them, each shape counted against `steps`, and the copy shares everything it does not
/// change.
fn without_masters_links(doc: &Document, steps: &mut u64) -> Result<(u64, Option<Document>), &'static str> {
    let res = Resolver::new(doc);
    let mut out: Option<Document> = None;
    let mut count = 0u64;
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { continue };
        // The links each such shape keeps, by `ID` (unique on a page, members of groups among them).
        let mut kept: HashMap<u32, Links> = HashMap::new();
        visit_page(page, steps, |shape, place| {
            if shape.del || shape.sheet.links == Links::default() || !from_odg(shape) {
                return;
            }
            let Ok(Some(step)) = res.master_step(place) else { return };
            let Some(theirs) = res.shape(&step.shape).map(|s| s.sheet.links) else { return };
            if let Some(links) = own_links(shape, theirs) {
                kept.insert(shape.id, links);
            }
        })?;
        if kept.is_empty() {
            continue;
        }
        let mut change = |shape: &Shape| {
            let links = *kept.get(&shape.id)?;
            let mut own = Shape::clone(shape);
            let sheet = Arc::make_mut(&mut own.sheet);
            sheet.links = links;
            // A link the sheet keeps as text would be written in place of the model's (raw wins on a write).
            if sheet.raw.iter().any(|(name, _)| ["LineStyle", "FillStyle", "TextStyle"].contains(&name)) {
                sheet.raw = RawAttrs::from_pairs(sheet.raw.iter().filter(|(name, _)| !["LineStyle", "FillStyle", "TextStyle"].contains(name)));
            }
            count = count.saturating_add(1);
            Some(own)
        };
        if let Some(shapes) = rewrite_list(&page.shapes, &mut change, steps, 0)? {
            let mut copy = Page::clone(page);
            copy.shapes = shapes;
            // (`at` is a place in the list.)
            let _ = out.get_or_insert_with(|| doc.clone()).pages.set(at, Arc::new(copy));
        }
    }
    Ok((count, out))
}

/// Visits each shape of `page`, members of groups among them, with its place (one walk of the page, iterative and bounded by [`MAX_SHAPE_DEPTH`]): each shape is a step of `steps`, counted before it
/// is visited.
fn visit_page(page: &Page, steps: &mut u64, mut visit: impl FnMut(&Shape, &ShapeRef)) -> Result<(), &'static str> {
    let mut stack: Vec<(&ShapeList, usize, Vec<u32>)> = vec![(&page.shapes, 0, Vec::new())];
    while let Some(top) = stack.last_mut() {
        let (list, next) = (top.0, top.1);
        let Some(shape) = list.get(next) else {
            stack.pop();
            continue;
        };
        top.1 = next.saturating_add(1);
        let mut path = top.2.clone();
        path.push(u32::try_from(next).map_err(|_| TOO_BIG)?);
        *steps = steps.saturating_add(1);
        if *steps > MAX_STEPS {
            return Err(TOO_BIG);
        }
        let at = ShapeRef { owner: Owner::Page(page.id), path };
        visit(shape, &at);
        if !shape.children.is_empty() {
            if stack.len() >= MAX_SHAPE_DEPTH {
                return Err(TOO_BIG);
            }
            stack.push((&shape.children, 0, at.path));
        }
    }
    Ok(())
}

/// What each connector of DiaCraft's on `page` lacks, by `ID` (unique on a page, members of groups among them): one walk of its shapes, each counted against `steps`.
fn lacking_on(reader: &Reader<'_>, page: &Page, steps: &mut u64) -> Result<HashMap<u32, routable::Lack>, &'static str> {
    let mut lacking = HashMap::new();
    visit_page(page, steps, |shape, at| {
        if !shape.del
            && let Some(lack) = routable::lack_of(reader, &SheetRef::Shape(at.clone()))
        {
            lacking.insert(shape.id, lack);
        }
    })?;
    Ok(lacking)
}

/// The shapes of `page` among `ends` (by `ID`) that are DiaCraft's: they hold the route marker `User.DiaCraftRoute`, itself or through their master, which a connector made here holds, and which the
/// `.odg` and draw.io readers give theirs. One walk of the page, each shape counted against `steps`.
fn ours_among(reader: &Reader<'_>, page: &Page, ends: &HashMap<u32, [Option<u32>; 2]>, steps: &mut u64) -> Result<HashSet<u32>, &'static str> {
    let mut ours = HashSet::new();
    visit_page(page, steps, |shape, at| {
        if !shape.del && ends.contains_key(&shape.id) && reader.is_routed(&SheetRef::Shape(at.clone())) {
            ours.insert(shape.id);
        }
    })?;
    Ok(ours)
}

/// The drawing with the glue formulas given to the ends glued to the whole of a shape that hold plain places
/// ([`crate::draw::walkglue::dress_shape`]), **on the connectors of DiaCraft's alone**, the ones that hold the route marker, and how many shapes it
/// gave them to; `None` when there are none (and then the count is 0). The `.odg` and draw.io readers give such a connector the marker and a
/// whole-shape end plain places. A file's own whole-shape ends are what the other program wrote, on every save route.
/// The copy shares everything it does not change.
fn dress_whole_glue(doc: &Document, steps: &mut u64) -> Result<(u64, Option<Document>), &'static str> {
    let reader = Reader::new(doc);
    let mut out: Option<Document> = None;
    let mut count = 0u64;
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { continue };
        let ends = crate::draw::walkglue::whole_ends(page);
        if ends.is_empty() {
            continue;
        }
        let ours = ours_among(&reader, page, &ends, steps)?;
        if ours.is_empty() {
            continue;
        }
        let mut change = |shape: &Shape| {
            if !ours.contains(&shape.id) {
                return None;
            }
            let own = crate::draw::walkglue::dress_shape(shape, ends.get(&shape.id)?);
            count = count.saturating_add(u64::from(own.is_some()));
            own
        };
        if let Some(shapes) = rewrite_list(&page.shapes, &mut change, steps, 0)? {
            let mut copy = Page::clone(page);
            copy.shapes = shapes;
            // (`at` is a place in the list.)
            let _ = out.get_or_insert_with(|| doc.clone()).pages.set(at, Arc::new(copy));
        }
    }
    Ok((count, out))
}

/// The words that say what `drop_objects` left out, for the warnings of the save (none when it left nothing out): the drawing keeps the objects, and each shape that showed one shows its picture.
pub(crate) fn left_out_words(given: &Given) -> Option<String> {
    let Left { shapes, parts } = given.left;
    let plural = |n: u64, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    if shapes > 0 {
        Some(format!(
            "{} left out of the file, as asked: each shape stays as the picture it showed, and the drawing still holds them (save it as .diacraft to keep them)",
            plural(shapes, "embedded object was", "embedded objects were")
        ))
    } else if parts > 0 {
        Some(format!(
            "{} of embedded objects left out of the file, as asked: the drawing still holds them (save it as .diacraft to keep them)",
            plural(u64::try_from(parts).unwrap_or(u64::MAX), "part was", "parts were")
        ))
    } else {
        None
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/onto/tests.rs"]
mod tests;
