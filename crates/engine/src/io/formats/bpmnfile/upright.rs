//! The message flows of a layout DiaCraft makes that run straight up or down between a shape and a pool, as people draw them.
//!
//! A connector glued to the whole of a pool meets one of its four sides in the middle, which is far from the shape under or over the pool. So where nothing stands in the way, the flow gets a
//! path of its own, as one from a file has: a straight line from the shape to the side of the pool that faces it. Every other flow is routed.

use diacraft_bpmn::model::Point;

/// The least space between a straight flow and what it passes, in inches.
const CLEAR: f64 = 0.05;

/// Where a flow may stand in its share of a shape's width, the first choice first.
const CHOICES: [f64; 3] = [0.5, 0.25, 0.75];

/// A message flow between a shape and a pool, by their places among the boxes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Message {
    /// The place of the flow among the connectors.
    pub(super) link: usize,
    pub(super) shape: usize,
    pub(super) pool: usize,
    /// Whether the flow starts at the shape.
    pub(super) is_from_shape: bool,
}

/// A box on the page: its middle and its size.
pub(super) type Box = (Point, (f64, f64));

fn left(one: &Box) -> f64 {
    one.0.0 - one.1.0 / 2.0
}

fn right(one: &Box) -> f64 {
    one.0.0 + one.1.0 / 2.0
}

fn top(one: &Box) -> f64 {
    one.0.1 + one.1.1 / 2.0
}

fn bottom(one: &Box) -> f64 {
    one.0.1 - one.1.1 / 2.0
}

/// Whether the line up or down the page at `x`, from `low` to `high`, meets `one` or passes it closer than [`CLEAR`].
fn meets(one: &Box, x: f64, low: f64, high: f64) -> bool {
    left(one) - CLEAR < x && x < right(one) + CLEAR && bottom(one) < high && low < top(one)
}

/// The paths of those of `messages` that can run straight, each with the place of its flow: `shapes` are the boxes of all that stands on the page and `pools` those of its pools.
///
/// The flows between one shape and the pools on one side of it have each a share of the shape's width, and stand in the middle of it or, where something is in the way there, beside it.
pub(super) fn paths(messages: &[Message], shapes: &[Box], pools: &[Box]) -> Vec<(usize, Point, Point)> {
    let side = |message: &Message| {
        let (shape, pool) = (shapes.get(message.shape)?, pools.get(message.pool)?);
        if top(pool) <= bottom(shape) {
            Some(false)
        } else if bottom(pool) >= top(shape) {
            Some(true)
        } else {
            None
        }
    };
    let sides: Vec<Option<bool>> = messages.iter().map(side).collect();
    let mut found = Vec::new();
    for (at, (message, side)) in messages.iter().zip(&sides).enumerate() {
        let (Some(is_up), Some(shape), Some(pool)) = (side, shapes.get(message.shape), pools.get(message.pool)) else { continue };
        let is_beside = |other: usize| messages.get(other).is_some_and(|one| one.shape == message.shape) && sides.get(other) == Some(&Some(*is_up));
        let before = (0..at).filter(|other| is_beside(*other)).count();
        let all = (0..messages.len()).filter(|other| is_beside(*other)).count();
        let (start, end) = if *is_up { (top(shape), bottom(pool)) } else { (bottom(shape), top(pool)) };
        let (low, high) = (start.min(end), start.max(end));
        let is_in_the_way = |x: f64, place: usize, own: usize, one: &Box| place != own && meets(one, x, low, high);
        // The pool the shape stands in is passed, and no other.
        let passes = |one: &Box| meets(one, shape.0.0, shape.0.1, shape.0.1);
        let is_clear = |x: &f64| {
            left(pool) < *x
                && *x < right(pool)
                && !shapes.iter().enumerate().any(|(place, one)| is_in_the_way(*x, place, message.shape, one))
                && !pools.iter().enumerate().any(|(place, one)| is_in_the_way(*x, place, message.pool, one) && !passes(one))
        };
        #[expect(clippy::cast_precision_loss, reason = "a page holds at most MAX_LINKS message flows, exact in f64")]
        let choices = CHOICES.map(|share| left(shape) + shape.1.0 * (before as f64 + share) / all as f64);
        if let Some(x) = choices.into_iter().find(is_clear) {
            let (at_shape, at_pool) = ((x, start), (x, end));
            found.push(if message.is_from_shape { (message.link, at_shape, at_pool) } else { (message.link, at_pool, at_shape) });
        }
    }
    found
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/upright/tests.rs"]
mod tests;
