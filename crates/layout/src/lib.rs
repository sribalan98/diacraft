//! Graph layout: placing the shapes of a diagram by the connectors between them.
//!
//! [`layout`] takes a [`Graph`] (the boxes of the shapes and the connectors, each from one shape to another) and [`Settings`] (a [`Style`] and the spaces between
//! shapes) and gives the middle of each shape; [`org_chart`] lays out an org chart (`org.rs`). Neither changes anything or knows a document: the engine builds the
//! graph from a page, writes the places as cell writes, and routes the connectors again. The reference application publishes no layout algorithm,
//! so every rule is DiaCraft's own: `docs/commands/diagrams.md`, "Re-Layout Page" and "The layout of a chart", states
//! them, and each [`Style`] names the module that lays it out.
//!
//! **Bounds** (the diagram is hostile input): [`MAX_NODES`] shapes, [`MAX_EDGES`] connectors, and a [`Work`] charged before every pass, up to [`MAX_WORK`].
//! Every walk is a loop over a few vectors, so a chain of a hundred thousand shapes costs no stack, and a refusal is an [`Error`] with the limit in words.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod forest;
mod frame;
mod lanes;
mod layered;
mod model;
mod org;
mod pack;
mod place;
mod round;
mod tree;

pub use lanes::Lane;
pub use model::{Align, Direction, Error, Graph, MAX_EDGES, MAX_NODES, MAX_SIZE, MAX_WORK, Node, OrgSettings, Settings, Side, Spread, Style, Work};

use forest::{components, csr};
use frame::{Frame, Item};
use lanes::Laid;
use model::size;

/// A diagram laid out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    /// The middle of each shape, in the order of `Graph::nodes`.
    pub places: Vec<(f64, f64)>,
    /// The way kept free for each connector past the shapes of the layers between its ends, in the order of `Graph::edges`. Empty for a connector that passes no layer, and in every style
    /// but a flowchart.
    pub lanes: Vec<Lane>,
}

/// How a part of the diagram is laid out: in one of the five styles, or as an org chart (each shape's [`Spread`], by the shape's number in the whole diagram).
enum Laying<'a> {
    Style(Style),
    Org(&'a [Spread]),
}

/// The connectors of a diagram or of a part of it, and the room across the flow that the label of each asks for.
type Edges<'a> = (&'a [(u32, u32)], &'a [f64]);

/// The middle of each shape of `graph`, as `settings` ask, in the order of `graph.nodes`. Each separate part of the diagram (shapes joined by connectors
/// either way) is laid out by itself, and the parts are set in rows (`pack.rs`) in the order of their places on the page. Shapes keep their sizes, no two
/// boxes overlap at the spaces asked for or more, and the whole is moved so that its top-left corner is where the diagram's was. A connector from a shape
/// to itself, and one repeated, are ignored. The places start from the order and the places the shapes have, so a diagram laid out twice comes out the
/// same, and one that is already laid out changes little.
pub fn layout(graph: &Graph, settings: &Settings) -> Result<Vec<(f64, f64)>, Error> {
    layout_with(graph, settings, &mut Work::new())
}

/// [`layout`], with the work charged to `work` (a test reads what it was).
pub fn layout_with(graph: &Graph, settings: &Settings, work: &mut Work) -> Result<Vec<(f64, f64)>, Error> {
    Ok(layout_lanes(graph, &[], settings, work)?.places)
}

/// [`layout_with`], with the lanes of the connectors. `rooms` is the room across the flow that the label of each connector asks for, in the order of `Graph::edges`; a connector past its end
/// asks for none. A label has its room in the middle layer of those its connector passes.
pub fn layout_lanes(graph: &Graph, rooms: &[f64], settings: &Settings, work: &mut Work) -> Result<Layout, Error> {
    graph.check()?;
    settings.check()?;
    if graph.nodes.is_empty() {
        return Ok(Layout { places: Vec::new(), lanes: vec![Lane::default(); graph.edges.len()] });
    }
    work.charge((graph.nodes.len() + graph.edges.len()) as u64)?;
    let edges = forest::clean_edges(&graph.edges);
    let mut laid = match settings.style {
        Style::CompactTree { run, level } => Laid::places(tree::compact(&graph.nodes, &edges, run, level, settings.gaps(), work)?, edges.len()),
        style => {
            let (frame, gaps) = frame_of(style, settings);
            let rooms = lanes::rooms(&graph.edges, rooms, &edges);
            by_parts(graph, (&edges, &rooms), (frame, gaps), &Laying::Style(style), work)?
        }
    };
    anchor(graph, &mut laid);
    if laid.at.iter().chain(laid.lane_points()).any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return Err(Error::TooLarge("the diagram would be too large to place: lay out part of it".to_owned()));
    }
    Ok(Layout { lanes: lanes::as_given(&graph.edges, &edges, &laid.lanes), places: laid.at })
}

