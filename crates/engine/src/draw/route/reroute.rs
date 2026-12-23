//! Which connectors are routed again after an edit, and which keep their route (`docs/commands/connectors.md` "When a
//! connector is routed again").
//!
//! A connector is routed again when the command moved an end of it and one end is glued, or when DiaCraft made it and the command is
//! about it; a drawn line is not. `DynamicsOff`, a `ConFixedCode` of 1, 2 or 3 ([`Reroute`]), a locked layer
//! and a file's centre-to-centre style (`style.rs`) fix a route, which then follows its ends square
//! ([`crate::draw::hand::follow_ends`]); a forced call (`settle_forced`) routes whatever holds. A crossing test and a follow are tries, counted with
//! the routings against [`crate::draw::MAX_REROUTED`] and [`crate::draw::MAX_ROUTED_PER_EDIT`], each reading at most [`MAX_CROSSING_ROWS`] rows (a
//! longer route is held not to cross). The glue of every connector tried is one pass over the `Connect` rows ([`EndIndex`]), and the points of a
//! glued shape are read once for the call, within [`MAX_CROSSING_POINT_ROWS`].

mod end_index;

pub use end_index::MAX_CROSSING_ROWS;

pub(crate) use end_index::MAX_CROSSING_POINT_ROWS;
pub(in crate::draw) use end_index::SAME_ROUTE;
pub(crate) use end_index::{EndIndex, Fate};

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_doc::{CellAddr, CellEdit, Document, SectionKey, ShapeRef, SheetRef, Value};

use crate::draw::Problem;
use crate::draw::connector_split::is_connector;
use crate::draw::pen::oned::keeps_its_path;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan::{Located, find_named, scan};
use crate::draw::style::{PathStyle, path_style};

/// How far an end may differ between two documents and still be where it was.
const SAME_PLACE: f64 = 1.0e-9;
/// The room the numbers of a hop's rows have, as they are written.
const HOP_ROOM: f64 = 1.0e-6;

/// The most `Geometry` sections of a sheet and of what it inherits that are listed to say whether it draws one path ([`is_wire`]).
const MAX_PATHS: usize = 64;

/// The cells of the two ends of a connector.
const END_CELLS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// When a connector may take a new path: what the Connector tab's Reroute list sets, in `ConFixedCode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reroute {
    /// 0: whenever the application sees a need; the dynamic connector's default.
    Freely,
    /// 1: when a leg would pass through a shape it is glued to, or a placeable shape comes to cross it.
    AsNeeded,
    /// 2: not at all, even when a leg passes through a shape it is glued to.
    Never,
    /// 3: only when a leg would pass through a shape it is glued to. A path changed by hand gives a connector this value.
    OnCrossover,
}

/// A connector [`connectors_to_route`] hands on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ToRoute {
    pub id: u32,
    /// A fixed route set to reroute as needed or on crossover: it is routed again only if a leg of it crosses a shape the connector is glued to
    /// ([`EndIndex::crosses`]), and then it keeps its setting.
    pub check: bool,
    /// A fixed route of a connector with a glued end **whose ends moved**: where the connector was in the document the command found. It is followed square, its interior corners
    /// where they were on the page ([`EndIndex::fate`]), and it is a try, as the crossing test is. A route whose ends did not move is no try.
    pub was: Option<ShapeRef>,
}

/// The drawing and page [`connectors_to_route`] reads, the shapes changed and everything inside them, and the shapes `settle` looked up.
pub(crate) struct RouteRequest<'a> {
    pub(crate) doc: &'a Document,
    pub(crate) before: &'a Document,
    pub(crate) page: u32,
    pub(crate) reach: &'a BTreeSet<u32>,
    pub(crate) located: &'a mut Located,
}

impl Reroute {
    /// The four, in the order of their codes.
    pub(crate) const ALL: [Reroute; 4] = [Reroute::Freely, Reroute::AsNeeded, Reroute::Never, Reroute::OnCrossover];

    /// The `ConFixedCode` that says it.
    pub(crate) const fn code(self) -> u8 {
        match self {
            Reroute::Freely => 0,
            Reroute::AsNeeded => 1,
            Reroute::Never => 2,
            Reroute::OnCrossover => 3,
        }
    }

