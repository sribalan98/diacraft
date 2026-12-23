//! A call under way: the document, the page's scale and what the call has spent.

use std::collections::HashMap;

use diacraft_calc::row_refs::RowName;
use diacraft_doc::{CellAddr, Document, ShapeRef, ShapeType, SheetRef};
use diacraft_geom::kurbo::{Affine, Point};

use super::edges::{Edge, EdgeKind, MAX_PATH_POINTS, OnEdge, OutlineWork, PointRow, outline_of, point_rows, points_on, smallest_new_gap};
use super::{Loaded, Skip, doubling_adds, fits, layout};
use crate::draw::conn_marker::{self, Marker, NameIndex};
use crate::draw::{Problem, Reader, layers, require_page, scan};

/// The most shapes one call names.
pub const MAX_SHAPES_PER_CALL: usize = crate::draw::MAX_SHAPES_NAMED;

/// The slack a gap is compared with the minimum under, in paper inches: a gap of exactly the minimum, worked out in floating point, is room.
const GAP_SLACK: f64 = 1.0e-9;

/// A call under way: the document, the page's scale and what the call has spent.
pub(super) struct Query<'a> {
    pub(super) doc: &'a Document,
    pub(super) reader: Reader<'a>,
    page: u32,
    pub(super) k: f64,
    pub(super) min_gap: f64,
    pub(super) work: OutlineWork,
    locks: layers::Locks,
}

/// One edge of a shape, as the query tells it. Lengths and places are paper inches on the page.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeInfo {
    /// Its number, from 0.
    pub edge: u32,
    pub kind: EdgeKind,
    /// The `IX` of its `Geometry` section (`Geometry<IX + 1>` is the reference's spelling), if the section has one.
    pub section: Option<u32>,
    /// The first and last row that drew it.
    pub rows: (u32, u32),
    /// How many steps it draws.
    pub steps: usize,
    pub length: f64,
    pub from: (f64, f64),
    pub to: (f64, f64),
    /// At most [`MAX_PATH_POINTS`] places along it at equal lengths; a closed edge's are joined last to first.
    pub path: Vec<(f64, f64)>,
    /// The `IX` of its points, in their order along it.
    pub points: Vec<u32>,
    /// The points a doubling made, each with the generation of the doubling that made it (1 for the first of its edge), in their order along the edge.
    pub added: Vec<(u32, u8)>,
    /// The newest generation among the edge's points: `None` when all are originals, so a halving of the edge is disabled.
    pub newest: Option<u8>,
    /// The smallest gap a doubling would make, in paper inches.
    pub gap: f64,
    /// How many points a doubling would make: 0 when it has no room under the minimum distance.
    pub adds: u32,
}

/// What the query tells of one shape.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeEdges {
    pub id: u32,
    /// Why the shape has no edge to read, in words, or `None`.
    pub refused: Option<String>,
    pub edges: Vec<EdgeInfo>,
    /// The rows on no edge: kept as they are.
    pub other: Vec<u32>,
    /// How many connection points the shape holds in all.
    pub points: usize,
    /// Whether some edge has room under the minimum distance and its doubling fits [`MAX_POINTS_PER_SHAPE`](crate::draw::conn_points::MAX_POINTS_PER_SHAPE).
    pub can_double: bool,
    /// Whether some edge has a point a doubling made, which a halving would take.
    pub can_halve: bool,
    /// Whether the shape has more edges than are listed.
    pub truncated: bool,
}

/// The query's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgesAnswer {
    pub page: u32,
    /// The minimum distance the call was worked out under, in paper inches.
    pub min_gap: f64,
    /// Drawing units to a paper inch on the page.
    pub units_per_inch: f64,
    /// Said once when the page's drawing scale is no scale and was read as 1:1.
    pub scale_note: Option<String>,
    pub shapes: Vec<ShapeEdges>,
    /// What the call spent.
    pub work: OutlineWork,
}

impl<'a> Query<'a> {
    /// A call on page `page` under the minimum distance `min_gap` (paper inches), and the note on the page's scale.
    pub(super) fn start(doc: &'a Document, page: u32, min_gap: f64) -> (Query<'a>, Option<String>) {
        let reader = Reader::new(doc);
        let (k, note) = page_scale(&reader, page);
        (Query { doc, reader, page, k, min_gap, work: OutlineWork::default(), locks: layers::Locks::default() }, note)
    }

    /// The edges of the shape `id` at `at`, or why it has none.
    fn shape(&mut self, id: u32, at: &ShapeRef) -> Result<ShapeEdges, Problem> {
        match self.loaded(id, at)? {
            Ok(loaded) => Ok(self.info(&loaded).unwrap_or_else(|skip| refused(id, skip.words(id)))),
            Err(words) => Ok(refused(id, words)),
        }
    }

