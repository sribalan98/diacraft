//! A theme reaches an instance through its master (`docs/commands/themes.md`).
//!
//! An instance's own `LineStyle`, `FillStyle` and `TextStyle` are read before its master's cells of that family, and the files the VSDX application
//! writes link their masters' shapes to the `Theme` style and leave the instances with none. So a shape that stands for a
//! shape of a master follows the theme by that master shape following the style for the family, and keeps no link of its own; a shape with no master
//! links the style itself. **One master serves every page**: the style's cells are worked out on the instance, and its scheme cells hold
//! 65534, which reads the instance's own page.
//! A master whose link would change a shape the pass does not theme is left as it is ([`can_follow`]).

mod master_index;

use self::master_index::MasterIndex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Links, MAX_SHAPE_DEPTH, Owner, RawAttrs, Shape, ShapeList, ShapeRef, Sheet, SheetRef, Value};

use crate::draw::Problem;
use crate::draw::worked::{Answer, Worked};

/// The scheme cells a sheet selects a theme by: the theme, the colour, effect, connector and font schemes.
const SCHEME_CELLS: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// The attributes of a sheet's element that hold its style links: a link written must not leave the text of the old one behind (raw wins on a write).
pub(super) const LINK_ATTRS: [&str; 3] = ["LineStyle", "FillStyle", "TextStyle"];

/// The most shapes of the drawing one look for the other shapes of a master visits ([`can_follow`]): past it no master's shape is linked by the pass, and the shapes it themes link
/// the style themselves, as before.
pub(super) const MAX_CENSUS_SHAPES: usize = 4_000_000;

/// A shape of a master: the master's `ID` and the place of the shape among the master's shapes (a path of places, as a page's is).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct MasterShape {
    pub master: u32,
    pub path: Vec<u32>,
}

/// The masters' indexes a pass reads, each made when first needed: a master is indexed once however many shapes stand for its shapes.
#[derive(Default)]
pub(super) struct Masters(HashMap<u32, MasterIndex>);

/// What a look at the other shapes of the masters is given: the master's shapes and families a pass would have follow the `Theme` style (`wanted`), the pages whose every shape the
/// pass planned (`covered`: their shapes that read through a master and are not themed are the pass's `held`, the shapes on locked layers), and the shapes the pass themes on the
/// other pages (`themed`, by page and place).
pub(super) struct Census<'a> {
    pub wanted: Families,
    pub covered: &'a [u32],
    pub held: &'a Families,
    pub themed: HashSet<(u32, Vec<u32>)>,
}

/// For each family (line, fill, text), whether a master's shape follows the `Theme` style for it: what [`can_follow`] gives and [`link`] writes.
pub(super) type Families = BTreeMap<MasterShape, [bool; 3]>;

impl Masters {
    /// The shape of a master that `shape` stands for, and that shape's links: the master's first top-level shape for an instance, the shape `MasterShape` names for a member of one.
    /// `above` is the master of the nearest ancestor that has one. `None` for a shape that stands for none, or names a shape the master does not hold.
    pub(super) fn stands_for(&mut self, doc: &Document, shape: &Shape, above: Option<u32>) -> Option<(MasterShape, Links)> {
        let (m, id) = match (shape.master, shape.master_shape, above) {
            (Some(m), _, _) => (m, None),
            (None, Some(id), Some(m)) => (m, Some(id)),
            _ => return None,
        };
        let index = self.0.entry(m).or_insert_with(|| MasterIndex::of(doc, m));
        let (path, links) = match id {
            None => index.first.as_ref()?,
            Some(id) => index.by_id.get(&id)?,
        };
        Some((MasterShape { master: m, path: path.clone() }, *links))
    }
}

/// The link of a family: 0 line, 1 fill, 2 text.
pub(super) fn family(links: Links, f: usize) -> Option<u32> {
    match f {
        0 => links.line,
        1 => links.fill,
        _ => links.text,
    }
}

/// The link of a family, to write.
pub(super) fn family_mut(links: &mut Links, f: usize) -> &mut Option<u32> {
    match f {
        0 => &mut links.line,
        1 => &mut links.fill,
        _ => &mut links.text,
    }
}

/// Whether a shape was read from an `.odg`: it holds the data of an element of one. **Such a shape follows the theme by links of its own**, as every shape did before: an `.odg` holds
/// no master another program reads, the shape's automatic style names the style it follows as its parent, and a save into the file writes that parent from the
/// shape's own links. A save to VSDX takes off the copy a link that is its master's (`across/onto.rs`).
pub(super) fn from_odg(shape: &Shape) -> bool {
    shape.ext.get().is_some_and(|data| data.odf != diacraft_doc::OdfShape::default())
}

/// Takes the link attributes a sheet keeps as text out of it, so that the links the model holds are the ones written.
pub(super) fn drop_raw_links(sheet: &mut Sheet) {
    if sheet.raw.iter().any(|(name, _)| LINK_ATTRS.contains(&name)) {
        sheet.raw = RawAttrs::from_pairs(sheet.raw.iter().filter(|(name, _)| !LINK_ATTRS.contains(name)));
    }
}

/// Whether this sheet selects a theme of its own. Zero selects none. On a shape, 65534 follows its page or group. Read a local formula without a saved value at its address.
/// An error or nonnumeric selector keeps the master as it is. On a page a present but empty scheme cell also protects the master.
fn selects(sheet: &Sheet, page: bool, worked: &Worked<'_>, at: impl Fn() -> SheetRef) -> bool {
    SCHEME_CELLS.iter().any(|name| {
        let Some(cell) = sheet.cell(name) else { return false };
        let number = match &cell.value {
            Some(value) => value.number(),
            None if matches!(cell.formula, FormulaSlot::Local(_)) => match worked.answer(&at(), &CellAddr::direct(name)) {
                Some(Answer::Number(n)) => Some(n),
                _ => None,
            },
            None => return page,
        };
        number.is_none_or(|n| n != 0.0 && (page || n != 65_534.0))
    })
}

