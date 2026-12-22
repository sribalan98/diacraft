//! The look of a node.

use diacraft_color::Rgba;
use diacraft_container::xml::El;

use super::{Geometry, Line, NodeLook, kind, line, measure};
use crate::error::Error;
use crate::label::checked_colour;
use crate::limits::MIN_SIDE;
use crate::notes::{Notes, class};
use crate::ns::At;
use crate::outline::Outline;
use crate::value::flag;

/// The side of a node whose width or height is no length, in the file's units.
const USUAL_SIDE: f64 = 30.0;

/// What a node is among the groups of the program that draws the looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Group {
    #[default]
    No,
    Open,
    /// It is drawn closed, with its members out of sight.
    Closed,
}

/// The look found, the labels it has, and the group its drawing says it is.
pub(crate) struct Found<'a> {
    pub(crate) look: NodeLook,
    /// `None` when the node has no element for a label, which is not a label with no text.
    pub(crate) labels: Option<Vec<&'a El>>,
    pub(crate) group: Group,
}

/// Reads the look `drawn` gives the node `id`. `as_group` is what the node itself says it is.
pub(crate) fn read<'a>(drawn: At<'a>, (id, as_group): (&str, Group), notes: &mut Notes) -> Result<Found<'a>, Error> {
    let (active, all) = active(drawn, notes)?;
    let mut group = as_group;
    if is_group(&active) && group == Group::No {
        group = Group::Open;
    }
    if group != Group::No && is_closed(&active)? == Some(true) {
        group = Group::Closed;
    }
    // A closed group is drawn open: by the first of its looks that is an open one's, else by the first of all.
    let mut chosen = active;
    if group == Group::Closed {
        notes.add(class::GROUP_OPENED, id);
        if let Some(all) = all
            && is_closed(&chosen)? != Some(false)
            && let Some(open) = open_one(&all)?
        {
            chosen = open;
        }
    }
    let (look, labels) = one(&chosen, id, notes)?;
    Ok(Found { look, labels, group })
}

/// The look in use among those `drawn` holds, and the element that holds them all when there are several to choose from.
fn active<'a>(drawn: At<'a>, notes: &mut Notes) -> Result<(At<'a>, Option<At<'a>>), Error> {
    if !matches!(drawn.name(), "ProxyAutoBoundsNode" | "ProxyShapeNode") {
        return Ok((drawn, None));
    }
    let Some(list) = drawn.look("Realizers")? else { return Ok((drawn, None)) };
    let mut count = 0_usize;
    for look in list.looks() {
        look?;
        count = count.saturating_add(1);
    }
    let index = list.attr("active").map_or(Some(0), |text| {
        let index = text.trim().parse::<usize>().ok().filter(|index| *index < count);
        if index.is_none() {
            notes.invalid("active", text);
        }
        index
    });
    let Some(active) = list.looks().nth(index.unwrap_or(0)).transpose()? else { return Ok((drawn, None)) };
    Ok((active, Some(list)))
}

/// The look of `all` that a closed group is drawn by: the first that is an open one's, else the first.
fn open_one<'a>(all: &At<'a>) -> Result<Option<At<'a>>, Error> {
    let mut first = None;
    for look in all.looks() {
        let look = look?;
        if is_closed(&look)? == Some(false) {
            return Ok(Some(look));
        }
        first.get_or_insert(look);
    }
    Ok(first)
}

fn is_group(el: &At<'_>) -> bool {
    matches!(el.name(), "GroupNode" | "GenericGroupNode")
}

/// What the state of `el` says of it. `None` when it says nothing.
fn is_closed(el: &At<'_>) -> Result<Option<bool>, Error> {
    Ok(el.look("State")?.and_then(|state| state.attr("closed")).and_then(flag))
}

/// The look and the labels of the one element `el`.
fn one<'a>(el: &At<'a>, id: &str, notes: &mut Notes) -> Result<(NodeLook, Option<Vec<&'a El>>), Error> {
    let mut look = NodeLook { geometry: None, outline: Outline::Box, fill: None, line: Line::USUAL };
    let mut shape = None;
    let mut labels = Vec::new();
    for child in el.looks() {
        let child = child?;
        match child.name() {
            "Geometry" => look.geometry = look.geometry.or(geometry(child.el, notes)),
            "Fill" => look.fill = fill(&child, id, notes),
            "BorderStyle" => look.line = line(&child, notes),
            "Shape" => shape = child.attr("type"),
            "NodeLabel" => labels.push(child.el),
            "Image" if child.attr("href").is_some() => notes.add(class::EXTERNAL_IGNORED, "href"),
            // Insets, bounds, shadows and the state steer how the program that wrote the file draws and resizes.
            _ => {}
        }
    }
    if matches!(el.name(), "ShapeNode" | "GroupNode") {
        let (outline, is_exact) = shape.map_or((Outline::Box, false), Outline::of);
        look.outline = outline;
        if !is_exact {
            notes.add(class::SHAPE_APPROXIMATED, shape.unwrap_or(el.name()));
        }
    } else if !is_group(el) {
        notes.add(class::SHAPE_APPROXIMATED, kind(el));
    }
    Ok((look, (!labels.is_empty()).then_some(labels)))
}

/// The box `el` gives. `None` without a place.
fn geometry(el: &El, notes: &mut Notes) -> Option<Geometry> {
    let (x, y) = (measure(el, "x", notes), measure(el, "y", notes));
    let mut side = |name: &str| {
        let text = el.attr(name).unwrap_or_default();
        crate::value::coordinate(text).filter(|length| *length >= MIN_SIDE).unwrap_or_else(|| {
            notes.invalid(name, text);
            USUAL_SIDE
        })
    };
    let (width, height) = (side("width"), side("height"));
    Some(Geometry { x: x?, y: y?, width, height })
}

/// The fill `el` gives the node `id`. `None` for none.
fn fill(el: &At<'_>, id: &str, notes: &mut Notes) -> Option<Rgba> {
    if el.attr("hasColor").and_then(flag) == Some(false) || el.attr("transparent").and_then(flag) == Some(true) {
        return None;
    }
    let colour = checked_colour("color", el.attr("color")?, notes)?;
    if el.attr("color2").is_some_and(|text| crate::value::colour(text).is_some_and(|second| second != colour)) {
        notes.add(class::GRADIENT_APPROXIMATED, id);
    }
    Some(colour)
}
