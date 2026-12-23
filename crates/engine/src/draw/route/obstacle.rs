//! What a connector's route goes round, and the `ObjType` 1 that gluing writes (`docs/commands/connectors.md` "What a
//! route goes round").
//!
//! An obstacle is a top-level shape, or a member of a group that holds 8 and not 1 down to [`MAX_MEMBER_DEPTH`] levels, that is two-dimensional with
//! a box inside [`MAX_COORD`], placeable and shown; it is its level box on the page ([`Reader::corners`]).
//! `ShapePermeableX` and `ShapePermeableY` let legs through ([`ObstacleFacts::pass_x`], [`ObstacleFacts::pass_y`]),
//! and the shape that holds an end of the connector is the router's to exempt. [`make_placeable`] writes in the undo step of the
//! glue and leaves a guarded cell, the glue made all the same. A group's members are charged one for each shape looked at to the caller's `budget`, a
//! page's layers are read once for a call ([`HiddenLayers`]), and the glued shapes come from one pass over the `Connect` rows ([`glued_to`]).

mod hidden_layers;
mod obstacle_facts;

pub(crate) use hidden_layers::HiddenLayers;
pub(crate) use obstacle_facts::ObstacleFacts;

use std::collections::HashSet;

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, ShapeRef, ShapeType, SheetRef, Value, WriteOrigin, WriteOutcome};

use diacraft_route::{Step, Work};

use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::{MAX_COORD, Problem};

/// How many levels of groups below a top-level group are looked into for obstacles: a group that holds 8 and not 1 gives its members, and theirs, down to this many levels.
/// (Not [`crate::draw::MAX_GROUP_DEPTH`], which is how deep a person may nest groups.)
pub(crate) const MAX_MEMBER_DEPTH: usize = 8;

/// `ObjType` flag 1: placeable, an obstacle and a node for layout.
pub(crate) const PLACEABLE: u8 = 1;
/// Flag 2: routable, which must be one-dimensional.
pub(crate) const ROUTABLE: u8 = 2;
/// Flag 4: neither, which outranks 1 and 2.
pub(crate) const NEITHER: u8 = 4;
/// Flag 8: a group whose members are placeable or routable.
pub(crate) const MEMBERS: u8 = 8;

/// The cells that are the ends of a connector.
const END_CELLS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// What an `ObjType` says of a shape, by mask: `4` outranks `1` and `2`, `8` combines with the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ObjKind {
    /// Flag 1 and not 4: an obstacle, and a node for layout.
    pub placeable: bool,
    /// Flag 2 and not 4: may be a connector (a one-dimensional shape).
    pub routable: bool,
    /// Flag 4: neither a node nor a connector.
    pub neither: bool,
    /// Flag 8: a group whose members are placeable or routable.
    pub members: bool,
    /// None of 1, 2 and 4: the application chooses, by what the shape is joined to.
    pub undecided: bool,
}

/// A box on the page, level and upright, `x` right and `y` up: the box round the corners of a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bounds {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

/// Why a shape is no obstacle, in the words `shape.behavior` gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotObstacle {
    /// Deleted from its master (`Del`).
    Deleted,
    /// One-dimensional: a connector or a line.
    OneD,
    /// A guide.
    Guide,
    /// A box that is not finite, lies beyond the page's reach or has no area.
    NoBox,
    /// `ObjType` holds 4: neither.
    Neither,
    /// A group that holds 8 and not 1: its members are the obstacles, not the group.
    GroupMembers,
    /// `ObjType` holds 2 and not 1: routable, and no node.
    Routable,
    /// `ObjType` holds none of 1, 2 and 4 and no connector is glued to the shape.
    NotPlaced,
    /// Every layer the shape is on is hidden.
    Hidden,
}