    /// The shape read as the call reads it, or the words that say why it cannot be: a shape that is not on the page, a group, a line, a connector, a shape on a locked layer, and
    /// one that went past a cap of its own or that the call has spent its limits on.
    pub(super) fn loaded(&mut self, id: u32, at: &ShapeRef) -> Result<Result<Loaded, String>, Problem> {
        let Some(shape) = self.doc.shape(at) else { return Ok(Err(format!("shape {id} is not on the page"))) };
        if let Some(words) = refusal(&self.reader, id, &shape.kind, at) {
            return Ok(Err(words));
        }
        if let Some(layer) = self.locks.of(self.reader.worked(), self.page, shape, || SheetRef::Shape(at.clone()))? {
            return Ok(Err(layers::locked_words(id, &layer)));
        }
        Ok(self.read(id, at).map_err(|skip| skip.words(id)))
    }

    fn read(&mut self, id: u32, at: &ShapeRef) -> Result<Loaded, Skip> {
        // The rows are counted before anything is merged, and a shape with too many is left as it is.
        let held = self.reader.connection_rows(at);
        let rows = point_rows(&self.reader, at, &mut self.work)?;
        let outline = outline_of(&self.reader, at, &mut self.work)?;
        if outline.edges.is_empty() {
            return Err(Skip::Shape(format!("shape {id} draws no outline: it has no edge to put connection points on")));
        }
        let on = points_on(&outline, &rows, &mut self.work)?;
        let Some(map) = to_paper(&self.reader, at, self.k) else {
            return Err(Skip::Shape(format!("shape {id}: its place on the page is not made of numbers")));
        };
        let marker = conn_marker::read(&self.reader, at);
        let (term_rows, added) = name_terms(&rows, &marker);
        Ok(Loaded { id, at: at.clone(), outline, rows, on, marker, term_rows, added, map, held })
    }

    /// What a doubling of an edge would do: its gap, and how many points it would make (0 under the minimum distance).
    pub(super) fn room(&self, edge: &Edge, points: &[OnEdge]) -> (f64, u32) {
        let alongs: Vec<f64> = points.iter().map(|p| p.along).collect();
        let gap = smallest_new_gap(edge, &alongs) / self.k;
        let count = u32::try_from(points.len()).unwrap_or(u32::MAX);
        (gap, if gap + GAP_SLACK >= self.min_gap { doubling_adds(edge.is_closed(), count) } else { 0 })
    }

    fn info(&mut self, loaded: &Loaded) -> Result<ShapeEdges, Skip> {
        let total = u32::try_from(loaded.rows.len()).unwrap_or(u32::MAX);
        let mut edges = Vec::with_capacity(loaded.outline.edges.len());
        let (mut can_double, mut can_halve) = (false, false);
        for (number, (edge, points)) in loaded.outline.edges.iter().zip(&loaded.on.edges).enumerate() {
            let (gap, adds) = self.room(edge, points);
            can_double |= adds > 0 && fits(total, adds);
            let gens = loaded.generations(number);
            let newest = layout::newest_generation(&gens);
            can_halve |= newest.is_some();
            let on_page = |p: Point| {
                let q = loaded.map * p;
                (q.x, q.y)
            };
            let path = edge.sample(MAX_PATH_POINTS, &mut self.work)?.into_iter().map(on_page).collect();
            edges.push(EdgeInfo {
                edge: edge.number,
                kind: edge.kind,
                section: edge.section_ix,
                rows: edge.rows,
                steps: edge.steps,
                length: edge.length / self.k,
                from: on_page(edge.start()),
                to: on_page(edge.end()),
                path,
                points: points.iter().map(|p| p.index).collect(),
                added: points.iter().zip(&gens).filter(|(_, g)| **g > 0).map(|(p, g)| (p.index, *g)).collect(),
                newest,
                gap,
                adds,
            });
        }
        Ok(ShapeEdges {
            id: loaded.id,
            refused: None,
            edges,
            other: loaded.on.other.clone(),
            points: loaded.rows.len(),
            can_double,
            can_halve,
            truncated: loaded.outline.truncated,
        })
    }
}

/// The edges of the shapes `ids` of a page and the connection points on each, with how many points a doubling of each edge would make under the minimum distance
/// `min_gap` (paper inches). Each shape is told once, in the order first named; one that cannot be read is `refused` in words and the rest are still told. A shape that is
/// not on the page, a page that is not there and more than [`MAX_SHAPES_PER_CALL`] names are errors. Nothing is changed.
pub fn query_edges(doc: &Document, page: u32, ids: &[u32], min_gap: f64) -> Result<EdgesAnswer, Problem> {
    require_page(doc, page)?;
    if ids.len() > MAX_SHAPES_PER_CALL {
        return Err(Problem::bad(format!("at most {MAX_SHAPES_PER_CALL} shapes may be named")));
    }
    let ids = scan::distinct(ids);
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let (mut query, scale_note) = Query::start(doc, page, min_gap);
    let mut shapes = Vec::with_capacity(ids.len());
    for id in ids {
        let at = named.require(id)?;
        shapes.push(query.shape(id, &at)?);
    }
    let k = query.k;
    Ok(EdgesAnswer { page, min_gap, units_per_inch: k, scale_note, shapes, work: query.work })
}

