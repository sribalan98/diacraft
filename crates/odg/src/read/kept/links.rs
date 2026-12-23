//! Tier 3, a stale link to a master.
//!
//! An instance of a master holds only what differs from the master, and the rest is inherited: its geometry, its shape data (the `Prop` rows) and its
//! user rows (the `User` rows). When another program edits the outline the master gave the shape, **the link is stale** (`ext::tier3::judge` takes it
//! out), and the data was never in the markup. So **a stale link keeps the shape's own copies of the inherited shape data and user rows**: each
//! `Prop` and `User` row of the master's counterpart that the shape does not hold itself is copied onto it. When the master is gone (a LibreOffice
//! save drops DiaCraft's document file), the shape keeps what it holds. **Work**: one walk of each page that has a stale link, the
//! shapes found by an index of the links by `ID`, the masters by an index made once, and each master's shapes by a map of their `ID`s made once.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master, Row, Section, Shape};

use crate::error::OdgError;
use crate::index::ShapeIndex;
use crate::read::Reader;

use crate::ext::tier3::INHERITED_SECTIONS;
use crate::index::MasterLink;

/// What a shape with a link is linked to in the master.
enum Counterpart {
    /// The master's one live top-level shape (the shape is an instance).
    Single,
    /// The master's shape with this `ID` (the shape is a member of an instance).
    Member(u32),
}

/// A shape with a link to a master (a stale one here): where it is, the master it is an instance of or a member of, and the shape of the master it stands for.
pub(super) struct Hit {
    pub path: Vec<usize>,
    pub master: Option<u32>,
    counterpart: Counterpart,
}

/// The shapes of each master by `ID`, by the master's `ID`, made as they are asked for.
pub(super) type ShapeMaps<'m> = HashMap<u32, HashMap<u32, &'m Shape>>;

/// The rows of the inherited sections of a master's shape, by the section's name.
type Rows = Vec<(&'static str, Vec<Arc<Row>>)>;

impl Hit {
    /// The shape of `master` the shape stands for.
    pub(super) fn source<'m>(&self, r: &mut Reader, master: &'m Master, maps: &mut ShapeMaps<'m>) -> Result<Option<&'m Shape>, OdgError> {
        match self.counterpart {
            Counterpart::Single => single_shape(r, master),
            Counterpart::Member(wanted) => {
                let map = match maps.entry(master.id) {
                    std::collections::hash_map::Entry::Occupied(held) => held.into_mut(),
                    std::collections::hash_map::Entry::Vacant(free) => free.insert(ids_of(r, master)?),
                };
                Ok(map.get(&wanted).copied())
            }
        }
    }
}

/// Gives each shape whose link to a master was stale and left out its own copies of the rows it inherited (see the module documentation).
pub(in crate::read) fn keep_copies(r: &mut Reader, doc: &mut Document, index: &ShapeIndex) -> Result<(), OdgError> {
    let mut masters: Option<HashMap<u32, usize>> = None;
    for at in 0..index.pages() {
        let Some(held) = index.page(at) else { continue };
        if held.stale_links().is_empty() {
            continue;
        }
        let mut links: HashMap<u32, MasterLink> = HashMap::new();
        r.take_items(held.stale_links().len())?;
        for (id, link) in held.stale_links() {
            links.entry(*id).or_insert(*link);
        }
        if masters.is_none() {
            r.take_items(doc.masters.len())?;
            masters = Some(doc.masters.iter().enumerate().map(|(i, m)| (m.id, i)).collect());
        }
        let Some(by_id) = masters.as_ref() else { continue };
        let Some(page) = doc.pages.get(at) else { continue };
        let found = find(r, &page.shapes, &links)?;
        if found.is_empty() {
            continue;
        }
        let mut copies: Vec<(Vec<usize>, Rows)> = Vec::new();
        let mut shape_maps = ShapeMaps::new();
        for hit in &found {
            let Some(&mi) = hit.master.and_then(|m| by_id.get(&m)) else {
                r.warn_counted("diacraft_stale_link_without_master", 1, || {
                    "a link to a master went stale and the file holds no body of that master, so there is nothing to keep copies of".to_owned()
                });
                continue;
            };
            let Some(master) = doc.masters.get(mi) else { continue };
            let Some(source) = hit.source(r, master, &mut shape_maps)? else { continue };
            copies.push((hit.path.clone(), inherited_rows(r, source)?));
        }
        let Some(page) = doc.pages.get_mut(at) else { continue };
        let page = Arc::make_mut(page);
        for (path, rows) in copies {
            put_rows(r, &mut page.shapes, &path, rows)?;
        }
    }
    Ok(())
}

/// The shapes of a page whose `ID` is in `links`, with the path to each: one walk, the visits charged, a stack of its own.
pub(super) fn find(r: &mut Reader, shapes: &diacraft_doc::ShapeList, links: &HashMap<u32, MasterLink>) -> Result<Vec<Hit>, OdgError> {
    let mut out: Vec<Hit> = Vec::new();
    // Each entry: the shape, its path, and the master of the nearest instance above it (a member's link is to that master).
    let mut stack: Vec<(&Shape, Vec<usize>, Option<u32>)> = Vec::new();
    for (i, s) in shapes.iter().enumerate().rev() {
        stack.push((s, vec![i], None));
    }
    while let Some((shape, path, above)) = stack.pop() {
        r.take_items(1)?;
        let link = links.get(&shape.id).copied();
        let own_master = link.and_then(|l| l.0).or(shape.master);
        if let Some((master, master_shape)) = link {
            match (master, master_shape) {
                (Some(m), _) => out.push(Hit { path: path.clone(), master: Some(m), counterpart: Counterpart::Single }),
                (None, Some(wanted)) => out.push(Hit { path: path.clone(), master: above, counterpart: Counterpart::Member(wanted) }),
                (None, None) => {}
            }
        }
        let below = own_master.or(above);
        for (i, child) in shape.children.iter().enumerate().rev() {
            if path.len() >= diacraft_doc::MAX_SHAPE_DEPTH {
                break;
            }
            let mut next = path.clone();
            next.push(i);
            stack.push((child, next, below));
        }
    }
    Ok(out)
}

/// The one top-level shape of a master that has exactly one that is not deleted.
fn single_shape<'m>(r: &mut Reader, master: &'m Master) -> Result<Option<&'m Shape>, OdgError> {
    r.take_items(master.shapes.len())?;
    let mut live = master.shapes.iter().filter(|s| !s.del);
    Ok(match (live.next(), live.next()) {
        (Some(only), None) => Some(&**only),
        _ => None,
    })
}

