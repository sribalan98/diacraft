//! The lane of a connector: the way a layered layout keeps free for it past the shapes of the layers between its two ends.
//!
//! A lane is a list of corners from the connector's begin to its end, level and upright by turns, with neither end in it. It crosses each layer on a line of its own, at least half the space
//! between shapes from the shapes and the lanes beside it, and it changes its line in the middle of the space between two layers, where no shape stands. A connector between two layers that
//! follow each other passes nothing and has no lane.

mod laid;

pub(crate) use laid::Laid;

use std::collections::HashMap;

use crate::layered::Band;
use crate::model::size;

/// The way a layout keeps free for a connector.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lane {
    /// Its corners from the connector's begin to its end, neither end among them, level and upright by turns. Empty for a connector that passes no layer.
    pub corners: Vec<P>,
    /// The middle of the room kept for the connector's label on it, when it asked for some.
    pub label: Option<P>,
}

/// A place in the frame or on the page.
type P = (f64, f64);

impl Lane {
    fn each(&mut self) -> impl Iterator<Item = &mut P> {
        self.corners.iter_mut().chain(self.label.iter_mut())
    }

    fn points(&self) -> impl Iterator<Item = &P> {
        self.corners.iter().chain(self.label.iter())
    }
}

/// The lane through the stand-ins `run` (the place across and the layer of each), down the layers. `room` is the stand-in the label has its room at.
pub(crate) fn lane(run: impl Iterator<Item = (f64, usize)>, room: Option<usize>, bands: &[Band]) -> Lane {
    let after = |layer: usize| bands.get(layer).map(|band| band.after);
    let mut out = Lane::default();
    for (at, (across, layer)) in run.enumerate() {
        let (Some(enter), Some(leave)) = (layer.checked_sub(1).and_then(after), after(layer)) else { continue };
        if room == Some(at) {
            out.label = bands.get(layer).map(|band| (across, band.middle));
        }
        match out.corners.last_mut() {
            Some(last) if last.0 == across => last.1 = leave,
            _ => out.corners.extend([(across, enter), (across, leave)]),
        }
    }
    out
}

/// The room each connector of `clean` asks for, where `edges` are the connectors as they were given, with the room of each: the most of those that are the same.
pub(crate) fn rooms(edges: &[(u32, u32)], asked: &[f64], clean: &[(u32, u32)]) -> Vec<f64> {
    let mut most: HashMap<(u32, u32), f64> = HashMap::new();
    for (edge, room) in edges.iter().zip(asked).filter(|(_, room)| room.is_finite()) {
        let held = most.entry(*edge).or_default();
        *held = held.max(size(*room));
    }
    clean.iter().map(|edge| most.get(edge).copied().unwrap_or(0.0)).collect()
}

/// The lanes of `edges`, the connectors as they were given, from those of `clean`.
pub(crate) fn as_given(edges: &[(u32, u32)], clean: &[(u32, u32)], lanes: &[Lane]) -> Vec<Lane> {
    edges.iter().map(|edge| clean.binary_search(edge).ok().and_then(|at| lanes.get(at)).cloned().unwrap_or_default()).collect()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/layout/src/lanes/tests.rs"]
mod tests;