/// What [`obstacles_of`] and [`candidates_below`] found.
#[derive(Debug, Default)]
pub(crate) struct Found {
    /// The shapes, in document order.
    pub obstacles: Vec<ObstacleFacts>,
    /// The read stopped because `budget` was spent: there are shapes it did not look at.
    pub cut: bool,
    /// The read stopped because the work it was given ([`candidates_below`]) was refused a step: there are shapes it did not look at, and **what it found is not what a read would find**. A cut
    /// of `budget` is a rule of the page and this is not: the caller's work ran out.
    pub refused: bool,
}

impl NotObstacle {
    /// The reason, for the person and for the program that asks.
    pub(crate) fn words(self) -> &'static str {
        match self {
            NotObstacle::Deleted => "it is deleted from its master",
            NotObstacle::OneD => "it is a connector or a line, which a route does not go round",
            NotObstacle::Guide => "it is a guide, an aid and no shape",
            NotObstacle::NoBox => "its box is empty or lies beyond the page's reach",
            NotObstacle::Neither => "its placement behavior is Do not lay out and route around",
            NotObstacle::GroupMembers => {
                "it is a group whose members are placed and not the group (ObjType 8 without 1): its members are the obstacles"
            }
            NotObstacle::Routable => "it is marked routable and not placeable (ObjType 2)",
            NotObstacle::NotPlaced => "its placement behavior is Let the application decide and no connector is glued to it",
            NotObstacle::Hidden => "every layer it is on is hidden",
        }
    }
}

/// What the flags of an `ObjType` say.
pub(crate) const fn obj_kind(flags: u8) -> ObjKind {
    let neither = flags & NEITHER != 0;
    ObjKind {
        placeable: flags & PLACEABLE != 0 && !neither,
        routable: flags & ROUTABLE != 0 && !neither,
        neither,
        members: flags & MEMBERS != 0,
        undecided: flags & (PLACEABLE | ROUTABLE | NEITHER) == 0,
    }
}

/// The flags a cell's number holds: a whole number of a byte (`PtgByte`), rounded to the nearest, and 0 for anything else (not a number, below 0 or above 255).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is rounded and clamped to 0 to 255")]
pub(crate) fn flags_of(value: f64) -> u8 {
    let rounded = value.round();
    if rounded.is_finite() && (0.0..=255.0).contains(&rounded) { rounded as u8 } else { 0 }
}

/// The box round four corners, or `None` when a number is not finite or lies beyond [`MAX_COORD`] or the box has no area.
fn bounds_of(corners: [P; 4]) -> Option<Bounds> {
    let mut b = Bounds { x0: f64::INFINITY, y0: f64::INFINITY, x1: f64::NEG_INFINITY, y1: f64::NEG_INFINITY };
    for (x, y) in corners {
        if !(x.is_finite() && y.is_finite() && x.abs() <= MAX_COORD && y.abs() <= MAX_COORD) {
            return None;
        }
        (b.x0, b.y0, b.x1, b.y1) = (b.x0.min(x), b.y0.min(y), b.x1.max(x), b.y1.max(y));
    }
    (b.x1 > b.x0 && b.y1 > b.y0).then_some(b)
}

/// Reads shape `at`, **whatever is glued to it**: its box, flags, pass cells and layers; or why it can never be an obstacle (a connector or a line, a guide, a deleted shape, a box that
/// is no box). [`ObstacleFacts::check`] then says whether it is one now.
pub(crate) fn read_candidate(reader: &Reader<'_>, at: &ShapeRef, layers: &HiddenLayers) -> Result<ObstacleFacts, NotObstacle> {
    let shape = reader.doc().shape(at).ok_or(NotObstacle::NoBox)?;
    if shape.del {
        return Err(NotObstacle::Deleted);
    }
    if shape.kind == ShapeType::Guide {
        return Err(NotObstacle::Guide);
    }
    let sheet = SheetRef::Shape(at.clone());
    if reader.is_one_d(&sheet) {
        return Err(NotObstacle::OneD);
    }
    let bounds = bounds_of(reader.corners(at)).ok_or(NotObstacle::NoBox)?;
    let flags = flags_of(reader.number(&sheet, "ObjType"));
    Ok(ObstacleFacts {
        id: shape.id,
        bounds,
        flags,
        kind: obj_kind(flags),
        pass_x: reader.number(&sheet, "ShapePermeableX") != 0.0,
        pass_y: reader.number(&sheet, "ShapePermeableY") != 0.0,
        hidden: layers.hides(reader, &sheet, shape),
    })
}