/// The frame a style is laid out in and the spaces across and along it.
fn frame_of(style: Style, settings: &Settings) -> (Frame, (f64, f64)) {
    let (gap_x, gap_y) = settings.gaps();
    match style {
        Style::Flowchart(dir) | Style::Hierarchy(dir, _) => {
            let frame = Frame::new(dir);
            (frame, frame.gaps(gap_x, gap_y))
        }
        _ => (Frame::down(), (gap_x, gap_y)),
    }
}

/// The middle of each shape of `graph` laid out as an org chart (`org.rs`): a tree in which each shape says how its reports are set out, as `settings` ask, in the order of
/// `graph.nodes`. The same guarantees as [`layout`]: no two boxes overlap, sizes are kept, the diagram's top-left corner stays, a ring or a repeat is harmless.
pub fn org_chart(graph: &Graph, settings: &OrgSettings<'_>) -> Result<Vec<(f64, f64)>, Error> {
    org_chart_with(graph, settings, &mut Work::new())
}

/// [`org_chart`], with the work charged to `work` (a test reads what it was).
pub fn org_chart_with(graph: &Graph, settings: &OrgSettings<'_>, work: &mut Work) -> Result<Vec<(f64, f64)>, Error> {
    graph.check()?;
    settings.check()?;
    if graph.nodes.is_empty() {
        return Ok(Vec::new());
    }
    work.charge((graph.nodes.len() + graph.edges.len()) as u64)?;
    let edges = forest::clean_edges(&graph.edges);
    let frame = Frame::new(settings.direction);
    let (gap_x, gap_y) = settings.gaps();
    let rooms = vec![0.0; edges.len()];
    let mut laid = by_parts(graph, (&edges, &rooms), (frame, frame.gaps(gap_x, gap_y)), &Laying::Org(settings.spreads), work)?;
    anchor(graph, &mut laid);
    if laid.at.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return Err(Error::TooLarge("the diagram would be too large to place: lay out part of it".to_owned()));
    }
    Ok(laid.at)
}

/// One part of the diagram laid out as `laying` says: its shapes, its connectors (numbered in the part), the numbers the shapes have in the whole diagram and the spaces across and
/// along → each shape's middle and each connector's lane.
fn lay_part(
    laying: &Laying<'_>,
    items: &[Item],
    (edges, rooms): Edges<'_>,
    members: &[u32],
    gaps: (f64, f64),
    work: &mut Work,
) -> Result<Laid, Error> {
    let at = match laying {
        Laying::Org(spreads) => {
            let own: Vec<Spread> = members.iter().map(|&v| spreads.get(v as usize).copied().unwrap_or(Spread::Across)).collect();
            org::org(items, edges, &own, gaps, work)?
        }
        Laying::Style(Style::Flowchart(_)) => return layered::flowchart(items, edges, rooms, gaps, work),
        Laying::Style(Style::Hierarchy(_, align)) => tree::hierarchy(items, edges, *align, gaps, work)?,
        Laying::Style(Style::Radial) => round::radial(items, edges, gaps.0.max(gaps.1), work)?,
        Laying::Style(Style::Circular) => round::circular(items, edges, gaps.0.max(gaps.1), work)?,
        // The compact tree has no parts: it is laid out whole, by the caller.
        Laying::Style(Style::CompactTree { .. }) => vec![(0.0, 0.0); items.len()],
    };
    Ok(Laid::places(at, edges.len()))
}

/// Lays out each separate part of the diagram by itself, sets the parts in rows, and gives the places and the lanes on the page.
fn by_parts(graph: &Graph, edges: Edges<'_>, space: (Frame, (f64, f64)), laying: &Laying<'_>, work: &mut Work) -> Result<Laid, Error> {
    let (frame, gaps) = space;
    let items: Vec<Item> = graph.nodes.iter().map(|n| frame.item(n)).collect();
    let parts = components(&items, edges.0);
    let mut laid = match parts.as_slice() {
        [_] => {
            #[expect(clippy::cast_possible_truncation, reason = "a layout holds at most MAX_NODES shapes")]
            let all: Vec<u32> = (0..items.len() as u32).collect();
            lay_part(laying, &items, edges, &all, gaps, work)?
        }
        _ => lay_parts(&items, edges, &parts, (laying, gaps), work)?,
    };
    laid.each().for_each(|p| *p = frame.to_page(p.0, p.1));
    Ok(laid)
}

