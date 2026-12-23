//! One top-level shape of the page.

use diacraft_engine::draw::protect::SizeLocks;

use super::{Ink, Kind};
use crate::edit::geom::{Basis, Handle, P, bounds_of, inside_polygon, near_polyline};

/// One top-level shape of the page.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: u32,
    pub kind: Kind,
    /// The corners of the shape's box after its turn and flips, going round it from the lower left of its own frame.
    pub corners: [P; 4],
    /// The box before the turn: lower left and upper right. The size the status bar shows (a handle drag works in [`Item::basis`]).
    pub frame: (P, P),
    /// Whether the shape is turned or flipped.
    pub turned: bool,
    /// Whether a group the shape is in is turned or flipped: the engine refuses to resize, turn or flip the member of one.
    pub in_turned_group: bool,
    /// Whether a lock keeps the shape from a turn: `LockRotate`, and on a line also `LockWidth`, `LockBegin` or `LockEnd`. The engine leaves it unturned and no rotation
    /// handle is offered for it.
    pub rotate_locked: bool,
    /// The shape's size locks: a sizing handle that they leave nothing to change takes no press.
    pub size_locks: SizeLocks,
    /// Whether the shape's `NoObjHandles` is set: no sizing handle, no rotation handle and no end handle is drawn or takes a press.
    pub no_obj_handles: bool,
    /// Whether the shape's `NoAlignBox` is set: the thin line round a selected shape is not drawn; everything else is as for any shape.
    pub no_align_box: bool,
    /// The pin, on the page: the point a turn is about.
    pub pin: P,
    /// The group the shape is a member of, if it is.
    pub parent: Option<u32>,
    /// What a click on a group picks, resolved for a group (`SelectMode`): 0 the group only (its members are not read at all, and
    /// not those of the groups inside it), 1 the group first and a second click the member, 2 the members first. A shape that is not a group
    /// reads 1. A cell that is absent reads 1 as well (the root style holds 1 in every file; MS-VSDX's own default of 0 would make
    /// every member unselectable).
    pub select_mode: u8,
    /// Whether the shape holds its members where they are: a group whose `DontMoveChildren` is on. A drag that starts on one of its members moves nothing. A shape that
    /// is no group reads `false`.
    pub holds_members: bool,
    /// Whether the members of the shape are snap and glue targets: a group whose `IsSnapTarget` reads 1, a cell nothing holds reading 1. A shape that is no group reads
    /// `true`.
    pub snap_members: bool,
    /// How far it is turned, in degrees counterclockwise.
    pub degrees: f64,
    /// Whether the shape is **a line the Line tool drew, or its kin**: a shape of two dimensions with no members, one open path, and a first `Geometry` section that has no fill
    /// (`NoFill`), as the engine takes a line that an end is glued to a place on ([`Item::takes_places`]). A box, a group and a closed outline are not.
    pub open_line: bool,
    /// The paths of the shape's geometry that its sections show: closed outlines and open lines, as points. A section that is hidden (`NoShow`) is no part of it. Empty for a shape with none.
    /// **A shape that draws a picture has the box it is drawn in as one more closed path** ([`picture_box`](crate::edit::scene::picture_box)), so the picture is met where it shows even when no geometry does.
    pub outline: Vec<Vec<P>>,
    /// For each path of [`Item::outline`], whether the page paints anything of it (the same length). **A path is painted** when its section has a line that is drawn, or a fill that
    /// is: `NoLine` and `NoFill` of the section, and the shape's `LinePattern` and `FillPattern`, as the renderer reads them (`diacraft_geom::SectionFlags::paint`), and the shape itself
    /// is not drawn when its `DisplayMode` is 0. A text box of a group (a rectangle with no line and no fill) has an outline for the pointer to meet and paints nothing.
    pub painted: Vec<bool>,
    /// For each path of [`Item::outline`], what the page puts on it (the same length). [`Ink::colour`] is read for a tile alone (`Scene::build_all`): `false` in any other scene.
    pub inks: Vec<Ink>,
    /// Whether every one of the shape's `Geometry` sections is hidden (`NoShow`), and the shape is not a group, shows no text and draws no picture: nothing of it is seen, and a click passes over it
    /// (a hit test ignores hidden geometry). A hidden marker of a group's member is such a shape. A group is picked by its box whatever its own geometry says, and **a shape that
    /// shows text is picked in its frame, the text block, as a shape with no geometry is**: its text is there to be clicked.
    pub hidden: bool,
    /// The text blocks of the shape on the page, in inches, each as its four corners in the order of the block's own frame (`text_block_in_frame`): the shape's own when it shows text, and for
    /// a group those of its members at every depth that show text, whether the members are read as items or not (a group set to group only is met at its labels too). At most
    /// [`MAX_BLOCKS`](crate::edit::scene::MAX_BLOCKS). **A click in a text block meets the shape wherever the block lies** (`Item::hit_text`): a label that sits under its shape is not part of the geometry.
    pub text_blocks: Vec<[P; 4]>,
    /// For a connector: where it begins and ends.
    pub ends: Option<(P, P)>,
    /// For a connector: the (shape, connection point) each end is glued to, begin first.
    pub glue: [Option<(u32, u32)>; 2],
    /// The smallest box that holds the corners and the outline.
    pub bounds: (P, P),
}