/// The obstacles of a top-level shape `top`: the shape itself, or, for a group that holds 8 and not 1, its members by the same rule down to [`MAX_MEMBER_DEPTH`] levels (a group of 9
/// is one obstacle and its members are not looked at). `glued` says whether a connector is glued to a shape by its `ID`. Each shape looked at takes one from `budget`; when it is spent the
/// read stops and says so.
///
/// **What it holds.** The groups being read are an explicit stack of the group and the next member to look at, at most [`MAX_MEMBER_DEPTH`] of them whatever a group holds: a group of
/// 200,000 members read with a budget of 50 makes 50 references to members, and not 200,000 first.
#[cfg_attr(not(test), expect(dead_code, reason = "the oracle of the kept scene's tests and the router's caller, which is not built yet"))]
pub(crate) fn obstacles_of(reader: &Reader<'_>, top: &ShapeRef, layers: &HiddenLayers, glued: &dyn Fn(u32) -> bool, budget: &mut usize) -> Found {
    walk(reader, top, None, layers, &|facts| facts.is_obstacle(glued(facts.id)), budget, None)
}

/// Every two-dimensional shape [`obstacles_of`] looks at, **whether or not it is an obstacle now**: the shapes of the same walk that have a box, in document order, each with the
/// facts that decide it ([`ObstacleFacts::check`]). The kept scene holds these, so that a connector glued to a shape or a layer shown changes what is an obstacle with no read of the
/// shape (`route_scene.rs`). The budget and the groups are [`obstacles_of`]'s; this is for a top-level shape the caller has read already.
/// `facts` are [`read_candidate`]'s for `top`: the shape is not read again, and still takes one from `budget`. **Each member is charged to `work` before it is read** (one step, the shape's own
/// look having been charged by the caller who read it), and a step that is refused stops the walk with [`Found::refused`]: a walk given one step reads one member, however many the group holds.
pub(crate) fn candidates_below(
    reader: &Reader<'_>,
    top: &ShapeRef,
    facts: ObstacleFacts,
    layers: &HiddenLayers,
    budget: &mut usize,
    work: &mut Work,
) -> Found {
    walk(reader, top, Some(facts), layers, &|_| true, budget, Some(work))
}

/// The walk of [`obstacles_of`] and [`candidates_below`]: the shapes it reaches that `keep` takes. `known` is the facts of `top` where the caller has them. With a `work`, every shape that is
/// read (every one but a `top` that is `known`) is charged one step of it first, after the budget has said there is room for it, so that a refusal reads nothing more.
fn walk(
    reader: &Reader<'_>,
    top: &ShapeRef,
    mut known: Option<ObstacleFacts>,
    layers: &HiddenLayers,
    keep: &dyn Fn(&ObstacleFacts) -> bool,
    budget: &mut usize,
    mut work: Option<&mut Work>,
) -> Found {
    let mut found = Found::default();
    let mut open: Vec<(ShapeRef, usize)> = Vec::new();
    let mut next = Some(top.clone());
    loop {
        if let Some(at) = next.take() {
            if *budget == 0 {
                found.cut = true;
                break;
            }
            if known.is_none() && work.as_deref_mut().is_some_and(|work| !work.charge_for(Step::Visit, 1)) {
                found.refused = true;
                break;
            }
            *budget -= 1;
            let read = match known.take() {
                Some(facts) => Ok(facts),
                None => read_candidate(reader, &at, layers),
            };
            if let Ok(facts) = read {
                if facts.kind.members && !facts.kind.placeable {
                    // The members of a group at level 0 are level 1, and so on: those at level `MAX_MEMBER_DEPTH` are read, theirs are not.
                    if open.len() < MAX_MEMBER_DEPTH {
                        open.push((at, 0));
                    }
                } else if keep(&facts) {
                    found.obstacles.push(facts);
                }
            }
        }
        // The next member of the innermost group that has one, or the end of the walk.
        let Some((group, cursor)) = open.last_mut() else { break };
        let member = *cursor;
        *cursor = cursor.saturating_add(1);
        match member_at(reader, group, member) {
            Some(at) => next = Some(at),
            None => {
                open.pop();
            }
        }
    }
    found
}