    /// The word a command takes for it.
    pub const fn word(self) -> &'static str {
        match self {
            Reroute::Freely => "freely",
            Reroute::AsNeeded => "as_needed",
            Reroute::Never => "never",
            Reroute::OnCrossover => "on_crossover",
        }
    }

    /// The setting a word names (`freely`, `as_needed`, `never` or `on_crossover`, in any case, with `-` or a space for `_`).
    pub(crate) fn from_word(word: &str) -> Option<Reroute> {
        let word = word.trim().to_ascii_lowercase().replace(['-', ' '], "_");
        Reroute::ALL.into_iter().find(|r| r.word() == word)
    }

    /// The setting a `ConFixedCode` says: 1, 2 and 3 are theirs, and every other number (0, the 4, 5 and 6 that files hold for whole-shape glue, anything else, a
    /// number that is not one) reads as 0.
    pub(crate) fn from_code(code: f64) -> Reroute {
        if !code.is_finite() {
            Reroute::Freely
        } else if (code - 1.0).abs() < 0.5 {
            Reroute::AsNeeded
        } else if (code - 2.0).abs() < 0.5 {
            Reroute::Never
        } else if (code - 3.0).abs() < 0.5 {
            Reroute::OnCrossover
        } else {
            Reroute::Freely
        }
    }
}

/// Whether the page's `DynamicsOff` is set.
pub(crate) fn dynamics_off(reader: &Reader<'_>, page: u32) -> bool {
    reader.number(&SheetRef::Page(page), "DynamicsOff") != 0.0
}

/// The reroute setting of connector `id` on a page. `None` for a page or a shape that is not there and for a shape that is not a connector.
pub fn connector_reroute(doc: &Document, page: u32, id: u32) -> Option<Reroute> {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(reader.find(page, id)?);
    reader.is_one_d(&sheet).then(|| setting(&reader, &sheet))
}

/// The reroute setting the connectors among the shapes `ids` of page `page` agree on. `None` when they differ, when none of them is a connector and for a page that is not
/// there. The shapes are found in one walk of the page, and reading stops at the first connector that differs.
pub fn agreed_reroute(doc: &Document, page: u32, ids: &[u32]) -> Option<Reroute> {
    let found = find_named(doc, page, &ids.iter().copied().collect()).ok()?;
    let reader = Reader::new(doc);
    let mut settings = ids.iter().filter_map(|id| {
        let sheet = SheetRef::Shape(found.get(id)?.clone());
        reader.is_one_d(&sheet).then(|| setting(&reader, &sheet))
    });
    let first = settings.next()?;
    settings.all(|other| other.word() == first.word()).then_some(first)
}

/// The setting of a connector's own `ConFixedCode`.
fn setting(reader: &Reader<'_>, sheet: &SheetRef) -> Reroute {
    Reroute::from_code(reader.number(sheet, "ConFixedCode"))
}

/// Sets the reroute setting of connectors `ids` to `mode`, written locally (so that a master's value is overridden) as one edit, and routes nothing (the path stays until a
/// change of the glued shapes asks for another). A connector that has the setting already (a 4, 5 or 6 reads as freely) is not written. → how many
/// connectors changed. A shape that is not a connector is an error and nothing changes.
pub(crate) fn set_reroute(doc: &mut Document, page: u32, ids: &[u32], mode: Reroute) -> Result<usize, Problem> {
    let (_, found) = crate::draw::scan::named(doc, page, ids)?;
    let mut writes = Vec::new();
    {
        let reader = Reader::new(doc);
        for (id, at) in &found {
            let sheet = SheetRef::Shape(at.clone());
            if !reader.is_one_d(&sheet) {
                return Err(Problem::bad(format!("shape {id} is not a connector")));
            }
            if setting(&reader, &sheet) != mode {
                let code = Value::from_text(&mode.code().to_string());
                writes.push((sheet, CellAddr::direct("ConFixedCode"), CellEdit::Value(code)));
            }
        }
    }
    let changed = writes.len();
    crate::draw::write_cells(doc, writes)?;
    Ok(changed)
}

/// Whether the connector's own `ConFixedCode` keeps the route it has (1, 2 and 3: see the module documentation).
pub(crate) fn con_fixed(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    setting(reader, sheet) != Reroute::Freely
}

pub(crate) fn note_connect_read() {
    crate::tally::draw::route_connect_row_read();
}

/// Whether the connector of a file keeps the route it has (centre to centre).
pub(crate) fn not_routable(reader: &Reader<'_>, page: u32, sheet: &SheetRef) -> bool {
    path_style(reader, page, sheet) == PathStyle::CentreToCentre
}

/// Whether the 1-D shape at `at` is one a move or a command on the page routes: a connector ([`is_connector`]), or a path of straight pieces that
/// is no drawn line and no figure that keeps a reroute off it, as a file's glued line is. Any other line follows its glued ends by its own formulas, and
/// keeps its rows.
pub(crate) fn is_wire(reader: &Reader<'_>, page: u32, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    is_connector(reader, &sheet) || (!keeps_its_path(reader, at) && !not_routable(reader, page, &sheet) && draws_straight_pieces(reader, &sheet))
}

