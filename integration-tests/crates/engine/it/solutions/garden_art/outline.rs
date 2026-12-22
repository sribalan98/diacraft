//! The outlines of the art: the downloaded polygons, the areas the generator makes of them, and the rows it writes them in.
//!
//! A downloaded master is a group of one-colour filled polygons, in the paint order from the bottom, with coordinates as shares of the one-inch box. The polygons of one colour that
//! follow each other are **united** with `craft_pathops` into one area, so that no seam of the antialiasing shows where they meet. Nothing is simplified: an area's outlines are
//! written at four decimals, as a `RelMoveTo` row and one `PolylineTo` row whose `A` cell is a constant ([`rows_of`], the one place that knows the row form).
//!
//! **One section for each outer outline, with its holes** ([`join_holes`]): a second `MoveTo` row would not do, since a `MoveTo` inside a section draws a straight edge in the
//! fill and does not close the ring, and a hole cannot be in another member than its outer outline (the odd-crossings rule is over one shape's sections). So a hole is
//! joined to its outline by a **bridge**, a segment walked out and back, which adds no area. The bridge lies inside the filled part: a reader that draws a thin line along a
//! bridge draws it in the fill's own colour (a PDF viewer drew bridges that crossed holes as hairlines; with them inside the fill it does not).
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use std::sync::Arc;

use craft_geom::{FillRule, PathData};
use craft_pathops::try_unite_all_with;
use diacraft_doc::{Cell, CellName, Master, Row, Section, Shape, Value};
use kurbo::{BezPath, PathEl, Point};

/// Coordinates are shares of the box; the union works on them times this, where the source's five decimals are whole numbers.
const UNION_SCALE: f64 = 100_000.0;
/// How close two points must be for the union to take them as one, in those units.
const UNION_PRECISION: f64 = 0.01;
/// The most `Geometry` sections of a member (the plan's: the Shapes window reads eight of a shape).
pub const MOST_SECTIONS: usize = 8;
/// The decimals an outline is written at.
const DECIMALS: i32 = 4;

/// One filled polygon of the downloaded art.
#[derive(Debug)]
pub struct Polygon {
    pub colour: String,
    pub ring: Ring,
}

/// One area of one colour: what one member of a plant draws, its sections filled by the odd-crossings rule.
#[derive(Debug)]
pub struct Area {
    pub colour: String,
    /// The path of each `Geometry` section of the member, at most [`MOST_SECTIONS`].
    pub sections: Vec<Ring>,
}

/// How the polygons are made into areas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// One member for each downloaded polygon: the same art as the download, only written compactly. The reference of the measurements.
    PerPolygon,
    /// One member for each run of one colour with at most 8 sections of one polygon each, and no uniting: the trial form of the design, kept to be measured.
    Packed,
    /// One member for each run of one colour whose polygons are united: what the files hold.
    United,
}

/// The hole `hole` joined to the ring `to`: the vertex of each end, and the square of the length of the bridge.
#[derive(Clone, Copy)]
struct Bridge {
    length: i64,
    hole: usize,
    hole_at: usize,
    to: usize,
    to_at: usize,
}

/// A closed ring of points in the shares of the box; the first point is not repeated at the end.
pub type Ring = Vec<(f64, f64)>;

/// A point in units of the fourth decimal: the geometry of the bridges is exact in whole numbers.
type Point4 = (i64, i64);

fn number_at(row: &Row, name: &str) -> Result<f64, String> {
    row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).ok_or_else(|| format!("a row with no {name}"))
}

/// The polygons of a downloaded master, in the paint order from the bottom. Anything else in the art is refused, so that nothing is lost without a word.
pub fn polygons_of(master: &Master) -> Result<Vec<Polygon>, String> {
    let name = master.name.as_deref().unwrap_or("");
    let group: &Shape = master.shapes.iter().next().ok_or_else(|| format!("{name}: no shape"))?;
    group
        .children
        .iter()
        .map(|member| {
            let colour = member
                .sheet
                .cell("FillForegnd")
                .and_then(|c| c.value.as_ref())
                .map(|v| v.text().to_owned())
                .ok_or_else(|| format!("{name}: a member with no colour"))?;
            for frame in ["Width", "Height"] {
                let value = member.sheet.cell(frame).and_then(|c| c.value.as_ref()).and_then(Value::number);
                if value != Some(1.0) {
                    return Err(format!("{name}: a member whose {frame} is not the box's"));
                }
            }
            let geometry: Vec<&Arc<Section>> = member.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
            let [section] = geometry.as_slice() else { return Err(format!("{name}: a member of {} sections", geometry.len())) };
            let mut ring: Ring = Vec::new();
            for (at, row) in section.rows.iter().enumerate() {
                match (at, row.row_type.as_deref()) {
                    (0, Some("RelMoveTo")) | (_, Some("RelLineTo")) => ring.push((number_at(row, "X")?, number_at(row, "Y")?)),
                    (_, other) => return Err(format!("{name}: a row of type {other:?}")),
                }
            }
            if ring.len() < 4 || ring.first() != ring.last() {
                return Err(format!("{name}: a polygon that is not closed"));
            }
            ring.pop();
            Ok(Polygon { colour, ring })
        })
        .collect()
}