/// Whether the shape holds a plain 0 as its own colour scheme: whatever it inherits, `THEMEVAL` finds no theme on it (one made while Apply Theme to
/// New Shapes was off), so a master's link changes nothing of it and it keeps no master from following.
fn reads_no_theme(sheet: &Sheet) -> bool {
    sheet.cell("ColorSchemeIndex").is_some_and(|cell| cell.formula == FormulaSlot::Absent && cell.value.as_ref().and_then(Value::number) == Some(0.0))
}

/// Which of the master's shapes and families `census.wanted` names can follow the `Theme` style without changing the look of a shape the pass does not theme: none of the shapes
/// that stand for it and read the family through it (no link of their own for it) is on a page that selects a theme, or under a sheet that selects one of its own, unless the pass
/// themes it. **One walk of the drawing**, of the pages that are not covered, at most [`MAX_CENSUS_SHAPES`] shapes and no deeper than the model allows; past the cap nothing
/// can follow, so the pass links the shapes themselves, as before.
pub(super) fn can_follow(doc: &Document, census: Census<'_>) -> Families {
    let Census { mut wanted, covered, held, themed } = census;
    for (at, families) in held {
        if let Some(want) = wanted.get_mut(at) {
            for (w, h) in want.iter_mut().zip(families) {
                *w &= !*h;
            }
        }
    }
    let masters: HashSet<u32> = wanted.keys().map(|at| at.master).collect();
    let mut index = Masters::default();
    let worked = Worked::new(doc);
    let mut seen = 0_usize;
    for page in doc.pages.iter() {
        if covered.contains(&page.id) {
            continue;
        }
        let page_themed = selects(&page.sheet, true, &worked, || SheetRef::Page(page.id));
        // The list walked, the place of the next shape in it, the master in force there and whether a sheet above selects a theme: one frame for each level.
        let mut stack: Vec<(&ShapeList, usize, Option<u32>, bool)> = vec![(&page.shapes, 0, None, page_themed)];
        let mut path: Vec<u32> = Vec::new();
        while let Some(frame) = stack.last_mut() {
            let (list, at, above, themed_above) = *frame;
            let Some(shape) = list.get(at) else {
                stack.pop();
                continue;
            };
            frame.1 = at.saturating_add(1);
            seen = seen.saturating_add(1);
            if seen > MAX_CENSUS_SHAPES {
                return Families::new();
            }
            let depth = stack.len();
            path.truncate(depth.saturating_sub(1));
            path.push(u32::try_from(at).unwrap_or(u32::MAX));
            let themed_here = themed_above
                || selects(&shape.sheet, false, &worked, || SheetRef::Shape(ShapeRef { owner: Owner::Page(page.id), path: path.clone() }));
            let master = shape.master.or(above);
            if themed_here
                && !reads_no_theme(&shape.sheet)
                && master.is_some_and(|m| masters.contains(&m))
                && !themed.contains(&(page.id, path.clone()))
                && let Some((ms, _)) = index.stands_for(doc, shape, above)
                && let Some(want) = wanted.get_mut(&ms)
            {
                for (f, w) in want.iter_mut().enumerate() {
                    if family(shape.sheet.links, f).is_none() {
                        *w = false;
                    }
                }
            }
            if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                stack.push((&shape.children, 0, master, themed_here));
            }
        }
    }
    wanted.retain(|_, families| families.iter().any(|f| *f));
    wanted
}

/// The shape of a master at a place.
pub(super) fn master_shape<'d>(doc: &'d Document, at: &MasterShape) -> Option<&'d Shape> {
    let (first, rest) = at.path.split_first()?;
    let mut shape = doc.master(at.master)?.shapes.get(usize::try_from(*first).ok()?)?;
    for step in rest {
        shape = shape.children.get(usize::try_from(*step).ok()?)?;
    }
    Some(shape)
}

/// The shape of a master at a place, to write.
fn master_shape_mut<'d>(doc: &'d mut Document, at: &MasterShape) -> Option<&'d mut Shape> {
    let k = doc.masters.iter().position(|m| m.id == at.master)?;
    let master = Arc::make_mut(doc.masters.get_mut(k)?);
    let (first, rest) = at.path.split_first()?;
    let mut shape = Arc::make_mut(master.shapes.get_mut(usize::try_from(*first).ok()?)?);
    for step in rest {
        shape = Arc::make_mut(shape.children.get_mut(usize::try_from(*step).ok()?)?);
    }
    Some(shape)
}

/// Links each master's shape of `follow` to the style `theme` for the families it names (a link it holds already is left). → how many links were written.
pub(super) fn link(doc: &mut Document, follow: &Families, theme: u32) -> Result<usize, Problem> {
    let mut written = 0_usize;
    for (at, families) in follow {
        let shape = master_shape_mut(doc, at).ok_or_else(|| Problem::failed("a shape of a master is not there"))?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        let mut changed = false;
        for (f, follows) in families.iter().enumerate() {
            let link = family_mut(&mut sheet.links, f);
            if *follows && *link != Some(theme) {
                *link = Some(theme);
                changed = true;
                written = written.saturating_add(1);
            }
        }
        if changed {
            drop_raw_links(sheet);
        }
    }
    Ok(written)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/theme/masters/tests.rs"]
mod tests;