/// Whether the sheet draws at most one path, and one of straight pieces (a sheet with no path draws the line from its begin to its end). The hop of a line jump is a straight piece: the router
/// draws it on the legs of a line it routed, and the line is the same line with it.
fn draws_straight_pieces(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    let resolver = reader.resolver();
    let straight = |key: &SectionKey| {
        // The two points the pen passed last: a hop goes on along the leg it is on.
        let (mut before, mut pen) = (None, None);
        resolver.effective_rows(sheet, key).unwrap_or_default().iter().all(|row| {
            let cells = reader.worked().row(sheet, key, row);
            let to = cells.number("X").zip(cells.number("Y"));
            let plain = match row.row_type.as_deref() {
                Some("MoveTo" | "LineTo" | "RelMoveTo" | "RelLineTo" | "PolylineTo") => true,
                Some("ArcTo") => matches!((before, pen, to, cells.number("A")), (Some(a), Some(b), Some(c), Some(bow)) if is_hop(a, b, c, bow)),
                _ => false,
            };
            (before, pen) = (pen, to);
            plain
        })
    };
    match resolver.effective_sections_within(sheet, "Geometry", MAX_PATHS) {
        None => true,
        Some(Ok(sections)) => sections.len() <= 1 && sections.iter().all(straight),
        Some(Err(_)) => false,
    }
}

/// Whether the arc from `b` to `c` with the bow `bow` is the hop of a line jump on the leg that came from `a`: half a circle on a chord that goes on along the leg.
fn is_hop(a: P, b: P, c: P, bow: f64) -> bool {
    let (leg, chord) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
    (bow.abs() - chord.0.hypot(chord.1) / 2.0).abs() <= HOP_ROOM
        && (leg.0 * chord.1 - leg.1 * chord.0).abs() <= HOP_ROOM * leg.0.hypot(leg.1).max(1.0)
}

/// Whether a command moved an end of connector `id`: its end cells differ between `old` (the document as the command found it, whose shapes are where
/// `old_paths` says) and now, or it was not there before.
fn ends_moved(reader: &Reader<'_>, sheet: &SheetRef, old: &Reader<'_>, old_paths: &HashMap<u32, ShapeRef>, id: u32) -> bool {
    let Some(old_at) = old_paths.get(&id) else { return true };
    let old_sheet = SheetRef::Shape(old_at.clone());
    END_CELLS.iter().any(|name| (reader.number(sheet, name) - old.number(&old_sheet, name)).abs() > SAME_PLACE)
}

/// The connectors that have a `Connect` row on one of their end cells: the ones with a glued end.
fn glued_connectors(doc: &Document, page: u32) -> BTreeSet<u32> {
    doc.page(page)
        .map(|p| p.connects.iter().filter(|c| c.from_cell.as_deref().is_some_and(|name| END_CELLS.contains(&name))).map(|c| c.from_sheet).collect())
        .unwrap_or_default()
}

/// The connectors `ids` of `page` as ones to follow from where each was to the ends it has now (`settle::follow_imported`): a drawing whose shapes are where they were. One on a locked
/// layer keeps the route it has, as [`connectors_to_route`] leaves it.
pub(crate) fn to_follow(doc: &Document, page: u32, ids: &[u32], located: &Located) -> Result<Vec<ToRoute>, Problem> {
    let reader = Reader::new(doc);
    let mut locks = crate::draw::layers::Locks::default();
    let mut out = Vec::new();
    for id in ids {
        let Some(at) = located.get(id) else { continue };
        if let Some(shape) = doc.shape(at)
            && locks.of(reader.worked(), page, shape, || SheetRef::Shape(at.clone()))?.is_some()
        {
            continue;
        }
        out.push(ToRoute { id: *id, check: false, was: Some(at.clone()) });
    }
    Ok(out)
}

