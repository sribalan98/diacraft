//! What a scene keeps for the one built after it.
//!
//! The scene is built again after every change of the drawing, and nearly all the cells a build reads are the ones the build before read (a
//! page of 400 crops holds 5,000 shapes). **A top-level shape and everything below it is read once for as long as it is the very shape the
//! document holds**: the document shares what an edit did not write (`SharedVec`, `Arc<Shape>`), so a shape whose `Arc` is the one the last
//! build read has the cells it had, and so have its members; a shape an edit wrote is another `Arc`, and is read again. A read also depends on
//! the masters, the styles and the page's unit ([`Stamp`]). **A shape that asked for a cell that holds a formula and no saved value is never
//! kept**, since what such a cell gives depends on any cell of the document (`Worked`). Four numbers shared by the whole page run down as it
//! is read ([`Room`]): a copy takes from them what the read took, and is made only where the room left does not change what the read gives
//! ([`Carry::find`]).

mod room;

pub(super) use room::Room;

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use diacraft_engine::doc::{Master, Shape, SharedVec, Style};

use super::{Item, Reading};

/// What reading one top-level shape and its members took of the [`Room`].
#[derive(Clone, Copy, Debug)]
struct Spent {
    members: usize,
    vertices: usize,
    bytes: usize,
    visits: usize,
}

/// One top-level shape of a page as the scene read it: the shape, the room it was read at and what it took, and where its item and its members are in the scene.
#[derive(Clone, Debug)]
pub(super) struct Span {
    /// The shape itself, kept so that its address is its alone while the scene lives.
    shape: Arc<Shape>,
    start: Room,
    spent: Spent,
    /// Whether no limit of the page bound the read (`Room::is_ample` at its end).
    ample: bool,
    /// The place of its item among the scene's `items`; `None` for a shape that gave none.
    pub(super) item: Option<usize>,
    /// The places of its members among the scene's `members`.
    pub(super) members: Range<usize>,
}

/// What a scene's read of a page depends on besides the shapes: the page and its unit, whether every group's members were read, and the lists of masters and styles that the cells are
/// inherited through.
pub(super) struct Stamp {
    pub(super) page: u32,
    pub(super) per_inch: f64,
    pub(super) all_members: bool,
    pub(super) masters: SharedVec<Arc<Master>>,
    pub(super) styles: SharedVec<Arc<Style>>,
}

/// The shapes of one scene, as it read them, for the scene built after it.
pub(super) struct Carry {
    stamp: Stamp,
    spans: Vec<Span>,
    by_shape: HashMap<*const Shape, usize>,
}

impl Carry {
    /// A carry for the shapes read under `stamp`, none yet.
    pub(super) fn new(stamp: Stamp) -> Carry {
        Carry { stamp, spans: Vec::new(), by_shape: HashMap::new() }
    }

    /// Whether what this carry's shapes were read under is what `stamp` is: the same page and unit, the same masters and styles (the very lists), and members read the same way.
    pub(super) fn fits(&self, stamp: &Stamp) -> bool {
        let (had, now) = (&self.stamp, stamp);
        had.page == now.page
            && had.per_inch.to_bits() == now.per_inch.to_bits()
            && had.all_members == now.all_members
            && had.masters.is_same_list_as(&now.masters)
            && had.styles.is_same_list_as(&now.styles)
    }

    /// The span that read `shape`, if the shape is the one it read and a read of it now, with `room` left, gives what it gave: the room is the one it was read at, or it is one no limit
    /// binds, as the read's was.
    pub(super) fn find(&self, shape: &Arc<Shape>, room: Room) -> Option<&Span> {
        let span = self.spans.get(*self.by_shape.get(&Arc::as_ptr(shape))?)?;
        (span.start == room || (span.ample && room.spares(&span.spent))).then_some(span)
    }

    /// Notes the read of `shape` that took the room from `start` to `end` and gave the item at `item` and the members at `members`. Only for a read that asked for no cell that holds a
    /// formula and no saved value.
    pub(super) fn note(&mut self, shape: &Arc<Shape>, (start, end): (Room, Room), item: Option<usize>, members: Range<usize>) {
        let span = Span { shape: Arc::clone(shape), start, spent: start.spent_to(end), ample: end.is_ample(), item, members };
        self.by_shape.insert(Arc::as_ptr(shape), self.spans.len());
        self.spans.push(span);
    }

    /// Notes the copy of `span` that was made at `start`, giving the item at `item` and the members at `members`, and takes from `reading` what the read it copies took.
    pub(super) fn note_copy(&mut self, reading: &Reading<'_>, span: &Span, start: Room, item: Option<usize>, members: Range<usize>) {
        reading.spend(&span.spent);
        let copy = Span { start, item, members, ..span.clone() };
        self.by_shape.insert(Arc::as_ptr(&copy.shape), self.spans.len());
        self.spans.push(copy);
    }
}

impl Reading<'_> {
    /// Takes from what the page shares what a read that is copied took when it was made, so that the shapes after it read as they did.
    fn spend(&self, spent: &Spent) {
        let take = |cell: &std::cell::Cell<usize>, by: usize| cell.set(cell.get().saturating_sub(by));
        take(&self.polylines.vertices, spent.vertices);
        take(&self.polylines.bytes, spent.bytes);
        take(&self.visits, spent.visits);
    }
}

/// A copy of an item of the scene before, as a read would have given it: the glue of a connector is the page's `Connect` rows, which the build reads again.
pub(super) fn copy_of(item: &Item) -> Item {
    Item { glue: [None, None], ..item.clone() }
}