/// Member number `member` of the group at `group`, if it has one.
fn member_at(reader: &Reader<'_>, group: &ShapeRef, member: usize) -> Option<ShapeRef> {
    reader.doc().shape(group)?.children.get(member)?;
    let mut path = group.path.clone();
    path.push(u32::try_from(member).ok()?);
    crate::tally::draw::member_ref();
    Some(ShapeRef { owner: group.owner, path })
}

/// The shapes of page `page` that a connector has an end glued to: one pass over the page's `Connect` rows (the row of an end cell, from any shape: a connector is a shape with a
/// glued end), the shape glued to itself left out.
pub(crate) fn glued_to(doc: &Document, page: u32) -> HashSet<u32> {
    doc.page(page)
        .map(|p| {
            p.connects
                .iter()
                .filter(|c| c.to_sheet != c.from_sheet && c.from_cell.as_deref().is_some_and(|cell| END_CELLS.contains(&cell)))
                .map(|c| c.to_sheet)
                .collect()
        })
        .unwrap_or_default()
}

/// Makes shape `target` of page `page` placeable because a connector is glued to it: a two-dimensional shape that reads none of the flags 1, 2 and 4
/// gets a local `ObjType` of the flags it holds (a group's 8 among them) and 1. A shape that holds one of them, a connector or line, a guide and a deleted shape are not written, and nor is
/// one whose `ObjType` a `GUARD` protects. → whether a cell was written. The edit is the caller's: one undo step with the glue.
pub(crate) fn make_placeable(doc: &mut Document, page: u32, target: u32) -> Result<bool, Problem> {
    let Some(at) = doc.find_shape(Owner::Page(page), target) else { return Ok(false) };
    Ok(make_all_placeable(doc, &[at])? > 0)
}

/// [`make_placeable`] for the shapes at `targets` (found already, each once): one read of the document and one batch of writes. → how many cells were written.
pub(crate) fn make_all_placeable(doc: &mut Document, targets: &[ShapeRef]) -> Result<usize, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    {
        let reader = Reader::new(doc);
        for at in targets {
            let sheet = SheetRef::Shape(at.clone());
            let Some(shape) = doc.shape(at) else { continue };
            if shape.del || shape.kind == ShapeType::Guide || reader.is_one_d(&sheet) {
                continue;
            }
            let flags = flags_of(reader.number(&sheet, "ObjType"));
            if obj_kind(flags).undecided {
                let edit = CellEdit::Value(Value::from_text(&(flags | PLACEABLE).to_string()));
                writes.push((sheet, CellWrite { addr: CellAddr::direct("ObjType"), edit, origin: WriteOrigin::Drawing }));
            }
        }
    }
    if writes.is_empty() {
        return Ok(0);
    }
    // A cell a `GUARD` protects is kept (`KeptGuarded`): the glue is made all the same.
    let outcomes = doc.write_batch(writes)?;
    Ok(outcomes.iter().filter(|outcome| **outcome == WriteOutcome::Written).count())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/obstacle/probes.rs"]
pub(crate) mod probes;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/obstacle/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/obstacle/kani_proofs.rs"]
mod kani_proofs;
