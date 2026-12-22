//! The flowchart: shapes in layers along the flow, connectors pointing from a layer to a later one.
//!
//! The steps are the usual ones for a layered drawing, each with its own bound (nothing recurses and nothing is searched); `docs/commands/diagrams.md`,
//! "Re-Layout Page", gives the rules:
//!
//! 1. cycles are broken by one walk down the graph (`acyclic`), and a shape's layer is the longest path to it (`layers_of`);
//! 2. a connector over `k` layers becomes a chain of `k - 1` stand-in points, counted before any is made (`skeleton`, `MAX_DUMMIES`);
//! 3. the order in each layer starts from where the shapes are now, and sweeps down and up the layers (each shape to the mean place of its neighbours) keep the order
//!    with the fewest crossings;
//! 4. the shapes are placed across (`across`, `beside.rs`) and along (`along`), and a connector's stand-ins are given back as its **lane** (`lanes.rs`).

mod beside;
mod layers;
mod order;
mod row;

use layers::Layers;
use order::Order;
use row::Row;

use crate::forest::{Csr, csr, reading_order};
use crate::frame::Item;
use crate::lanes::{Laid, lane};
use crate::model::{Error, MAX_DUMMIES, Work, size};

/// Shapes and stand-ins, with the layer of each and the links from one layer to the next.
struct Skeleton {
    /// The layer of each point: the shapes first, then the stand-ins.
    layer: Vec<u32>,
    /// The size across the flow and the place across now: the room of a label or 0, and an in-between place, for a stand-in.
    cs: Vec<f64>,
    c0: Vec<f64>,
    real: usize,
    /// `(upper, lower, weight)`: a link from a point to one in the next layer. A straight run is worth more the more of it is stand-in.
    links: Vec<(u32, u32, f64)>,
    layers: usize,
    /// The stand-ins of each connector: the first one's number and how many there are, one after another down the layers.
    runs: Vec<(u32, u32)>,
    /// The links of each point to the layer above it (the numbers of `links`) and to the one below.
    up: Csr,
    down: Csr,
}

// ---- cycles and layers -------------------------------------------------------------------------------------------------

/// The connectors with none pointing back.
struct Acyclic {
    /// Each turned if it pointed back along the walk, with none twice.
    dag: Vec<(u32, u32)>,
    /// For each connector given, its place in `dag` and whether it was turned.
    of: Vec<(u32, bool)>,
}

/// Where a layer is along the flow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Band {
    /// The line its shapes are centred on.
    pub middle: f64,
    /// The middle of the space between it and the next layer.
    pub after: f64,
}

/// How many sweeps and passes a diagram of this many shapes and connectors gets: many for a small one, few for the largest.
fn rounds(size: usize) -> usize {
    (4_000_000 / (size as u64 + 1)).clamp(2, 24) as usize
}

/// Where each shape goes in the frame, `(across, along)` of its middle, and the lane of each connector. `rooms` is the room across the flow that the label of each connector asks for.
pub(crate) fn flowchart(items: &[Item], edges: &[(u32, u32)], rooms: &[f64], gaps: (f64, f64), work: &mut Work) -> Result<Laid, Error> {
    let (gap_c, gap_m) = gaps;
    let rounds = rounds(items.len() + edges.len());
    work.charge((items.len() + edges.len()) as u64 * 4)?;
    let Acyclic { dag, of } = acyclic(items, edges);
    let layer = layers_of(items.len(), &dag);
    let mut wide = vec![0.0_f64; dag.len()];
    for (&(at, _), &room) in of.iter().zip(rooms) {
        wide[at as usize] = wide[at as usize].max(room);
    }
    let sk = skeleton(items, &dag, &wide, &layer, work)?;
    work.charge((sk.layer.len() + sk.links.len()) as u64 * (rounds as u64 * 4 + 8))?;
    let mut order = Order::new(&sk);
    order.sweep(&sk, rounds);
    let x = across(&sk, &order, gap_c, rounds);
    let bands = along(items, &sk, gap_m);
    let at = (0..items.len()).map(|v| (x[v], bands[sk.layer[v] as usize].middle)).collect();
    let lanes = of
        .iter()
        .map(|&(at, turned)| {
            let (first, count) = sk.runs[at as usize];
            let run = first as usize..(first + count) as usize;
            let room = room_of(count).filter(|_| wide[at as usize] > 0.0);
            let mut lane = lane(run.map(|v| (x[v], sk.layer[v] as usize)), room, &bands);
            if turned {
                lane.corners.reverse();
            }
            lane
        })
        .collect();
    Ok(Laid { at, lanes })
}

/// The stand-in of a run of `count` that took the room of its connector's label, counted from the first of the run: the one at the middle step of the connector ([`skeleton`]'s
/// `span / 2`, where the run of a connector over `span` layers holds `span - 1`). `None` for an empty run.
pub(crate) fn room_of(count: u32) -> Option<usize> {
    (count as usize).div_ceil(2).checked_sub(1)
}