impl Item {
    /// Whether an end is glued to **a place on the path** of this shape, and not to the whole of it: a connector, or a line the Line tool drew ([`Item::open_line`]).
    pub fn takes_places(&self) -> bool {
        self.kind == Kind::Connector || self.open_line
    }

    /// The paths of the outline that the page paints something of, as the renderer reads the sections ([`Item::painted`]): what a picture of the shape is drawn from. A shape that
    /// paints nothing (a text box with no line and no fill) has none, and a picture that wants something to show draws its box.
    pub(crate) fn painted_paths(&self) -> impl Iterator<Item = &Vec<P>> {
        self.outline.iter().zip(&self.painted).filter(|(_, painted)| **painted).map(|(path, _)| path)
    }

    /// `Item::painted_paths`, each with what the page puts on it ([`Item::inks`]).
    pub(crate) fn inked_paths(&self) -> impl Iterator<Item = (&Vec<P>, Ink)> {
        let all = self.outline.iter().zip(&self.painted).enumerate();
        all.filter(|(_, (_, painted))| **painted).map(|(at, (path, _))| (path, self.inks.get(at).copied().unwrap_or(Ink::LINE)))
    }

    /// The smallest box that holds the paths the page paints (`Item::painted_paths`), or `None` when it paints none.
    pub(crate) fn painted_bounds(&self) -> Option<(P, P)> {
        bounds_of(self.painted_paths().flatten())
    }

    /// Whether `p` is on the shape, with `tol` inches of reach round a line. A shape is hit inside its outline (or its box, when it has none
    /// that encloses anything); a connector only along its path. **A shape whose geometry is all hidden is never hit** ([`Item::hidden`]).
    pub fn hit(&self, p: P, tol: f64) -> bool {
        crate::test_support::edit::hit_asked();
        if self.hidden {
            return false;
        }
        let (lo, hi) = self.bounds;
        if p.0 < lo.0 - tol || p.0 > hi.0 + tol || p.1 < lo.1 - tol || p.1 > hi.1 + tol {
            return false;
        }
        if self.kind == Kind::Connector {
            return self.outline.iter().any(|line| near_polyline(line, false, p, tol));
        }
        let areas: Vec<&Vec<P>> = self.outline.iter().filter(|path| path.len() >= 3).collect();
        if areas.is_empty() && self.outline.iter().any(|line| line.len() >= 2) {
            // Only lines: a line shape is hit along its lines.
            return self.outline.iter().any(|line| near_polyline(line, false, p, tol));
        }
        if areas.is_empty() {
            return inside_polygon(&self.corners, p) || near_polyline(&self.corners, true, p, tol);
        }
        areas.iter().any(|path| inside_polygon(path, p) || near_polyline(path, true, p, tol))
    }

    /// Whether `p` is in a text block of the shape (or, for a group, of a member), with `tol` inches of reach round its edge. **A text block is met wherever it lies**: the name under a BPMN
    /// event or a network device is outside the shape's frame, and a click on it is a click on the shape. [`Scene::hit`](crate::edit::scene::Scene::hit) asks this only where no shape's geometry is at the point.
    pub(crate) fn hit_text(&self, p: P, tol: f64) -> bool {
        self.text_blocks.iter().any(|block| inside_polygon(block, p) || near_polyline(block, true, p, tol))
    }

    /// Whether `p` meets the shape by its geometry ([`Item::hit`]) or by its text (`Item::hit_text`): what a press on one shape that is already known asks.
    pub fn meets(&self, p: P, tol: f64) -> bool {
        self.hit(p, tol) || self.hit_text(p, tol)
    }

    /// The middle of the shape's box.
    pub fn centre(&self) -> P {
        ((self.bounds.0.0 + self.bounds.1.0) / 2.0, (self.bounds.0.1 + self.bounds.1.1) / 2.0)
    }

    /// Whether a drag of the shape moves anything: a connector with both ends glued stays with its shapes.
    pub(crate) fn moves_by_itself(&self) -> bool {
        self.kind != Kind::Connector || self.glue.iter().any(Option::is_none)
    }

    /// The shape's own frame on the page, which the handles and a drag of one work in. `None` for a box with no area.
    pub fn basis(&self) -> Option<Basis> {
        Basis::of_corners(&self.corners)
    }

    /// Whether the eight handles work: a 2-D shape or a group that is not in a turned or flipped group. A turned or flipped shape has them,
    /// and so has a group, which is sized as one shape and whose members follow it.
    pub fn resizable(&self) -> bool {
        matches!(self.kind, Kind::Shape | Kind::Group) && !self.in_turned_group
    }

    /// Whether the rotation handle is shown and takes a press: a 2-D shape or a group that is not in a turned or flipped group and is not locked against turning.
    /// The Size & Position pane's Angle goes by [`Item::resizable`]: a locked shape's turn there is the engine's to refuse, in its words.
    pub fn rotatable(&self) -> bool {
        self.resizable() && !self.rotate_locked && !self.no_obj_handles
    }

    /// Whether the sizing handle takes a press: not one the size locks leave nothing to change (`SizeLocks::bars_handle`).
    pub(crate) fn takes_handle(&self, handle: Handle) -> bool {
        let (x, y) = handle.edges();
        !self.no_obj_handles && !self.size_locks.bars_handle(x != 0, y != 0)
    }
}
