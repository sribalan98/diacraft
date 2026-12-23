//! **The shapes of a file that a formula or a `Connect` row names keep their `ID`**. A reader of `.odg` numbers the shapes of a page by their place, and takes a
//! carried number first: `diacraft:id` on the shape's own automatic style, or a group's `id` in its entry of DiaCraft's document file. A save into a file therefore writes it on:
//!
//! * each shape of the file that a formula of a new shape names, or that a new connection names ([`wanted_of_new`]), and
//! * each shape a formula or a `Connect` row of the model names whose number the save moves: a shape put, or taken away, before it on the page moves its place, and the reader numbers by place. The
//!   file made is read, the shapes it numbers otherwise than the model does are found ([`misread`]), and the save is made again with them given their numbers (`write_stamped`), and
//! * each shape that a read would number as one that something names and the page does not hold: the name would mean that shape, and a kept connection to a missing shape would be left out.

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{Document, Page, Shape, Sheet};

use super::super::super::changes::compare::PageDiff;
use super::super::super::{MOST_READ_BACK, WriteError, WriteWork, formats_limits};
use crate::ext::native;
use crate::index::ShapeIndex;
use crate::limits::Limits;

/// The most times a save is made again for numbers the file made showed wrong. The last of them gives a number to every shape of a moved page that something names, which leaves none to be
/// numbered otherwise.
pub(crate) const MOST_PASSES: usize = 4;

/// What the file made says of the numbers of the shapes something names.
pub(crate) struct Misread {
    /// The shapes that something names and that the file made numbers otherwise than the model does (or, when [`Misread::told`] is `false`, every one of them).
    pub wrong: Wanted,
    /// Whether the file made was read and the shapes were told apart: `false` for a file past what a read back reads, whose named shapes are all asked for.
    pub told: bool,
}

/// What a save asks about the numbers of one page.
struct Asked {
    /// The page's place in the model.
    at: usize,
    /// The shapes the page holds that something names.
    ids: Vec<u32>,
    /// The numbers that something names and no shape of the page has, which no shape of the file may take.
    absent: HashSet<u32>,
}

/// The shapes a save is asked to give their `ID`s, by the page's place in the model and the shape's `ID` there.
pub(crate) type Wanted = BTreeSet<(usize, u32)>;

impl Asked {
    /// Every shape that may need its number: the named ones, and each shape of a page with a number no shape may take.
    fn all<'a>(&'a self, index: &'a ShapeIndex) -> impl Iterator<Item = (usize, u32)> + 'a {
        let whole = index.page(self.at).filter(|_| !self.absent.is_empty());
        self.ids.iter().chain(whole.into_iter().flat_map(|page| page.ordinal_map().keys())).map(|id| (self.at, *id))
    }
}

/// The `ID`s that a formula of a new shape of `diff`'s page names: the shapes of the file it names are given their `ID`s, whatever else the save does. Every number a formula holds is taken, the shapes of
/// the file and the new ones: the caller keeps the shapes of the file. **A connection a new connector makes names no shape by a number**: the file's own glue (`draw:start-shape`, `draw:end-shape`) does,
/// by the element, and a shape that is only glued to keeps the tag it had; its number is written when the save moves its place ([`misread`]). One step is charged for each new
/// shape, as the walk of `Editor::new_shapes` for the shapes that are named does.
pub(crate) fn wanted_of_new(diff: &PageDiff, work: &mut WriteWork, limits: &Limits) -> Result<HashSet<u32>, WriteError> {
    let mut out: HashSet<u32> = HashSet::new();
    for new in &diff.new {
        work.charge_compared(limits)?;
        out.extend(native::named_sheets(&new.shape.sheet, &[]));
    }
    Ok(out)
}

/// How much of a sheet a walk of its formulas looks at.
fn sheet_size(sheet: &Sheet) -> u64 {
    let rows: usize = sheet.sections.iter().map(|s| s.cells.len().saturating_add(s.rows.iter().map(|r| r.cells.len()).sum::<usize>())).sum();
    sheet.cells.len().saturating_add(rows) as u64
}

