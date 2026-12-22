//! Places for a graph that has groups and no layout of its own: the nodes inside a group are laid out, the group is made as large as they need, and then it is laid out among the nodes beside it.

use diacraft_graphml::Graph;
use diacraft_layout::{Graph as Boxes, Node as Sized, Settings, Style};

use super::arrange::FLOWING;
use crate::draw::container::{BAND_INCHES, DEFAULT_MARGIN_INCHES};
use crate::graphpage::node::{Place, grid};

/// The nodes beside each other, and the edges between them: level 0 is the page's, and level `n` is that of the members of node `n - 1`.
struct Levels {
    members: Vec<Vec<usize>>,
    /// Each edge as the places of its two ends in `members`, at the level where the two are in different nodes.
    edges: Vec<Vec<(u32, u32)>>,
}

/// Where a node is among the levels.
#[derive(Clone, Copy)]
struct Spot {
    level: usize,
    /// Its place among the nodes of the level.
    place: u32,
    /// How many groups it is inside.
    depth: usize,
}

type P = (f64, f64);

impl Levels {
    fn of(graph: &Graph) -> Levels {
        let count = graph.nodes.len().saturating_add(1);
        let mut levels = Levels { members: vec![Vec::new(); count], edges: vec![Vec::new(); count] };
        let mut spots: Vec<Spot> = Vec::with_capacity(graph.nodes.len());
        for (at, node) in graph.nodes.iter().enumerate() {
            let level = node.parent.map_or(0, |group| group.saturating_add(1));
            let depth = node.parent.and_then(|group| spots.get(group)).map_or(0, |group| group.depth.saturating_add(1));
            let Some(members) = levels.members.get_mut(level) else { continue };
            spots.push(Spot { level, place: u32::try_from(members.len()).unwrap_or(u32::MAX), depth });
            members.push(at);
        }
        for edge in &graph.edges {
            let (Some(mut from), Some(mut to)) = (spots.get(edge.source.node).copied(), spots.get(edge.target.node).copied()) else { continue };
            while from.level != to.level {
                // The end that is inside more groups goes out of one.
                let deeper = if from.depth >= to.depth { &mut from } else { &mut to };
                let Some(group) = deeper.level.checked_sub(1).and_then(|group| spots.get(group)) else { break };
                *deeper = *group;
            }
            if let Some(edges) = levels.edges.get_mut(from.level).filter(|_| from.level == to.level) {
                edges.push((from.place, to.place));
            }
        }
        levels
    }
}

/// The places of the nodes of `graph`, whose own sizes are `sizes`.
pub(super) fn place(graph: &Graph, sizes: &[P]) -> Vec<Place> {
    let levels = Levels::of(graph);
    let mut places: Vec<Place> = sizes.iter().map(|size| Place { centre: (0.0, 0.0), size: *size }).collect();
    // A group comes before its members, so from the last to the first each is as large as its members need before it is placed itself. The first level is last.
    for level in (0..levels.members.len()).rev() {
        let Some(members) = levels.members.get(level).filter(|members| !members.is_empty()) else { continue };
        let sizes: Vec<P> = members.iter().filter_map(|member| places.get(*member)).map(|place| place.size).collect();
        let centres = lay_out(&sizes, levels.edges.get(level).map_or(&[], Vec::as_slice));
        let round = bounds(&centres, &sizes);
        let middle = ((round[0].0 + round[1].0) / 2.0, (round[0].1 + round[1].1) / 2.0);
        // The heading of a group lies over its members, so they stand lower than its middle.
        let group = level.checked_sub(1).and_then(|group| places.get_mut(group));
        let down = if let Some(group) = group {
            let heading = group.size.1.max(BAND_INCHES);
            let inside = (round[1].0 - round[0].0, round[1].1 - round[0].1);
            group.size = (group.size.0.max(inside.0 + 2.0 * DEFAULT_MARGIN_INCHES), inside.1 + 2.0 * DEFAULT_MARGIN_INCHES + heading);
            heading / 2.0
        } else {
            0.0
        };
        for (member, centre) in members.iter().zip(centres) {
            if let Some(place) = places.get_mut(*member) {
                place.centre = (centre.0 - middle.0, centre.1 - middle.1 - down);
            }
        }
    }
    // From the first to the last, each member goes where its group is.
    for at in 0..places.len() {
        let group = graph.nodes.get(at).and_then(|node| node.parent).and_then(|group| places.get(group)).map(|group| group.centre);
        if let (Some(group), Some(place)) = (group, places.get_mut(at)) {
            place.centre = (place.centre.0 + group.0, place.centre.1 + group.1);
        }
    }
    places
}

/// The centres of boxes of `sizes` joined by `edges`, as Re-Layout Page's flowchart places them, or in a grid where it will not.
fn lay_out(sizes: &[P], edges: &[(u32, u32)]) -> Vec<P> {
    let start = grid(sizes, FLOWING.gaps);
    let nodes = sizes.iter().zip(&start).map(|(size, at)| Sized { width: size.0, height: size.1, x: at.0, y: at.1 }).collect();
    let settings = Settings { style: Style::Flowchart(FLOWING.direction), gap_x: FLOWING.gaps.0, gap_y: FLOWING.gaps.1 };
    diacraft_layout::layout(&Boxes { nodes, edges: edges.to_vec() }, &settings).unwrap_or(start)
}

/// The lower left and the upper right of the boxes of `sizes` round `centres`.
fn bounds(centres: &[P], sizes: &[P]) -> [P; 2] {
    let mut round = [(f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY)];
    for (centre, size) in centres.iter().zip(sizes) {
        let half = (size.0 / 2.0, size.1 / 2.0);
        round[0] = (round[0].0.min(centre.0 - half.0), round[0].1.min(centre.1 - half.1));
        round[1] = (round[1].0.max(centre.0 + half.0), round[1].1.max(centre.1 + half.1));
    }
    round
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/graphmlfile/nest/tests.rs"]
mod tests;