/// The connectors, each turned if it pointed back along the walk, with none twice. A walk starts at the shapes nothing points at, in reading order, and then at
/// those not reached.
#[expect(clippy::cast_possible_truncation, reason = "a diagram has at most MAX_EDGES connectors")]
fn acyclic(items: &[Item], edges: &[(u32, u32)]) -> Acyclic {
    let n = items.len();
    let ids: Vec<(u32, u32)> = edges.iter().enumerate().map(|(i, &(a, _))| (a, i as u32)).collect();
    let out = csr(n, &ids);
    let mut indegree = vec![0_u32; n];
    for &(_, b) in edges {
        indegree[b as usize] += 1;
    }
    let (mut color, mut back) = (vec![0_u8; n], vec![false; edges.len()]);
    let reading = reading_order(items);
    let mut stack: Vec<(u32, usize)> = Vec::new();
    for pass in 0..2 {
        for &s in &reading {
            if color[s as usize] == 0 && (pass == 1 || indegree[s as usize] == 0) {
                walk(s, &out, edges, &mut color, &mut back, &mut stack);
            }
        }
    }
    let forward: Vec<(u32, u32)> = edges.iter().zip(&back).map(|(&(a, b), &turned)| if turned { (b, a) } else { (a, b) }).collect();
    let mut dag = forward.clone();
    dag.sort_unstable();
    dag.dedup();
    // Every connector is in the list it was made of.
    let place = |edge: &(u32, u32)| dag.binary_search(edge).unwrap_or(0) as u32;
    let of = forward.iter().map(place).zip(back).collect();
    Acyclic { dag, of }
}

/// One walk down from `s`: a connector to a shape that is still being walked (grey) is marked as pointing back.
fn walk(s: u32, out: &Csr, edges: &[(u32, u32)], color: &mut [u8], back: &mut [bool], stack: &mut Vec<(u32, usize)>) {
    color[s as usize] = 1;
    stack.push((s, 0));
    while let Some(top) = stack.last_mut() {
        let v = top.0;
        let row = out.row(v as usize);
        let Some(&e) = row.get(top.1) else {
            color[v as usize] = 2;
            stack.pop();
            continue;
        };
        top.1 += 1;
        let w = edges[e as usize].1;
        match color[w as usize] {
            0 => {
                color[w as usize] = 1;
                stack.push((w, 0));
            }
            1 => back[e as usize] = true,
            _ => {}
        }
    }
}

/// The layer of each shape of a graph with no cycle: the longest path to it from a shape nothing points at; then each of those shapes (a source) is brought down to
/// the layer before its nearest successor, so that its connectors are no longer than they need be.
fn layers_of(n: usize, dag: &[(u32, u32)]) -> Vec<u32> {
    let out = csr(n, dag);
    let mut indegree = vec![0_u32; n];
    for &(_, b) in dag {
        indegree[b as usize] += 1;
    }
    let sources: Vec<bool> = indegree.iter().map(|&d| d == 0).collect();
    let mut layer = vec![0_u32; n];
    #[expect(clippy::cast_possible_truncation, reason = "a layout holds at most MAX_NODES shapes")]
    let mut topo: Vec<u32> = (0..n as u32).filter(|&v| indegree[v as usize] == 0).collect();
    let mut head = 0;
    while let Some(&v) = topo.get(head) {
        head += 1;
        for &w in out.row(v as usize) {
            layer[w as usize] = layer[w as usize].max(layer[v as usize] + 1);
            indegree[w as usize] -= 1;
            if indegree[w as usize] == 0 {
                topo.push(w);
            }
        }
    }
    for &v in topo.iter().rev() {
        if !sources[v as usize] {
            continue;
        }
        if let Some(nearest) = out.row(v as usize).iter().map(|&w| layer[w as usize]).min() {
            layer[v as usize] = nearest.saturating_sub(1);
        }
    }
    layer
}

// ---- stand-in points -----------------------------------------------------------------------------------------------------