/// The runs of polygons of one colour that follow each other.
fn runs(polygons: &[Polygon]) -> Vec<(&str, Vec<&Ring>)> {
    let mut out: Vec<(&str, Vec<&Ring>)> = Vec::new();
    for polygon in polygons {
        match out.last_mut() {
            Some((colour, rings)) if *colour == polygon.colour => rings.push(&polygon.ring),
            _ => out.push((&polygon.colour, vec![&polygon.ring])),
        }
    }
    out
}

fn path_of(ring: &Ring) -> BezPath {
    let at = |(x, y): (f64, f64)| Point::new(x * UNION_SCALE, y * UNION_SCALE);
    let mut path = BezPath::new();
    if let Some((first, rest)) = ring.split_first() {
        path.move_to(at(*first));
        for point in rest {
            path.line_to(at(*point));
        }
        path.close_path();
    }
    path
}

/// The rings of a union's path. A union of polygons has only straight sides: a curve would mean that the union changed the art.
fn rings_of(path: &BezPath) -> Result<Vec<Ring>, String> {
    let mut out: Vec<Ring> = Vec::new();
    let mut ring: Ring = Vec::new();
    let share = |p: Point| (p.x / UNION_SCALE, p.y / UNION_SCALE);
    for element in path.elements() {
        match element {
            PathEl::MoveTo(p) => {
                out.push(std::mem::take(&mut ring));
                ring.push(share(*p));
            }
            PathEl::LineTo(p) => ring.push(share(*p)),
            PathEl::ClosePath => out.push(std::mem::take(&mut ring)),
            other => return Err(format!("the union made a curve: {other:?}")),
        }
    }
    out.push(ring);
    out.retain(|r| !r.is_empty());
    Ok(out)
}

/// The union of the polygons of one run, each filled by the odd-crossings rule, as its outlines (outer ones and holes, which no longer cross).
fn unite(rings: &[&Ring]) -> Result<Vec<Ring>, String> {
    if let [one] = rings {
        // One polygon alone is its own union.
        return Ok(vec![(*one).clone()]);
    }
    let paths: Vec<PathData> = rings.iter().map(|r| PathData::from_bezpath(&path_of(r))).collect();
    let refs: Vec<(&PathData, FillRule)> = paths.iter().map(|p| (p, FillRule::EvenOdd)).collect();
    let united = try_unite_all_with(&refs, UNION_PRECISION).map_err(|e| format!("the union: {e}"))?;
    rings_of(&united.to_bezpath())
}

/// A number of a share at four decimals, as the file holds it.
pub fn text_of(value: f64) -> String {
    let mut text = format!("{value:.*}", DECIMALS as usize);
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if text == "-0" {
        text = "0".to_owned();
    }
    text
}

/// A ring at four decimals, with the points the rounding made one taken once. `None` for a ring that the rounding leaves with no area.
fn rounded(ring: &Ring) -> Option<Ring> {
    let factor = 10_f64.powi(DECIMALS);
    let round = |v: f64| (v * factor).round() / factor;
    let mut out: Ring = Vec::with_capacity(ring.len());
    for &(x, y) in ring {
        let p = (round(x), round(y));
        if out.last() != Some(&p) {
            out.push(p);
        }
    }
    while out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    (out.len() >= 3).then_some(out)
}

/// The colour and the outlines of each run of one colour, united and written at four decimals: what the sections are made from.
pub fn united_rings(polygons: &[Polygon]) -> Result<Vec<(String, Vec<Ring>)>, String> {
    runs(polygons).into_iter().map(|(colour, rings)| Ok((colour.to_owned(), unite(&rings)?.iter().filter_map(rounded).collect()))).collect()
}

/// The areas a plant draws, in the paint order from the bottom.
pub fn areas(polygons: &[Polygon], form: Form) -> Result<Vec<Area>, String> {
    let mut out = Vec::new();
    let mut push = |colour: &str, paths: Vec<Ring>| {
        for chunk in paths.chunks(MOST_SECTIONS) {
            out.push(Area { colour: colour.to_owned(), sections: chunk.to_vec() });
        }
    };
    match form {
        Form::PerPolygon => {
            for polygon in polygons {
                push(&polygon.colour, rounded(&polygon.ring).into_iter().collect());
            }
        }
        Form::Packed => {
            for (colour, rings) in runs(polygons) {
                push(colour, rings.into_iter().filter_map(rounded).collect());
            }
        }
        Form::United => {
            for (colour, rings) in united_rings(polygons)? {
                push(&colour, join_holes(&rings)?);
            }
        }
    }
    Ok(out)
}

