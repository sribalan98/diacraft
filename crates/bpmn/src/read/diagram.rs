//! The diagrams of a file: the boxes and the points it gives its elements.

use std::collections::hash_map::Entry;

use diacraft_container::xml::El;

use super::{Reader, flag};
use crate::error::Error;
use crate::limits::{MAX_COORDINATE, MAX_WAYPOINTS, MAX_WAYPOINTS_EACH};
use crate::model::Point;
use crate::names::Space;
use crate::raw::{Drawn, RawBounds, RawDiagram, RawEdge, RawShape};

impl<'a> Reader<'a> {
    pub(super) fn diagram(&mut self, el: &'a El) -> Result<(), Error> {
        let at = self.raw.diagrams.len();
        let id = el.attr("id").unwrap_or_default();
        let name = self.words(el, "name", id);
        self.raw.diagrams.push(RawDiagram { name: name.trim().into(), resolution: el.attr("resolution"), ..RawDiagram::default() });
        let mut has_plane = false;
        self.children(el, |reader, space, child| {
            // A diagram has one plane.
            if space == Space::Diagram && child.local() == "BPMNPlane" && !has_plane {
                has_plane = true;
                return reader.plane(child, at);
            }
            Ok(())
        })
    }

    fn plane(&mut self, el: &'a El, at: usize) -> Result<(), Error> {
        let plane = self.attribute_reference(el, "bpmnElement");
        if let Some(diagram) = self.raw.diagrams.get_mut(at) {
            diagram.plane = plane;
        }
        self.children(el, |reader, space, child| match (space, child.local()) {
            (Space::Diagram, "BPMNShape") => reader.shape(child, at),
            (Space::Diagram, "BPMNEdge") => reader.edge(child, at),
            _ => Ok(()),
        })
    }

    /// Makes `drawn` what the id of `el`, an element of a diagram, names. → the id.
    fn own_drawn(&mut self, el: &'a El, drawn: Drawn) -> &'a str {
        let id = el.attr("id").map(str::trim).unwrap_or_default();
        if id.is_empty() {
            return id;
        }
        match self.raw.drawn.entry(id) {
            Entry::Vacant(free) => {
                free.insert(drawn);
            }
            Entry::Occupied(_) => self.repeat(id),
        }
        id
    }

    fn shape(&mut self, el: &'a El, at: usize) -> Result<(), Error> {
        let place = self.raw.diagrams.get(at).map_or(0, |diagram| diagram.shapes.len());
        let mut shape = RawShape {
            id: self.own_drawn(el, Drawn::Shape(at, place)),
            of: self.attribute_reference(el, "bpmnElement"),
            bounds: RawBounds::default(),
            label: None,
            is_expanded: flag(el, "isExpanded", false),
            has_marker: flag(el, "isMarkerVisible", false),
            is_vertical: !flag(el, "isHorizontal", true),
        };
        let mut has_bounds = false;
        self.children(el, |reader, space, child| {
            match (space, child.local()) {
                (Space::Bounds, "Bounds") if !has_bounds => {
                    has_bounds = true;
                    shape.bounds = bounds(child);
                }
                (Space::Diagram, "BPMNLabel") => shape.label = reader.label(child)?,
                _ => {}
            }
            Ok(())
        })?;
        if let Some(diagram) = self.raw.diagrams.get_mut(at) {
            diagram.shapes.push(shape);
        }
        Ok(())
    }

    /// The box of a label, when it has a valid one.
    fn label(&mut self, el: &'a El) -> Result<Option<crate::raw::Bounds>, Error> {
        let mut found = None;
        self.children(el, |_, space, child| {
            if space == Space::Bounds && child.local() == "Bounds" && found.is_none() {
                found = bounds(child).valid();
            }
            Ok(())
        })?;
        Ok(found)
    }

    fn edge(&mut self, el: &'a El, at: usize) -> Result<(), Error> {
        let place = self.raw.diagrams.get(at).map_or(0, |diagram| diagram.edges.len());
        let mut edge = RawEdge {
            id: self.own_drawn(el, Drawn::Edge(at, place)),
            of: self.attribute_reference(el, "bpmnElement"),
            from: self.attribute_reference(el, "sourceElement"),
            to: self.attribute_reference(el, "targetElement"),
            points: Vec::new(),
            is_whole: true,
            has_envelope: el.attr("messageVisibleKind").is_some(),
            label: None,
        };
        let mut waypoints = 0_usize;
        self.children(el, |reader, space, child| {
            match (space, child.local()) {
                (Space::Points, "waypoint") => {
                    reader.waypoints = reader.waypoints.saturating_add(1);
                    if reader.waypoints > MAX_WAYPOINTS {
                        return Err(Error::too_large(format!("the diagrams have more than {MAX_WAYPOINTS} waypoints")));
                    }
                    waypoints = waypoints.saturating_add(1);
                    match point(child).filter(|_| waypoints <= MAX_WAYPOINTS_EACH) {
                        Some(point) => edge.points.push(point),
                        None => edge.is_whole = false,
                    }
                }
                (Space::Diagram, "BPMNLabel") => edge.label = reader.label(child)?,
                _ => {}
            }
            Ok(())
        })?;
        if waypoints > MAX_WAYPOINTS_EACH {
            edge.points = Vec::new();
        }
        if let Some(diagram) = self.raw.diagrams.get_mut(at) {
            diagram.edges.push(edge);
        }
        Ok(())
    }
}

/// The coordinate the attribute `name` holds, `None` when it is no number or too far away.
fn coordinate(el: &El, name: &str) -> Option<f64> {
    let value: f64 = el.attr(name)?.trim().parse().ok()?;
    (value.is_finite() && value.abs() <= MAX_COORDINATE).then_some(value)
}

fn point(el: &El) -> Option<Point> {
    coordinate(el, "x").zip(coordinate(el, "y"))
}

fn bounds(el: &El) -> RawBounds {
    let of = |name: &str| coordinate(el, name);
    RawBounds { x: of("x"), y: of("y"), width: of("width"), height: of("height") }
}