/// The `ID`s that a formula of the page's own sheet or of any of its shapes (members of groups included), or a `Connect` row of the page, names. A formula that names a shape of another page is
/// taken for a name on this one: the shapes are asked for by `ID` among the page's own, so it costs a number given to a shape nothing names, and no more. Every cell is a step, and **each sheet is
/// charged before it is walked**, so a cap stops the walk.
pub(crate) fn named_on_page(page: &Page, work: &mut WriteWork) -> Result<HashSet<u32>, WriteError> {
    let mut out: HashSet<u32> = HashSet::new();
    let mut take = |sheet: &Sheet, work: &mut WriteWork| -> Result<(), WriteError> {
        work.charge_steps(usize::try_from(sheet_size(sheet)).unwrap_or(usize::MAX))?;
        let sections = sheet.sections.iter().flat_map(|s| s.cells.values().chain(s.rows.iter().flat_map(|r| r.cells.values())));
        for cell in sheet.cells.values().chain(sections) {
            out.extend(native::formula_sheets(cell));
        }
        Ok(())
    };
    take(&page.sheet, work)?;
    for shape in shapes_of(page) {
        take(&shape.sheet, work)?;
    }
    work.charge_steps(page.connects.len())?;
    out.extend(page.connects.iter().map(|c| c.to_sheet));
    // A flat drawing holds none of the connections that DiaCraft's data keeps.
    if !work.flat {
        out.extend(work.kept_glue.named(page.id));
    }
    Ok(out)
}

/// The shapes of a page, members of groups included, in pre-order.
pub(crate) fn shapes_of(page: &Page) -> impl Iterator<Item = &Shape> {
    let mut stack: Vec<&Shape> = page.shapes.iter().rev().map(|s| &**s).collect();
    std::iter::from_fn(move || {
        let shape = stack.pop()?;
        stack.extend(shape.children.iter().rev().map(|s| &**s));
        Some(shape)
    })
}

/// The shapes that something names, on the pages this save moved the places of (`work.moved_pages`), and that the file made (`bytes`, whose index the writer worked out is `index`) reads under another
/// number than the model's, and those it reads under a number that something names and the page does not hold. `everything` asks for every one of those pages that may be, read or not: the last pass
/// of a save.
pub(crate) fn misread(
    bytes: &[u8],
    doc: &Document,
    index: &ShapeIndex,
    (limits, share): (&Limits, u64),
    work: &mut WriteWork,
    everything: bool,
) -> Result<Misread, WriteError> {
    let mut asked: Vec<Asked> = Vec::new();
    let moved: Vec<usize> = work.moved_pages.iter().copied().collect();
    for at in moved {
        let Some(page) = doc.pages.get(at) else { continue };
        let names = named_on_page(page, work)?;
        let mut absent = names.clone();
        let mut ids: Vec<u32> = Vec::new();
        for shape in shapes_of(page) {
            work.order_steps = work.order_steps.saturating_add(1);
            absent.remove(&shape.id);
            if names.contains(&shape.id) && index.page(at).is_some_and(|p| p.ordinal(shape.id).is_some()) {
                ids.push(shape.id);
            }
        }
        if !ids.is_empty() || !absent.is_empty() {
            asked.push(Asked { at, ids, absent });
        }
    }
    let all = |asked: &[Asked]| asked.iter().flat_map(|page| page.all(index)).collect::<Wanted>();
    if asked.is_empty() {
        return Ok(Misread { wrong: Wanted::new(), told: true });
    }
    if everything {
        return Ok(Misread { wrong: all(&asked), told: false });
    }
    if bytes.len() > MOST_READ_BACK {
        return Ok(Misread { wrong: all(&asked), told: false });
    }
    work.charge_scan(bytes.len(), limits)?;
    work.read_back_bytes = work.read_back_bytes.saturating_add(bytes.len() as u64);
    // A read the save cannot hold beside what it has asks for every named shape, as a file past what a read back reads does.
    let own = formats_limits(limits, share);
    let Ok((_, report)) = crate::read::read(bytes, &own) else { return Ok(Misread { wrong: all(&asked), told: false }) };
    let mut wrong = Wanted::new();
    for Asked { at, ids, absent } in asked {
        let (Some(wrote), Some(read)) = (index.page(at), report.index.page(at)) else { continue };
        work.charge_steps(read.ordinal_map().len().saturating_add(ids.len()).saturating_add(absent.len()))?;
        let read_ids: std::collections::HashMap<u32, u32> = read.ordinal_map().iter().map(|(id, ord)| (*ord, *id)).collect();
        for id in ids {
            let Some(ord) = wrote.ordinal(id) else { continue };
            if read_ids.get(&ord) != Some(&id) {
                wrong.insert((at, id));
            }
        }
        let taken: HashSet<u32> = absent.iter().filter_map(|id| read.ordinal(*id)).collect();
        if !taken.is_empty() {
            work.charge_steps(wrote.ordinal_map().len())?;
            wrong.extend(wrote.ordinal_map().iter().filter(|(_, ord)| taken.contains(ord)).map(|(id, _)| (at, *id)));
        }
    }
    Ok(Misread { wrong, told: true })
}