/// The shapes of a master by `ID`, members at any depth, the first of an `ID` winning: one walk, charged.
fn ids_of<'m>(r: &mut Reader, master: &'m Master) -> Result<HashMap<u32, &'m Shape>, OdgError> {
    let mut map: HashMap<u32, &Shape> = HashMap::new();
    let mut stack: Vec<(&Shape, usize)> = master.shapes.iter().rev().map(|s| (&**s, 1)).collect();
    while let Some((shape, depth)) = stack.pop() {
        r.take_items(1)?;
        map.entry(shape.id).or_insert(shape);
        if depth < diacraft_doc::MAX_SHAPE_DEPTH {
            stack.extend(shape.children.iter().rev().map(|c| (&**c, depth + 1)));
        }
    }
    Ok(map)
}

/// The rows of the inherited sections of `source`, by section: what the shape keeps copies of.
fn inherited_rows(r: &mut Reader, source: &Shape) -> Result<Rows, OdgError> {
    let mut out = Vec::new();
    for name in INHERITED_SECTIONS {
        let Some(section) = source.sheet.sections.iter().find(|s| s.name.as_str() == name) else { continue };
        r.take_items(section.rows.len())?;
        out.push((name, section.rows.iter().cloned().collect()));
    }
    Ok(out)
}

/// Puts the copies into the shape at `path`: a row the shape does not hold (by its name, or by its `IX` where it has none) is added to its section of the name,
/// which is made when the shape has none; the shape's own rows stay as they are.
fn put_rows(r: &mut Reader, shapes: &mut diacraft_doc::ShapeList, path: &[usize], rows: Rows) -> Result<(), OdgError> {
    let Some(shape) = shape_at(shapes, path) else { return Ok(()) };
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, copies) in rows {
        let at = match sheet.sections.iter().position(|s| s.name.as_str() == name) {
            Some(at) => at,
            None => {
                r.take_items(1)?;
                if sheet.sections.len() >= diacraft_doc::MAX_SECTIONS_PER_SHEET {
                    return Err(OdgError::TooComplex { what: "sections in one sheet", max: diacraft_doc::MAX_SECTIONS_PER_SHEET as u64 });
                }
                sheet.sections.push(Arc::new(Section::new(name, None)));
                sheet.sections.len() - 1
            }
        };
        let Some(section) = sheet.sections.get_mut(at).map(Arc::make_mut) else { continue };
        r.take_items(section.rows.len().saturating_add(copies.len()))?;
        let held: std::collections::HashSet<(Option<std::sync::Arc<str>>, Option<u32>)> =
            section.rows.iter().map(|row| (row.name.clone(), row.ix)).collect();
        for row in copies {
            if !held.contains(&(row.name.clone(), row.ix)) {
                section.rows.push(row);
            }
        }
    }
    Ok(())
}

/// The shape at `path` in `shapes`, mutably.
pub(super) fn shape_at<'s>(shapes: &'s mut diacraft_doc::ShapeList, path: &[usize]) -> Option<&'s mut Shape> {
    let (first, rest) = path.split_first()?;
    let mut shape = Arc::make_mut(shapes.get_mut(*first)?);
    for i in rest {
        shape = Arc::make_mut(shape.children.get_mut(*i)?);
    }
    Some(shape)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/links/tests.rs"]
mod tests;
