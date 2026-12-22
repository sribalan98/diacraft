//! The page's routing scene, kept by the session and put right by pointer: the router's [`Scene::obstacles`] (
//! `obstacle.rs`), [`Scene::wires`] and [`Scene::settings`], read once and not at every edit.
//!
//! **How it stays right: nothing depends on it being right.** [`Scene::put_right`] compares each top-level shape by pointer with the allocation it
//! read ([`Mark`]): a shape that is written, or whose cell reads a written one, is another allocation and is read again; a change of the page's or
//! the document's sheet, a style or a master, a first read and a repeated `ID` read the page whole. `put.rs` has the steps and `kept.rs` the scenes a
//! session keeps. **What it reports** ([`Changed`], the edit's cause C): the obstacles that came, moved, changed their
//! box, were shown or hidden, or went, from the box last settled on; a setting alone is no change (item 3). Each pointer,
//! shape, `Connect` row and route row is a step of the edit's work, charged before the read, what is read is capped in page order ([`Caps`],
//! [`MAX_SCENE_SHAPES`]), and [`Scene::held_bytes`] counts what it holds (`price.rs`).

pub(in crate::draw) mod caps;
mod cut;
mod inputs;
mod kept;
mod price;
mod put;
mod scene;

use std::sync::{Arc, Weak};

use diacraft_route::{Obstacle, Point, Rect, Wire};

use crate::draw::obstacle::ObstacleFacts;

use self::inputs::Inputs;
use self::scene::{Body, Cand, Class, Glue, Line, PageCells, Top};

pub(crate) use caps::Caps;
pub(crate) use cut::Cut;
pub(crate) use kept::{InUse, KeptScenes, with_scene};
pub(crate) use scene::{Changed, ChangedObstacle, ConnectorFacts, LegsState, Pending, Reads, Scene, clamp_spacing};

/// The most two-dimensional top-level shapes and group members the scene reads as obstacle candidates, in page order (the snap index's `MAX_INDEXED`). A shape past it is no
/// obstacle, and the first edit that meets the cut says so once.
pub(crate) const MAX_SCENE_SHAPES: usize = 10_000;
/// The identity of a shared allocation as the scene read it: a weak pointer, which keeps the allocation's address from being given to another and holds none of its contents.
/// A value behind an `Arc` that is written is another allocation (`Arc::make_mut` copies a shared one and moves one that has a weak pointer), so equal pointers are the same value.
#[derive(Clone, Debug)]
struct Mark<T>(Option<Weak<T>>);

impl<T> Mark<T> {
    fn of(arc: Option<&Arc<T>>) -> Mark<T> {
        Mark(arc.map(Arc::downgrade))
    }

    fn same(&self, now: Option<&Arc<T>>) -> bool {
        match (&self.0, now) {
            (None, None) => true,
            (Some(kept), Some(now)) => std::ptr::eq(kept.as_ptr(), Arc::as_ptr(now)),
            _ => false,
        }
    }
}

/// The obstacle the router is given for a candidate.
fn obstacle_of(facts: &ObstacleFacts) -> Obstacle {
    Obstacle { id: facts.id, rect: rect_of(facts), pass_level: facts.pass_x, pass_upright: facts.pass_y }
}

/// The box of a candidate, as the router has boxes.
fn rect_of(facts: &ObstacleFacts) -> Rect {
    Rect { x0: facts.bounds.x0, y0: facts.bounds.y0, x1: facts.bounds.x1, y1: facts.bounds.y1 }
}

/// The wire the router is given for a connector's legs.
fn wire_of(id: u32, legs: &[(Point, Point)], glue: [Option<u32>; 2]) -> Wire {
    Wire { id, legs: legs.to_vec(), glued: glue }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/route_scene/tests.rs"]
mod tests;
