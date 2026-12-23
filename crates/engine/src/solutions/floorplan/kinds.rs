//! Which shapes are the floor plan's: an instance of one of DiaCraft's own Building Plan masters, told by the identity of the drawing's master (`BaseID`, else `UniqueID`), as
//! the masters' declared menus are. A file's own master of the same name is no wall of ours: its cells are its own, and nothing here rewrites them.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Owner, Shape, ShapeRef};

use crate::stencil::{builtin_stencil, stencil_of_guid};

/// The straight walls drawn as a band: the masters whose drawing is the two sides and two ends of their box.
pub(crate) const WALLS: [&str; 4] =
    ["walls-shell-structure.wall", "walls-shell-structure.exterior-wall", "walls-doors-windows.wall", "crime-scene-indoor.wall"];

/// The doors, windows and openings.
pub(crate) const OPENINGS: [&str; 25] = [
    "walls-shell-structure.door",
    "walls-shell-structure.double",
    "walls-shell-structure.bi-fold",
    "walls-shell-structure.by-pass",
    "walls-shell-structure.double-bi-fold",
    "walls-shell-structure.double-hung",
    "walls-shell-structure.double-pocket",
    "walls-shell-structure.opposing",
    "walls-shell-structure.overhead-door",
    "walls-shell-structure.pocket",
    "walls-shell-structure.revolving",
    "walls-shell-structure.sliding-glass",
    "walls-shell-structure.uneven",
    "walls-shell-structure.casement",
    "walls-shell-structure.garden-window",
    "walls-shell-structure.glider-window",
    "walls-shell-structure.opening",
    "walls-shell-structure.window",
    "walls-doors-windows.door",
    "walls-doors-windows.double-door",
    "walls-doors-windows.opening",
    "walls-doors-windows.window",
    "crime-scene-indoor.door",
    "crime-scene-indoor.double-door",
    "crime-scene-indoor.window",
];

/// The wall fixtures of Electrical and Telecom.
pub(crate) const FIXTURES: [&str; 10] = [
    "electrical-telecom.switches",
    "electrical-telecom.socket-outlet",
    "electrical-telecom.dimmer-switch",
    "electrical-telecom.pull-cord-switch",
    "electrical-telecom.wall-light",
    "electrical-telecom.stereo-outlet",
    "electrical-telecom.telephone-outlet",
    "electrical-telecom.television-outlet",
    "electrical-telecom.service-panels",
    "electrical-telecom.thermostat",
];

/// The spaces whose menu holds Auto Size, Union, Subtract and Intersect.
pub(crate) const SPACES: [&str; 5] = [
    "space-plan-resources.space",
    "walls-doors-windows.space",
    "walls-shell-structure.space",
    "walls-shell-structure.l-space",
    "walls-shell-structure.t-space",
];

/// The slabs.
pub(crate) const SLABS: [&str; 1] = ["walls-shell-structure.slab"];

/// The Controller dimensions, which Add a Dimension drops.
pub(crate) const DIMENSIONS: [&str; 2] = ["walls-shell-structure.controller-dimension", "walls-doors-windows.controller-dimension"];

/// The stencils that hold the masters above: a drawing master of any other stencil is passed over at once.
const STENCILS: [&str; 5] = ["walls-shell-structure", "walls-doors-windows", "electrical-telecom", "space-plan-resources", "crime-scene-indoor"];

/// The cells of a shape that the walls, their outlines and the dimensions are worked out from.
const READ: [&str; 13] = ["PinX", "PinY", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY", "Width", "Height", "BeginX", "BeginY", "EndX", "EndY"];

/// What a floor-plan shape is to the behaviours of this module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A straight wall drawn as a band.
    Wall,
    /// A door, a window or an opening: it sits in a wall and opens it.
    Opening,
    /// A switch, an outlet or another wall fixture: it sits against a wall.
    Fixture,
    /// A space.
    Space,
    /// A slab.
    Slab,
    /// A Controller dimension.
    Dimension,
}

impl Kind {
    /// Whether a change of a shape of this kind changes how a wall is drawn.
    pub(crate) fn touches_walls(self) -> bool {
        matches!(self, Kind::Wall | Kind::Opening | Kind::Fixture | Kind::Dimension)
    }

    /// Whether the shape is held by a wall's cells when it is in one.
    pub(crate) fn is_hosted(self) -> bool {
        matches!(self, Kind::Opening | Kind::Fixture | Kind::Dimension)
    }
}