/// The parts laid out one by one and set in rows: each part's boxes begin at the corner it is given.
#[expect(clippy::cast_possible_truncation, reason = "a layout holds at most MAX_NODES shapes and MAX_EDGES connectors")]
fn lay_parts(items: &[Item], (edges, rooms): Edges<'_>, parts: &[Vec<u32>], how: (&Laying<'_>, (f64, f64)), work: &mut Work) -> Result<Laid, Error> {
    let (laying, gaps) = how;
    let n = items.len();
    let mut part_of = vec![0_u32; n];
    let mut local_of = vec![0_u32; n];
    for (p, members) in parts.iter().enumerate() {
        for (i, &v) in members.iter().enumerate() {
            part_of[v as usize] = p as u32;
            local_of[v as usize] = i as u32;
        }
    }
    let ids: Vec<(u32, u32)> = edges.iter().enumerate().map(|(i, e)| (part_of[e.0 as usize], i as u32)).collect();
    let by_part = csr(parts.len(), &ids);
    let mut laid: Vec<Laid> = Vec::with_capacity(parts.len());
    let mut sizes: Vec<(f64, f64)> = Vec::with_capacity(parts.len());
    let mut corners: Vec<(f64, f64)> = Vec::with_capacity(parts.len());
    for (p, members) in parts.iter().enumerate() {
        let sub_items: Vec<Item> = members.iter().map(|&v| items[v as usize]).collect();
        let sub_edges: Vec<(u32, u32)> =
            by_part.row(p).iter().map(|&e| (local_of[edges[e as usize].0 as usize], local_of[edges[e as usize].1 as usize])).collect();
        let sub_rooms: Vec<f64> = by_part.row(p).iter().map(|&e| rooms.get(e as usize).copied().unwrap_or(0.0)).collect();
        let part = lay_part(laying, &sub_items, (&sub_edges, &sub_rooms), members, gaps, work)?;
        let (lo, hi) = extent(&sub_items, &part);
        sizes.push((hi.0 - lo.0, hi.1 - lo.1));
        corners.push(lo);
        laid.push(part);
    }
    let origins = pack::rows(&sizes, gaps.0, gaps.1);
    let mut out = Laid::places(vec![(0.0_f64, 0.0_f64); n], edges.len());
    for (p, (members, part)) in parts.iter().zip(laid).enumerate() {
        let (lo, to) = (corners[p], origins[p]);
        let set = |(c, m): (f64, f64)| (c - lo.0 + to.0, m - lo.1 + to.1);
        for (&v, at) in members.iter().zip(part.at) {
            out.at[v as usize] = set(at);
        }
        for (&e, mut lane) in by_part.row(p).iter().zip(part.lanes) {
            lane.corners.iter_mut().chain(lane.label.iter_mut()).for_each(|p| *p = set(*p));
            out.lanes[e as usize] = lane;
        }
    }
    Ok(out)
}

/// The corners of the box that holds the shapes and the lanes of a part, `(across, along)` least and most.
fn extent(items: &[Item], part: &Laid) -> ((f64, f64), (f64, f64)) {
    let mut lo = (f64::INFINITY, f64::INFINITY);
    let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for (item, &(c, m)) in items.iter().zip(&part.at) {
        lo = (lo.0.min(c - item.cs / 2.0), lo.1.min(m - item.ms / 2.0));
        hi = (hi.0.max(c + item.cs / 2.0), hi.1.max(m + item.ms / 2.0));
    }
    for &(c, m) in part.lane_points() {
        lo = (lo.0.min(c), lo.1.min(m));
        hi = (hi.0.max(c), hi.1.max(m));
    }
    if lo.0.is_finite() && lo.1.is_finite() { (lo, hi) } else { ((0.0, 0.0), (0.0, 0.0)) }
}

/// The top-left corner of the boxes `(x, y, width, height)`.
fn top_left(boxes: impl Iterator<Item = (f64, f64, f64, f64)>) -> (f64, f64) {
    let (mut left, mut top) = (f64::INFINITY, f64::NEG_INFINITY);
    for (x, y, w, h) in boxes {
        left = left.min(x - w / 2.0);
        top = top.max(y + h / 2.0);
    }
    (left, top)
}

/// Moves the places and the lanes so that the top-left corner of the boxes is where it is in `graph`.
fn anchor(graph: &Graph, laid: &mut Laid) {
    let old = top_left(graph.nodes.iter().map(|n| (n.x, n.y, size(n.width), size(n.height))));
    let new = top_left(graph.nodes.iter().zip(&laid.at).map(|(n, p)| (p.0, p.1, size(n.width), size(n.height))));
    let (dx, dy) = (old.0 - new.0, old.1 - new.1);
    if dx.is_finite() && dy.is_finite() {
        laid.each().for_each(|p| *p = (p.0 + dx, p.1 + dy));
    }
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/layout/src/lib/kani_proofs.rs"]
mod kani_proofs;