fn share_cell(value: f64) -> Cell {
    Cell::constant(Value::from_text(&text_of(value)))
}

fn row(ix: u32, kind: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell);
    }
    Arc::new(row)
}

/// The rows of one section, from row 1: **the row form of the art, one `RelMoveTo` and one `PolylineTo`** (design, "The outlines"), the one place that knows it. The
/// `PolylineTo` ends where it started, written as a share of the box in a formula so that the outline follows the size of the member, and its `A` cell is a constant of
/// shares.
pub fn rows_of(path: &Ring) -> Option<[Arc<Row>; 2]> {
    let (&start, rest) = path.split_first()?;
    let mut constructor = String::from("POLYLINE(0,0");
    for (x, y) in rest {
        constructor.push(',');
        constructor.push_str(&text_of(*x));
        constructor.push(',');
        constructor.push_str(&text_of(*y));
    }
    constructor.push(')');
    let end = |of: &str, share: f64| Cell::with_formula(&format!("{of}*{}", text_of(share)), None);
    Some([
        row(1, "RelMoveTo", vec![("X", share_cell(start.0)), ("Y", share_cell(start.1))]),
        row(
            2,
            "PolylineTo",
            vec![
                ("X", end("Width", start.0)),
                ("Y", end("Height", start.1)),
                ("A", Cell::constant(Value::from_text(&constructor)).with_unit("POLYLINE")),
            ],
        ),
    ])
}

/// The `Geometry` sections of an area.
pub fn sections_of(area: &Area) -> Vec<Arc<Section>> {
    area.sections
        .iter()
        .enumerate()
        .map(|(at, path)| {
            let mut section = Section::new("Geometry", Some(u32::try_from(at).expect("few sections")));
            section.cells.insert(CellName::new("NoLine"), Cell::constant(Value::from_text("1")));
            for made in rows_of(path).into_iter().flatten() {
                section.append_row(made);
            }
            Arc::new(section)
        })
        .collect()
}

#[expect(clippy::cast_possible_truncation, reason = "a share of the box lies in 0 to 1, so its ten-thousandths fit i64")]
fn units(ring: &Ring) -> Vec<Point4> {
    let factor = 10_f64.powi(DECIMALS);
    ring.iter().map(|(x, y)| ((x * factor).round() as i64, (y * factor).round() as i64)).collect()
}

#[expect(clippy::cast_precision_loss, reason = "a share in ten-thousandths is a small coordinate, exact in f64")]
fn shares(path: &[Point4]) -> Ring {
    let factor = 10_f64.powi(DECIMALS);
    path.iter().map(|(x, y)| (*x as f64 / factor, *y as f64 / factor)).collect()
}

/// Whether the point, given as twice itself (so that a middle is whole), is inside the ring by the odd-crossings rule.
fn contains_doubled(ring: &[Point4], twice: Point4) -> bool {
    let mut odd = false;
    for (i, a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let (ax, ay, bx, by) = (2 * a.0, 2 * a.1, 2 * b.0, 2 * b.1);
        if (ay > twice.1) != (by > twice.1) {
            // The crossing's x is ax + (bx - ax) * (y - ay) / (by - ay): compared with the point's by multiplying out.
            let left = i128::from(twice.0 - ax) * i128::from(by - ay);
            let right = i128::from(bx - ax) * i128::from(twice.1 - ay);
            if (by > ay && left < right) || (by < ay && left > right) {
                odd = !odd;
            }
        }
    }
    odd
}

fn turn(a: Point4, b: Point4, c: Point4) -> i128 {
    i128::from(b.0 - a.0) * i128::from(c.1 - a.1) - i128::from(b.1 - a.1) * i128::from(c.0 - a.0)
}

/// Whether `c` lies on the segment `a`-`b` and is neither end.
fn strictly_between(a: Point4, b: Point4, c: Point4) -> bool {
    c != a && c != b && turn(a, b, c) == 0 && (c.0 - a.0) * (c.0 - b.0) <= 0 && (c.1 - a.1) * (c.1 - b.1) <= 0
}