/// The connectors to route again after a command, and those to route again if their route crosses a shape they are glued to, in the order of their `ID`s. `reach`
/// is the shapes the command changed and everything inside them; `touched` and `extra` are the shapes it wrote and the connectors it is about (see
/// [`crate::draw::settle()`]), and `located` the shapes `settle` looked up. `before` is the document as the command found it. A candidate not looked up yet is in one more
/// walk of the page (`Located::find`), and the connectors of a file whose old ends are to be compared in one walk of the page before, only when there is one: not
/// one search each, as a guide that carries a thousand shapes makes a thousand subjects. The crossing tests are not made here: they are tries, made within the
/// routing's limit.
pub(crate) fn connectors_to_route(request: RouteRequest<'_>, touched: &[u32], extra: &[u32], forced: &[u32]) -> Result<Vec<ToRoute>, Problem> {
    let RouteRequest { doc, before, page, reach, located } = request;
    let Some(p) = doc.page(page) else { return Ok(Vec::new()) };
    let subjects: BTreeSet<u32> = touched.iter().chain(extra).chain(forced).copied().collect();
    let forced: BTreeSet<u32> = forced.iter().copied().collect();
    // A connector follows a shape it is glued to that the command changed, and a connector inside a shape the command changed (a group that is
    // turned or flipped: its frame changes, and an end glued to a shape outside it is somewhere else in that frame).
    let followers: BTreeSet<u32> =
        p.connects.iter().filter(|c| reach.contains(&c.to_sheet) || reach.contains(&c.from_sheet)).map(|c| c.from_sheet).collect();
    let candidates: BTreeSet<u32> = subjects.union(&followers).copied().collect();
    located.find(doc, page, candidates.iter().copied())?;
    let path_of = |id: &u32| located.get(id).cloned();
    let reader = Reader::new(doc);
    let glued = glued_connectors(doc, page);
    let off = dynamics_off(&reader, page);
    // Routed for what they are; a connector of a file that is glued and may be routed, if one of its ends moved (`compared`).
    let mut routed: Vec<u32> = Vec::new();
    let mut compared: Vec<(u32, SheetRef)> = Vec::new();
    // The fixed routes of connectors with a glued end: tested for a leg through a shape they are glued to if set to reroute as needed or on crossover (and then they keep the
    // setting that said so), and followed square when their ends moved.
    let mut fixed: Vec<(u32, bool)> = Vec::new();
    // The locked layers of the page, read once, and each connector judged by its own list.
    let mut locks = crate::draw::layers::Locks::default();
    for id in &candidates {
        let Some(at) = path_of(id) else { continue };
        // **A connector on a locked layer keeps the route it has** (a shape on a locked layer is not moved or edited, and its route is rows of
        // its own): its glued ends follow the shapes they are glued to by their formulas, as a fixed route's do, and nothing asks it to be routed, not even a command about it
        // (the registry refuses a command that names it, `cmd/shape/locked.rs`).
        if let Some(shape) = doc.shape(&at)
            && locks.of(reader.worked(), page, shape, || SheetRef::Shape(at.clone()))?.is_some()
        {
            continue;
        }
        let sheet = SheetRef::Shape(at.clone());
        if !reader.is_one_d(&sheet) {
            continue;
        }
        if forced.contains(id) {
            routed.push(*id);
            continue;
        }
        // **A drawn line is not routed**, glued or not: its path follows its ends by its own formulas.
        if keeps_its_path(&reader, &at) {
            continue;
        }
        let subject = subjects.contains(id);
        // While the page's dynamics are off a connector follows its shape and nothing more; one the command is about is routed.
        if off && !subject {
            continue;
        }
        let ours = reader.is_routed(&sheet);
        // A fixed route is not made again, but a connector of ours that the command is about (a new one) has to have a route at all, and one set to reroute as needed
        // or on crossover has a new route when a leg of the one it has would pass through a shape it is glued to: it is tested. The route it keeps follows
        // its ends square, but for a connector of a file that is centre to centre, which keeps the rows it has.
        if con_fixed(&reader, &sheet) {
            if ours && subject {
                routed.push(*id);
            } else if glued.contains(id) {
                let check = matches!(setting(&reader, &sheet), Reroute::AsNeeded | Reroute::OnCrossover);
                if check || !not_routable(&reader, page, &sheet) {
                    fixed.push((*id, check));
                }
            }
            continue;
        }
        if ours {
            routed.push(*id);
        } else if glued.contains(id) && !not_routable(&reader, page, &sheet) && is_wire(&reader, page, &at) {
            compared.push((*id, sheet));
        }
    }
    let mut out: Vec<ToRoute> = routed.into_iter().map(|id| ToRoute { id, check: false, was: None }).collect();
    if !compared.is_empty() || !fixed.is_empty() {
        // The page as the command found it: a page the command added has none of them. Where each connector was is found in one walk, for the connectors of a file whose ends
        // are compared and for the fixed routes alike.
        let wanted: HashSet<u32> = compared.iter().map(|(id, _)| *id).chain(fixed.iter().map(|(id, _)| *id)).collect();
        let old_paths = if before.page(page).is_some() { scan(before, page, &wanted)?.found } else { HashMap::new() };
        let old = Reader::new(before);
        out.extend(compared.into_iter().filter(|(id, sheet)| ends_moved(&reader, sheet, &old, &old_paths, *id)).map(|(id, _)| ToRoute {
            id,
            check: false,
            was: None,
        }));
        // A fixed route is followed square when an end moved, and only then is it a try; one set to reroute as needed or on crossover is tested whether or not an end moved.
        for (id, check) in fixed {
            let Some(at) = path_of(&id) else { continue };
            let moved = old_paths.get(&id).filter(|_| ends_moved(&reader, &SheetRef::Shape(at), &old, &old_paths, id)).cloned();
            if check || moved.is_some() {
                out.push(ToRoute { id, check, was: moved });
            }
        }
    }
    out.sort_unstable_by_key(|next| next.id);
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/reroute/tests.rs"]
mod tests;
