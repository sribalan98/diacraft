//! The pages of a file that has diagrams: each shows what its shapes and edges name, where they say.

mod enclosure;
mod plan;

use super::Shown;
use crate::error::Error;
use crate::geometry::Scale;
use crate::limits::MAX_PAGES;
use crate::model::{Page, Place};
use crate::notes::class;
use crate::raw::{Owner, RawShape};
use crate::resolve::{Model, Thing};

use enclosure::Enclosure;
use plan::Plan;

pub(super) fn pages(model: &mut Model<'_>, shown: &mut Shown) -> Result<Vec<Page>, Error> {
    let diagrams = std::mem::take(&mut model.raw.diagrams);
    let mut pages = Vec::new();
    for diagram in &diagrams {
        if let Some(Owner::Choreography) = diagram.plane.as_ref().and_then(|plane| model.raw.owner(plane)) {
            model.raw.notes.add(class::ELEMENT_UNSUPPORTED, "choreography");
            continue;
        }
        if pages.len() >= MAX_PAGES {
            model.raw.notes.add(class::DIAGRAMS_DROPPED, &diagram.name);
            let of = diagram.shapes.iter().map(|shape| shape.of).chain(diagram.edges.iter().map(|edge| edge.of));
            let dropped: Vec<Thing> = of.flatten().filter_map(|of| thing(model.raw.owner(&of))).collect();
            shown.things.extend(dropped);
            continue;
        }
        pages.push(Plan::new(diagram, &diagrams, model).page(shown)?);
    }
    Ok(pages)
}

fn thing(owner: Option<Owner>) -> Option<Thing> {
    Some(match owner? {
        Owner::Node(at) => Thing::Node(at),
        Owner::Flow(at) => Thing::Flow(at),
        Owner::Participant(at) => Thing::Participant(at),
        Owner::Lane(at) => Thing::Lane(at),
        _ => return None,
    })
}

/// Where a shape is: its box, or, when the file's is none, its corner.
fn place(shape: &RawShape<'_>, scale: &Scale) -> Place {
    match shape.bounds.valid() {
        Some(bounds) => Place::At(scale.frame(&bounds)),
        None => Place::Corner(shape.bounds.corner().map_or_else(|| scale.corner(), |corner| scale.point(corner))),
    }
}