/// Whether the segment `p`-`q` runs inside the filled part of `rings`: it crosses no edge, passes through no vertex, and its middle is filled.
fn bridge_fits(rings: &[Vec<Point4>], p: Point4, q: Point4) -> bool {
    if p == q {
        return true;
    }
    for ring in rings {
        for (i, &c) in ring.iter().enumerate() {
            let d = ring[(i + 1) % ring.len()];
            if strictly_between(p, q, c) {
                return false;
            }
            let (one, two) = (turn(p, q, c).signum(), turn(p, q, d).signum());
            let (three, four) = (turn(c, d, p).signum(), turn(c, d, q).signum());
            if one * two < 0 && three * four < 0 {
                return false;
            }
        }
    }
    let middle = (p.0 + q.0, p.1 + q.1);
    rings.iter().filter(|ring| contains_doubled(ring, middle)).count() % 2 == 1
}

/// The shortest bridge from ring `hole` to ring `to` that runs inside the fill and is shorter than `than`.
fn shortest(rings: &[Vec<Point4>], hole: usize, to: usize, than: i64) -> Option<Bridge> {
    let mut pairs: Vec<(i64, usize, usize)> = Vec::new();
    for (i, p) in rings[hole].iter().enumerate() {
        for (j, q) in rings[to].iter().enumerate() {
            let length = (p.0 - q.0) * (p.0 - q.0) + (p.1 - q.1) * (p.1 - q.1);
            if length < than {
                pairs.push((length, i, j));
            }
        }
    }
    pairs.sort_unstable();
    pairs.into_iter().find(|&(_, i, j)| bridge_fits(rings, rings[hole][i], rings[to][j])).map(|(length, hole_at, to_at)| Bridge {
        length,
        hole,
        hole_at,
        to,
        to_at,
    })
}

/// Walks ring `ring` from its vertex `from` round to it again, going out to each ring that hangs from a vertex and back.
fn walk(rings: &[Vec<Point4>], hung: &[Vec<Bridge>], ring: usize, from: usize, path: &mut Vec<Point4>) {
    let count = rings[ring].len();
    for step in 0..count {
        let at = (from + step) % count;
        path.push(rings[ring][at]);
        for bridge in hung[ring].iter().filter(|b| b.to_at == at) {
            walk(rings, hung, bridge.hole, bridge.hole_at, path);
            path.push(rings[ring][at]);
        }
    }
    path.push(rings[ring][from]);
}

/// One path of an outer ring (`group[0]`) and its holes, each hole hung by the shortest bridge that runs inside the fill from the outline or from a hole already hung.
fn one_path(group: &[Vec<Point4>]) -> Result<Vec<Point4>, String> {
    let mut hung: Vec<Vec<Bridge>> = vec![Vec::new(); group.len()];
    let mut joined = vec![0_usize];
    let mut waiting: Vec<(usize, Option<Bridge>)> = (1..group.len()).map(|hole| (hole, shortest(group, hole, 0, i64::MAX))).collect();
    while !waiting.is_empty() {
        let at = waiting
            .iter()
            .enumerate()
            .filter_map(|(at, (_, best))| best.map(|b| (b.length, at)))
            .min()
            .map(|(_, at)| at)
            .ok_or("a hole that no bridge inside the fill reaches")?;
        let (hole, best) = waiting.swap_remove(at);
        let bridge = best.ok_or("a hole with no bridge")?;
        hung[bridge.to].push(bridge);
        joined.push(hole);
        for (other, best) in &mut waiting {
            if let Some(shorter) = shortest(group, *other, hole, best.map_or(i64::MAX, |b| b.length)) {
                *best = Some(shorter);
            }
        }
    }
    let mut path = Vec::new();
    walk(group, &hung, 0, 0, &mut path);
    // The last point is the first again, and a bridge of no length repeats a point.
    path.dedup();
    while path.len() > 1 && path.first() == path.last() {
        path.pop();
    }
    Ok(path)
}

/// The paths of the sections of an area, from its united rings: one for each outer ring, in their order, with its holes joined to it ([`one_path`]). A ring inside a hole is an
/// outer ring of its own.
pub fn join_holes(rings: &[Ring]) -> Result<Vec<Ring>, String> {
    let all: Vec<Vec<Point4>> = rings.iter().map(units).collect();
    // How many other rings hold each ring: the middle of its first edge tells.
    let holders: Vec<Vec<usize>> = all
        .iter()
        .enumerate()
        .map(|(i, ring)| {
            let middle = (ring[0].0 + ring[1].0, ring[0].1 + ring[1].1);
            (0..all.len()).filter(|&j| j != i && contains_doubled(&all[j], middle)).collect()
        })
        .collect();
    (0..all.len())
        .filter(|&i| holders[i].len().is_multiple_of(2))
        .map(|outer| {
            let mut group = vec![all[outer].clone()];
            group.extend(
                (0..all.len()).filter(|&h| holders[h].len() == holders[outer].len() + 1 && holders[h].contains(&outer)).map(|h| all[h].clone()),
            );
            Ok(shares(&one_path(&group)?))
        })
        .collect()
}