/// The points of the layers and the links between them. `wide` is the room across the flow that each connector's label asks for, which its middle stand-in takes.
#[expect(clippy::cast_possible_truncation, reason = "a flowchart has at most MAX_NODES shapes, MAX_EDGES connectors and MAX_DUMMIES stand-ins")]
fn skeleton(items: &[Item], dag: &[(u32, u32)], wide: &[f64], layer_of: &[u32], work: &mut Work) -> Result<Skeleton, Error> {
    let real = items.len();
    let mut dummies: u64 = 0;
    for &(a, b) in dag {
        dummies += u64::from(layer_of[b as usize].saturating_sub(layer_of[a as usize]).saturating_sub(1));
        if dummies > MAX_DUMMIES as u64 {
            return Err(Error::TooLarge(format!(
                "the connectors cross more than {MAX_DUMMIES} layers between them: lay out part of the diagram, or give it a layout with no layers"
            )));
        }
    }
    work.charge(dummies + dag.len() as u64)?;
    let mut layer: Vec<u32> = layer_of.to_vec();
    let mut cs: Vec<f64> = items.iter().map(|i| i.cs).collect();
    let mut c0: Vec<f64> = items.iter().map(|i| i.c0).collect();
    let mut links: Vec<(u32, u32, f64)> = Vec::with_capacity(dag.len() + dummies as usize);
    let mut runs: Vec<(u32, u32)> = Vec::with_capacity(dag.len());
    for (&(a, b), &room) in dag.iter().zip(wide) {
        let (la, lb) = (layer_of[a as usize], layer_of[b as usize]);
        let span = lb.saturating_sub(la);
        runs.push((layer.len() as u32, span.saturating_sub(1)));
        let mut prev = a;
        for step in 1..span {
            let id = layer.len() as u32;
            layer.push(la + step);
            cs.push(if step == span / 2 { size(room) } else { 0.0 });
            c0.push(items[a as usize].c0 + (items[b as usize].c0 - items[a as usize].c0) * f64::from(step) / f64::from(span));
            links.push((prev, id, link_weight(prev, id, real)));
            prev = id;
        }
        links.push((prev, b, link_weight(prev, b, real)));
    }
    let layers = layer.iter().max().map_or(0, |&l| l as usize + 1);
    let down_ids: Vec<(u32, u32)> = links.iter().enumerate().map(|(i, l)| (l.0, i as u32)).collect();
    let up_ids: Vec<(u32, u32)> = links.iter().enumerate().map(|(i, l)| (l.1, i as u32)).collect();
    let (up, down) = (csr(layer.len(), &up_ids), csr(layer.len(), &down_ids));
    Ok(Skeleton { layer, cs, c0, real, links, layers, runs, up, down })
}

/// How hard a link pulls: 1 between two shapes, 2 when one end is a stand-in, 8 between two, so that a long connector runs straight. A link with a stand-in pulls the stand-in only.
fn link_weight(a: u32, b: u32, real: usize) -> f64 {
    match (a as usize >= real, b as usize >= real) {
        (false, false) => 1.0,
        (true, true) => 8.0,
        _ => 2.0,
    }
}

// ---- order in the layers -------------------------------------------------------------------------------------------------

// ---- places across and along -----------------------------------------------------------------------------------------------

/// The least distance between the middles of two points that are next to each other in a layer.
fn separation(sk: &Skeleton, a: u32, b: u32, gap: f64) -> f64 {
    let stand_in = a as usize >= sk.real || b as usize >= sk.real;
    (sk.cs[a as usize] + sk.cs[b as usize]) / 2.0 + if stand_in { gap / 2.0 } else { gap }
}

/// The middle of each point across the flow. The shapes are set by their connectors to a shape of the next layer, as if there were no stand-ins; these then go into the room
/// round the shapes (`beside.rs`).
fn across(sk: &Skeleton, order: &Order, gap: f64, rounds: usize) -> Vec<f64> {
    let rounds = (rounds / 2).clamp(1, 8);
    let mut x = vec![0.0_f64; sk.layer.len()];
    set_shapes(sk, &order.shapes(sk.real), gap, rounds, &mut x);
    beside::stand_ins(sk, order, gap, rounds, &mut x);
    x
}

/// The middle of each shape across the flow: layers packed to the left to start with, then, in turn down and up the layers, each layer as near as it can be to the
/// mean place of its neighbours in the layer before it (after it, going up), weighted by the pull of the links.
fn set_shapes(sk: &Skeleton, shapes: &Layers, gap: f64, rounds: usize, x: &mut [f64]) {
    for l in 0..sk.layers {
        let mut at = 0.0;
        let mut prev: Option<u32> = None;
        for &v in shapes.layer(l) {
            if let Some(p) = prev {
                at += separation(sk, p, v, gap);
            }
            x[v as usize] = at;
            prev = Some(v);
        }
    }
    let mut row = Row::default();
    for _ in 0..rounds {
        for l in 1..sk.layers {
            row.relax(sk, shapes.layer(l), true, gap, x);
        }
        for l in (0..sk.layers.saturating_sub(1)).rev() {
            row.relax(sk, shapes.layer(l), false, gap, x);
        }
    }
    for l in 1..sk.layers {
        row.relax(sk, shapes.layer(l), true, gap, x);
    }
}

/// Where each layer is along the flow: it is as thick as its thickest shape, with the space between layers.
fn along(items: &[Item], sk: &Skeleton, gap: f64) -> Vec<Band> {
    let mut thick = vec![0.0_f64; sk.layers];
    for (v, item) in items.iter().enumerate() {
        let l = sk.layer[v] as usize;
        thick[l] = thick[l].max(item.ms);
    }
    let mut top = 0.0;
    let place = |thick: &f64| {
        let band = Band { middle: top + thick / 2.0, after: top + thick + gap / 2.0 };
        top += thick + gap;
        band
    };
    thick.iter().map(place).collect()
}
