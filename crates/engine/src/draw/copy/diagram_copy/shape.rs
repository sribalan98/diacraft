//! A shape of a page as a draw.io cell (M-OUT-SHAPE, M-OUT-GEO, M-OUT-FILL and M-OUT-GROUP), the one mapping Copy as draw.io Diagram and Save As share.
//!
//! **The box** is the shape's unturned box, `Width` by `Height` about the middle of its frame on the page, measured from its parent's top left; the **turn** and the **flips** are the
//! shape's on the page, its groups' with its own, folded as a mirror within the box and then a turn (as draw.io draws them). The **outline** is a named one where one fits, else an inline
//! stencil of the path DiaCraft draws (`outline.rs`).
//!
//! **A line that is written as a box.** A draw.io arrow whose master in DiaCraft is a line ([`is_boxed_line`]) goes back as the vertex it was: as long as the line and as high as the shape.

mod gradient_direction;
mod mapper;
mod table_row;

pub(super) use mapper::{
    Drawn, Mapper, Place, gradient_stops, is_boxed_line, keeps_library_name, paint, paint_at, parts_are_the_library_shapes, user_text,
};

use diacraft_doc::{Member, Shape, ShapeRef, SheetRef};

use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::shown;

/// The longest a case of the summary is, in characters.
const CASE_CHARS: usize = 120;

/// A shape of the page as the walk reaches it: a shape of the page, or a master's member that an instance leaves out (which has no sheet of the instance's, and is read from the master's).
#[derive(Clone, Debug)]
pub(super) struct Node {
    /// The nearest shape that is the page's own.
    pub base: ShapeRef,
    /// The master's members under it, the outermost first; empty for a shape of the page's own.
    pub left_out: Vec<ShapeRef>,
    /// Whether it is a line that is written as a box ([`Node::boxed`]).
    as_box: bool,
    /// The quarter turns clockwise that the `direction` written for the shape turns its frame by, 1 to 3: a library annotation that a save writes by its name. 0 for every other shape.
    quarters: u8,
}

impl Node {
    pub(super) fn of(at: ShapeRef) -> Node {
        Node { base: at, left_out: Vec::new(), as_box: false, quarters: 0 }
    }

    /// This node, of a line that is written as a box ([`is_boxed_line`]): its turn and its flips are said as a box's.
    fn boxed(&self) -> Node {
        Node { base: self.base.clone(), left_out: self.left_out.clone(), as_box: true, quarters: 0 }
    }

    /// This node, of an annotation that is written with a `direction` that turns its frame by `quarters` quarter turns clockwise: its box, turn and flips are said against it.
    fn turned(&self, quarters: u8) -> Node {
        Node { quarters, ..self.clone() }
    }

