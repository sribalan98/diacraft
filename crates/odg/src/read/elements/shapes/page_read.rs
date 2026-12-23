//! The phases of reading a page's shapes after numbering: connector names, group sides, connector glues, carried glue and drawing order.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, Shape};

use super::super::connectors;
use super::super::onto;
use super::{Built, Pass1, Scope};
use crate::error::OdgError;
use crate::index::PageSource;
use crate::read::{Reader, cost};

/// The two names of groups that the file holds under another name than they were given, by the group's `ID`.
type GivenNames = HashMap<u32, crate::GivenName>;

/// The names and ids connectors on the page can use.
pub(super) fn connector_ids<'t>(pass: &Pass1<'t>) -> connectors::Ids<'t> {
    // A connector names a shape the page models.
    let mut ids = connectors::Ids::default();
    for (name, key) in &pass.names {
        if let Some(n) = pass.numbers.get(key).filter(|n| n.modelled) {
            ids.by_name.insert(*name, n.id);
            if pass.flipped.contains(key) {
                ids.flipped.insert(n.id);
            }
            // A copy is read without DiaCraft's data, so its rows are the reader's: the standard four and the listed points from 4.
            if pass.own.contains(key) && !n.copy {
                ids.own.insert(n.id);
            }
            // A copy is read without DiaCraft's data, so a group's sides are the entry's of the group itself.
            if let Some(sides) = pass.bound.sides.get(key).filter(|_| !n.copy) {
                ids.sides.insert(n.id, *sides);
            }
            if let Some(placed) = pass.placed.get(key).filter(|_| !n.copy) {
                ids.placed.insert(n.id, *placed);
            }
        }
    }
    ids
}

/// The page's index holds the sides of **every** group whose entry says them, glued to or not (a save compares them with the ones it writes).
pub(super) fn group_sides(pass: &Pass1<'_>) -> HashMap<u32, [u32; 4]> {
    pass.bound.sides.iter().filter_map(|(key, sides)| pass.numbers.get(key).filter(|n| n.modelled && !n.copy).map(|n| (n.id, *sides))).collect()
}

/// The two names of each group the page models that the file holds under another name than it was given, by the group's `ID`. A copy is read without DiaCraft's data.
fn group_given(pass: &Pass1<'_>) -> GivenNames {
    pass.bound
        .given
        .iter()
        .filter_map(|(key, names)| pass.numbers.get(key).filter(|n| n.modelled && !n.copy).map(|n| (n.id, names.clone())))
        .collect()
}

/// The ends that name another connector are glued to a row at the place the file draws them.
pub(super) fn resolve_onto<'t>(r: &mut Reader, pass: &Pass1<'t>) -> onto::Onto {
    let onto = onto::resolve(&pass.seen, &pass.names, |key| pass.numbers.get(&key).filter(|n| n.modelled).map(|n| n.id));
    r.ring_steps(onto.steps);
    onto
}

/// The glue DiaCraft's data carries is a `Connect` row of the page when the shape it names is on the page, and none when it is not (a shape of the file the data was made for is gone, or
/// the data was written by hand): one look in a set of the page's modelled `ID`s for the page, made when there is any glue.
pub(super) fn finish_glue(r: &mut Reader, sc: &mut Scope<'_, '_>) -> Result<(), OdgError> {
    if !sc.glued.is_empty() {
        sc.modelled_ids();
        let held = sc.modelled.take().unwrap_or_default();
        let mut missing: u64 = 0;
        for connect in std::mem::take(&mut sc.glued) {
            if held.contains(&connect.to_sheet) {
                sc.connects.push(connect);
            } else {
                missing = missing.saturating_add(1);
            }
        }
        if missing > 0 {
            r.warn_counted("diacraft_glue_target_missing", missing, || {
                "a segment's glue in DiaCraft's data names a shape the page does not hold, and is left out".to_owned()
            });
        }
    }
    Ok(())
}

/// The shapes of the page in their order ([`sort_shapes`]). **The groups that the file holds under another name than they were given have their own again**, now that everything the file finds by its
/// names is found. The shapes of a master page say that they are read from `styles.xml`. → the shapes, and the two names of each such group.
pub(super) fn sorted_under_given_names(
    r: &mut Reader,
    shapes: Vec<Built>,
    pass: &Pass1<'_>,
    source: PageSource,
) -> Result<(Vec<Arc<Shape>>, GivenNames), OdgError> {
    let mut sorted = sort_shapes(shapes);
    let given = group_given(pass);
    crate::given::put_back(&mut sorted, &given);
    if matches!(source, PageSource::MasterPage(_)) {
        for shape in &mut sorted {
            say_in_styles(r, shape, MAX_SHAPE_DEPTH)?;
        }
    }
    Ok((sorted, given))
}

/// Says of `shape`, and of its members down to `levels` levels, that it was read from `styles.xml` ([`diacraft_doc::OdfShape::in_styles`]), where it holds what the file said: a shape that holds
/// nothing of the file names no style.
fn say_in_styles(r: &mut Reader, shape: &mut Arc<Shape>, levels: usize) -> Result<(), OdgError> {
    let shape = Arc::make_mut(shape);
    if shape.holds_odf() {
        if shape.ext.is_empty() {
            r.take_items(cost::EXT_SHAPE)?;
        }
        shape.ext.make_mut().odf.in_styles = true;
    }
    if levels > 0 {
        for at in 0..shape.children.len() {
            if let Some(member) = shape.children.get_mut(at) {
                say_in_styles(r, member, levels.saturating_sub(1))?;
            }
        }
    }
    Ok(())
}

/// By `draw:z-index` where present, a shape without one at its document position, document order breaking ties.
fn sort_shapes(mut shapes: Vec<Built>) -> Vec<Arc<Shape>> {
    let mut order: Vec<(i64, usize)> = shapes.iter().enumerate().map(|(at, b)| (b.z.unwrap_or(at as i64), at)).collect();
    order.sort_unstable();
    let mut taken: Vec<Option<Built>> = shapes.drain(..).map(Some).collect();
    order.iter().filter_map(|(_, at)| taken.get_mut(*at).and_then(Option::take)).map(|b| Arc::new(b.shape)).collect()
}