/// The kind of a built-in master's id, if it is one of the lists above.
fn kind_of_id(id: &str) -> Option<Kind> {
    let lists: [(&[&str], Kind); 6] = [
        (&WALLS, Kind::Wall),
        (&OPENINGS, Kind::Opening),
        (&FIXTURES, Kind::Fixture),
        (&SPACES, Kind::Space),
        (&SLABS, Kind::Slab),
        (&DIMENSIONS, Kind::Dimension),
    ];
    lists.into_iter().find(|(ids, _)| ids.contains(&id)).map(|(_, kind)| kind)
}

/// The kind of the document's master `master`, if it is one of ours: its identity names one of the floor plan's stencils (the catalogue's table of identities, made once), and
/// that stencil's master of that identity is in a list above. No master is looked up by id or name, and no other stencil is walked.
fn master_kind(master: &diacraft_doc::Master) -> Option<Kind> {
    let guid = master.raw.get("BaseID").or(master.unique_id.as_deref())?;
    let stencil = stencil_of_guid(guid).filter(|id| STENCILS.contains(id))?;
    let guid = guid.trim();
    let spec = builtin_stencil(stencil)?.masters().iter().find(|spec| spec.identities().iter().any(|own| own.eq_ignore_ascii_case(guid)))?;
    kind_of_id(spec.id)
}

/// The document's masters that are floor-plan masters of ours, by their `ID`, with their kinds: empty for a drawing with none.
pub(crate) fn masters_of(doc: &Document) -> HashMap<u32, Kind> {
    doc.masters.iter().filter_map(|m| master_kind(m).map(|kind| (m.id, kind))).collect()
}

/// The kind of a shape, by its own master (a member of a group master's instance has none).
pub(crate) fn kind_of(shape: &Shape, masters: &HashMap<u32, Kind>) -> Option<Kind> {
    shape.master.and_then(|m| masters.get(&m)).copied()
}

/// The kind of the shape `id` on the top level of `page`, if it is a floor-plan shape of ours.
pub(crate) fn kind_on_page(doc: &Document, page: u32, id: u32) -> Option<Kind> {
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id)?;
    if at.path.len() != 1 {
        return None;
    }
    let shape = doc.shape(&at)?;
    let master = doc.master(shape.master?)?;
    master_kind(master)
}

/// The floor-plan shapes on the top level of a page, with their places and kinds, in the page's order.
pub(crate) fn on_page<'a>(doc: &'a Document, page: u32, masters: &HashMap<u32, Kind>) -> Vec<(ShapeRef, &'a Arc<Shape>, Kind)> {
    let Some(p) = doc.page(page) else { return Vec::new() };
    p.shapes
        .iter()
        .enumerate()
        .filter_map(|(index, shape)| {
            let at = ShapeRef::top(Owner::Page(page), u32::try_from(index).ok()?);
            kind_of(shape, masters).map(|kind| (at, shape, kind))
        })
        .collect()
}

/// Whether an edit changed, added or took away on `page` a shape whose change changes how a wall is drawn (a wall, or a shape a wall may hold). Shapes the edit did not write are
/// the same allocation in both drawings, so this costs a walk of the page's top level. A shape whose text, data or colour alone changed is drawn as it was.
pub(crate) fn page_changed(after: &Document, before: &Document, page: u32, masters: &HashMap<u32, Kind>) -> bool {
    let Some(now) = after.page(page) else { return false };
    let Some(was) = before.page(page) else { return on_page(after, page, masters).iter().any(|(_, _, kind)| kind.touches_walls()) };
    if now.shapes.is_same_list_as(&was.shapes) {
        return false;
    }
    let (now, was) = (held(&now.shapes, masters), held(&was.shapes, masters));
    now.len() != was.len() || now.iter().any(|(id, shape)| was.get(id).is_none_or(|old| !Arc::ptr_eq(old, shape) && redrawn(old, shape, masters)))
}

/// Whether two states of a shape differ in what the walls' outlines, the dimensions and the holds are worked out from: the cells of its place, its size
/// and its turn, and for a wall its `Geometry`, which the outline is written in.
fn redrawn(was: &Shape, now: &Shape, masters: &HashMap<u32, Kind>) -> bool {
    let outline = |shape: &Shape| shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect::<Vec<_>>();
    was.master != now.master
        || READ.iter().any(|cell| was.sheet.cell(cell) != now.sheet.cell(cell))
        || kind_of(now, masters) == Some(Kind::Wall) && outline(was) != outline(now)
}

/// The shapes of a list whose change changes how a wall is drawn, by their `ID`s.
fn held<'a>(list: &'a diacraft_doc::ShapeList, masters: &HashMap<u32, Kind>) -> HashMap<u32, &'a Arc<Shape>> {
    list.iter().filter(|s| kind_of(s, masters).is_some_and(Kind::touches_walls)).map(|s| (s.id, s)).collect()
}