/// Drawing units to a paper inch on a page, and a note when the page's scale is set and cannot be used (§3.8.3): zero, negative or not a number is read as 1:1. A page
/// with no scale cells is plainly 1:1.
fn page_scale(reader: &Reader<'_>, page: u32) -> (f64, Option<String>) {
    let sheet = SheetRef::Page(page);
    let (paper, drawing) = (reader.number(&sheet, "PageScale"), reader.number(&sheet, "DrawingScale"));
    let k = drawing / paper;
    if paper > 0.0 && drawing > 0.0 && k.is_finite() && k > 0.0 {
        return (k, None);
    }
    let set = ["PageScale", "DrawingScale"].iter().any(|name| reader.is_set(&sheet, &CellAddr::direct(name)));
    let note = set.then(|| "the page's drawing scale is not a usable number: lengths are compared as drawn, one to one (1:1)".to_owned());
    (1.0, note)
}

/// The map from a shape's own frame (drawing units) to the page in paper inches: its pose and its groups' (three points carried through `Reader::to_page` fix an affine
/// map), and the scale of the drawing. `None` when the pose is not made of numbers.
fn to_paper(reader: &Reader<'_>, at: &ShapeRef, k: f64) -> Option<Affine> {
    let o = reader.to_page(at, (0.0, 0.0));
    let ex = reader.to_page(at, (1.0, 0.0));
    let ey = reader.to_page(at, (0.0, 1.0));
    let map = Affine::scale(1.0 / k) * Affine::new([ex.0 - o.0, ex.1 - o.1, ey.0 - o.0, ey.1 - o.1, o.0, o.1]);
    map.as_coeffs().iter().all(|c| c.is_finite()).then_some(map)
}

/// Why a shape has no edge by what it is (§1.3): a group, or a line, connector or guide. Its outline and its layer are asked after.
fn refusal(reader: &Reader<'_>, id: u32, kind: &ShapeType, at: &ShapeRef) -> Option<String> {
    if *kind == ShapeType::Group {
        return Some(format!("shape {id} is a group: select a shape inside it to change its connection points"));
    }
    if *kind == ShapeType::Guide || reader.is_one_d(&SheetRef::Shape(at.clone())) {
        return Some(format!("shape {id} is a line or a connector: connection points are put on two-dimensional shapes"));
    }
    None
}

fn refused(id: u32, words: String) -> ShapeEdges {
    ShapeEdges { id, refused: Some(words), edges: Vec::new(), other: Vec::new(), points: 0, can_double: false, can_halve: false, truncated: false }
}

/// What the terms of a marker name among the rows of a shape, by the rule of a reference in a formula: for each term, in the marker's order, the number of the row it names
/// (the row's `IX`, or its place in a section keyed by name), or `None` for a term that names no row; and the generation of each row that a term stands for.
///
/// A name names the row of that spelling, and only when no row spells it so the first row of the name in any other case ([`NameIndex`]), so a row named `ROW_5` is not the row a
/// term of `Row_5` names, whichever comes first in the section. A number names the row of that `IX`, a named row too (by its place). A term stands for a row when it is spelled
/// the way the row is: a name for a row that has one, a number for a row that has none; a number that names a named row counts toward the row and gives it no generation, which
/// leaves the row an original. The terms of a marker that [`conn_marker::read`] gives name no row twice, so each row has at most one.
fn name_terms(rows: &[PointRow], marker: &Marker) -> (Vec<Option<u32>>, HashMap<u32, u8>) {
    let names = NameIndex::new(rows.iter().filter_map(|r| r.name.as_deref().map(|name| (r.index, name))));
    let has_name: HashMap<u32, bool> = rows.iter().map(|r| (r.index, r.name.is_some())).collect();
    let (mut named, mut added) = (Vec::with_capacity(marker.len()), HashMap::new());
    for term in marker.terms() {
        let (row, stands) = match &term.row {
            RowName::Number(n) => {
                let row = n.checked_sub(1).filter(|ix| has_name.contains_key(ix));
                (row, row.is_some_and(|ix| has_name.get(&ix) == Some(&false)))
            }
            RowName::Name(name) => {
                let row = names.find(name);
                (row, row.is_some())
            }
            RowName::Default => (None, false),
        };
        named.push(row);
        if let (Some(row), true) = (row, stands) {
            added.entry(row).or_insert(term.generation);
        }
    }
    (named, added)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/conn_points/query/tests.rs"]
mod tests;
