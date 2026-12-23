//! The phases of adding a container: its room and id, its shape, and its place at the back of the page with its members.

use std::collections::HashSet;
use std::sync::Arc;

use super::design;
use super::fit::{Fitted, refit};
use super::items;
use super::membership::{Graph, underlying};
use super::page::Page;
use super::settings::{BAND_INCHES, DEFAULT_MARGIN_INCHES};
use super::{Add, Added, Look, Problem, box_round, checked, locked_holder, locked_words, not_here, page_mut, refuse_frozen_holder};
use crate::stencil::Units;
use crate::stencil::container::designs::{self, PADDING_UNITS, Parts, UNIT_INCHES};
use crate::stencil::container::{Side, reference};
use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Shape};

/// A container made and ready to put on the page.
pub(super) struct ContainerParts {
    id: u32,
    style: Look,
    members: Vec<u32>,
    shape: Shape,
    highest: u32,
}

/// Refuses a page without room for a container and gives the id it takes.
pub(super) fn room_and_id(style: Look, highest: u32, count: usize, above: u32) -> Result<u32, Problem> {
    // A design is the group and its members.
    let made_shapes = style.design().map_or(1, |d| 1 + designs::part_names(d).len());
    if count.saturating_add(made_shapes) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))
}

/// Makes the container's shape, its members and the box round them.
pub(super) fn make_container(doc: &Document, page: u32, req: &Add<'_>, id: u32, style: Look) -> Result<ContainerParts, Problem> {
    // A classifier list that is put in the container takes its items with it.
    let members = items::with_items(doc, page, req.around)?;
    let side = style.design().map_or(Side::Top, |d| d.side);
    let units = Units::of_page(doc, page);
    let (k, margin, round) = {
        let p = Page::read(doc, page)?;
        for m in &members {
            if !p.has(*m) {
                return Err(not_here(*m));
            }
            if let Some(c) = locked_holder(&p, *m, &HashSet::new())? {
                return Err(locked_words(*m, c, "put in another container"));
            }
            refuse_frozen_holder(&p, *m, "put in another container")?;
        }
        let margin = match style {
            // A gallery style keeps the margin of the reference style it is nearest to.
            Look::Older(style) => reference::of(style.id).map_or(DEFAULT_MARGIN_INCHES, |r| r.margin_inches(units)) * p.k,
            Look::Designed(_) => PADDING_UNITS * UNIT_INCHES * p.k,
        };
        let round = if members.is_empty() { None } else { box_round(&p, &members, margin)?.map(|content| style.around(content, side, p.k)) };
        if !members.is_empty() && round.is_none() {
            return Err(Problem::failed("the shapes have no box to put a container round"));
        }
        (p.k, margin, round)
    };
    let (centre, size) = match round {
        Some(r) => (r.centre(), (r.width().max(1.0e-3), r.height().max(1.0e-3))),
        None => {
            let (cx, cy) = (checked("x", req.centre.0)?, checked("y", req.centre.1)?);
            let (w, h) = (checked("width", req.size.0)?, checked("height", req.size.1)?);
            if w <= 0.0 || h <= 0.0 {
                return Err(Problem::bad("`width` and `height` must be more than 0"));
            }
            ((cx, cy), (w, h))
        }
    };
    let mut ids = design::Ids::above(id);
    let shape = match style {
        Look::Older(style) => {
            let made = crate::stencil::container::Made {
                id,
                centre,
                size,
                style,
                side,
                band: BAND_INCHES * k,
                margin,
                resize: super::settings::Resize::Expand.number(),
                heading: req.heading,
            };
            let mut shape = crate::stencil::container::container_shape(&made);
            if let Some(reference) = reference::of(style.id) {
                reference.dress(&mut shape, size, units);
            }
            shape
        }
        Look::Designed(d) => design::new_container(
            &Parts { design: d, group: id, side, size, scale: k, ids: &[] },
            centre,
            margin,
            super::settings::Resize::Expand.number(),
            req.heading,
            &mut ids,
        )?,
    };
    Ok(ContainerParts { id, style, members, shape, highest: ids.highest() })
}

/// Puts the container at the back of the page, joins its members to it and fits the container over it.
pub(super) fn insert_container(doc: &mut Document, page: u32, parts: ContainerParts) -> Result<Added, Problem> {
    let ContainerParts { id, style, members, shape, highest } = parts;
    // At the back, behind what it holds (and behind everything else: a container is a background frame).
    page_mut(doc, page)
        .ok_or_else(|| Problem::failed("the page went away"))?
        .shapes
        .insert(0, Arc::new(shape))
        .map_err(|_| Problem::failed("the page's list of shapes is too long"))?;
    if style.design().is_some() {
        design::work_out(doc, page, 0)?;
    }
    let (inside, graph, passed) = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        // The shapes leave the containers they were in, a container's list once, and join the new one.
        let mut by_old: Vec<(u32, Vec<u32>)> = Vec::new();
        let mut at: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
        for m in &members {
            for c in graph.containers_of(&p, *m)? {
                let place = *at.entry(c).or_insert_with(|| {
                    by_old.push((c, Vec::new()));
                    by_old.len() - 1
                });
                if let Some((_, list)) = by_old.get_mut(place) {
                    list.push(*m);
                }
            }
        }
        for (c, list) in &by_old {
            graph.leave_many(&p, *c, list)?;
        }
        for m in &members {
            graph.join(&p, id, *m, None)?;
        }
        // The container it goes in is looked for with the shapes it holds now counted: read from the page alone, it held nothing yet, and a container it was put
        // round, under its middle, took it, so that each held the other.
        let inside = underlying(&p, &mut graph, id, None)?;
        if let Some(outer) = inside {
            graph.join(&p, outer, id, None)?;
        }
        (inside, graph, p.passed_over())
    };
    graph.write(doc, page)?;
    let fitted = match inside {
        Some(outer) => refit(doc, page, &[outer], false)?,
        None => Fitted::default(),
    }
    .passed(passed);
    Ok(Added { id, members, style: style.id(), inside, fitted: fitted.resized, locked: fitted.locked, highest })
}