    /// The `direction` the shape is written with, if its frame is turned by one.
    fn direction(&self) -> Option<&'static str> {
        match self.quarters {
            1 => Some("south"),
            2 => Some("west"),
            3 => Some("north"),
            _ => None,
        }
    }

    /// Whether the cell's sides are the frame's swapped: the shape is turned a quarter or three by its `direction`.
    pub(super) fn swaps_sides(&self) -> bool {
        self.quarters % 2 == 1
    }

    /// The turn of the frame by the written `direction`, in radians clockwise.
    fn direction_turn(&self) -> f64 {
        f64::from(self.quarters) * std::f64::consts::FRAC_PI_2
    }

    /// The node of a member of this one.
    pub(super) fn child(&self, member: Member) -> Node {
        let (at, local) = match member {
            Member::Local(at) => (at, true),
            Member::Omitted(at) => (at, false),
        };
        if local && self.left_out.is_empty() {
            return Node::of(at);
        }
        let mut left_out = self.left_out.clone();
        left_out.push(at);
        Node { base: self.base.clone(), left_out, as_box: false, quarters: 0 }
    }

    /// The shape itself.
    pub(super) fn at(&self) -> &ShapeRef {
        self.left_out.last().unwrap_or(&self.base)
    }

    pub(super) fn sheet(&self) -> SheetRef {
        SheetRef::Shape(self.at().clone())
    }

    /// A point of the shape's frame on the page.
    pub(super) fn to_page(&self, reader: &Reader<'_>, p: P) -> P {
        let p = self.left_out.iter().rev().fold(p, |p, at| reader.pose(&SheetRef::Shape(at.clone())).up(p));
        reader.to_page(&self.base, p)
    }

    /// A point of the frame of the shape's parent (where its pin and ends are) on the page.
    pub(super) fn parent_to_page(&self, reader: &Reader<'_>, p: P) -> P {
        if self.left_out.is_empty() {
            return reader.parent_to_page(&self.base, p);
        }
        let p = self.left_out.iter().rev().skip(1).fold(p, |p, at| reader.pose(&SheetRef::Shape(at.clone())).up(p));
        reader.to_page(&self.base, p)
    }

    /// The flips of the shape on the page, as the cell says them: an odd number of `FlipX` (or `FlipY`) among it and its groups is a flip. For a box see [`Node::said_across`]. For a shape written
    /// with a `direction` that turns its frame a quarter, the two change places: draw.io changes them about for `south` and `north`, mirrors, and then turns.
    pub(super) fn flips(&self, reader: &Reader<'_>) -> (bool, bool) {
        let (x, y) = self.own_flips(reader);
        let (x, y) = if self.said_across(reader) { (!x, !y) } else { (x, y) };
        if self.swaps_sides() { (y, x) } else { (x, y) }
    }

    /// The flips the shape's text block is measured with: the shape's own, and for a box that is said the other way round, as it is said.
    pub(super) fn frame_flips(&self, reader: &Reader<'_>) -> (bool, bool) {
        let (x, y) = self.own_flips(reader);
        if self.as_box && self.said_across(reader) { (!x, !y) } else { (x, y) }
    }

    /// The flips as the cells hold them.
    fn own_flips(&self, reader: &Reader<'_>) -> (bool, bool) {
        let chain = (1..=self.base.path.len())
            .filter_map(|k| Some(ShapeRef { owner: self.base.owner, path: self.base.path.get(..k)?.to_vec() }))
            .chain(self.left_out.iter().cloned());
        chain.fold((false, false), |(x, y), at| {
            let sheet = SheetRef::Shape(at);
            (x != (reader.number(&sheet, "FlipX") != 0.0), y != (reader.number(&sheet, "FlipY") != 0.0))
        })
    }

    /// The turn of the shape on the page, in radians counterclockwise from `0` to a whole turn, with its flips taken away (a mirror within the box, then the turn).
    pub(super) fn turn(&self, reader: &Reader<'_>) -> f64 {
        let turn = self.own_turn(reader);
        let turn = if self.said_across(reader) { within_a_turn(turn + std::f64::consts::PI) } else { turn };
        // The `direction` written beside the box does the turn of its quarters, so `rotation` is the rest.
        if self.quarters == 0 { turn } else { within_a_turn(turn + self.direction_turn()) }
    }

    /// The turn with the flips as the cells hold them.
    fn own_turn(&self, reader: &Reader<'_>) -> f64 {
        let a = self.to_page(reader, (0.0, 0.0));
        let b = self.to_page(reader, (1.0, 0.0));
        let (flip_x, _) = self.own_flips(reader);
        let (dx, dy) = if flip_x { (a.0 - b.0, a.1 - b.1) } else { (b.0 - a.0, b.1 - a.1) };
        within_a_turn(dy.atan2(dx))
    }

    /// The turn of the shape's label as the file says it: `TxtAngle`, and for a box the label's turn against the box as the box is written.
    pub(super) fn label_turn(&self, reader: &Reader<'_>, sheet: &SheetRef) -> f64 {
        if !self.as_box && self.quarters == 0 {
            return within_a_turn(reader.number(sheet, "TxtAngle"));
        }
        let said = if self.said_across(reader) { std::f64::consts::PI } else { 0.0 };
        within_a_turn(self.label_against_the_line(reader) - said)
    }

    /// The turn of the label of a line against the way the line runs, or of an annotation against the box it is written as: `TxtAngle` less the turn of the frame that the written `direction` does.
    /// Under one flip `TxtAngle` counts the other way round.
    fn label_against_the_line(&self, reader: &Reader<'_>) -> f64 {
        let (x, y) = self.own_flips(reader);
        let turn = reader.number(&SheetRef::Shape(self.base.clone()), "TxtAngle");
        let counted = if x == y { turn } else { -turn };
        within_a_turn(counted - self.direction_turn())
    }

    /// Whether a box's pose is said the other way round. A box flipped across was opened as a line that runs the other way, with its label turned back by half a turn against it so
    /// that it reads as it did (`drawiofile/library.rs`). A box whose label is half a turn or three quarters against its line is written with both its flips changed and half a turn
    /// less, which draws the same, and the label's turn less by as much.
    /// A shape written with a `direction` is the same: its label stands half a turn or three quarters against the box as written (item 5), which a flip made in DiaCraft does.
    fn said_across(&self, reader: &Reader<'_>) -> bool {
        (self.as_box || self.quarters != 0)
            && (std::f64::consts::PI - 1e-4..std::f64::consts::TAU - 1e-4).contains(&self.label_against_the_line(reader))
    }
}

/// What names a shape in the summary: its name, or `Sheet.<ID>`.
pub(super) fn case_name(shape: &Shape) -> String {
    let name = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()));
    name.map_or_else(|| format!("Sheet.{}", shape.id), |n| shown(n, CASE_CHARS))
}

/// `radians` as an angle from `0` to less than a whole turn.
fn within_a_turn(radians: f64) -> f64 {
    let turn = radians.rem_euclid(std::f64::consts::TAU);
    if turn.is_finite() && (turn - std::f64::consts::TAU).abs() >= 1e-9 { turn } else { 0.0 }
}
