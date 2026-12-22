//! Owner-local text labels that move with their owner.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use diacraft_calc::Budget;
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Shape, ShapeRef, SheetRef};

use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan;

/// What the connections of the page say of the owners whose labels move: the sheets to look at, each owner's ends, and the owners with a connection the pin is not on.
struct References {
    wanted: HashSet<u32>,
    endpoints: BTreeMap<(u32, bool), Option<u32>>,
    uncertain: HashSet<u32>,
}

struct PathMoves<'a> {
    moves: BTreeMap<&'a [u32], Option<P>>,
    depths: BTreeSet<usize>,
    levels: u64,
}

impl<'a> PathMoves<'a> {
    fn of(paths: &'a [(u32, ShapeRef, P)]) -> PathMoves<'a> {
        let mut moves: BTreeMap<&'a [u32], Option<P>> = BTreeMap::new();
        for (_, at, delta) in paths {
            if *delta != (0., 0.) {
                moves.entry(at.path.as_slice()).and_modify(|d| *d = None).or_insert(Some(*delta));
            }
        }
        let depths: BTreeSet<usize> = moves.keys().map(|path| path.len()).collect();
        let levels = u64::from(moves.len().max(1).ilog2()) + 1;
        PathMoves { moves, depths, levels }
    }

    fn total(&self, at: &ShapeRef, work: &mut u64) -> Result<Option<P>, Problem> {
        if at.path.len() > MAX_SHAPE_DEPTH {
            return Ok(None);
        }
        let mut delta = (0., 0.);
        // Only prefixes at depths that actually moved can contribute a translation.
        for &n in self.depths.range(..=at.path.len()) {
            *work = work.checked_sub(n as u64 * self.levels * 8).ok_or_else(|| Problem::failed("too many label movement references"))?;
            let Some(prefix) = at.path.get(..n) else {
                return Ok(None);
            };
            if let Some(d) = self.moves.get(prefix) {
                let Some(d) = d else {
                    return Ok(None);
                };
                delta.0 += d.0;
                delta.1 += d.1;
            }
        }
        Ok(Some(delta))
    }
}

// Owner-local text pins already receive the owner's translation through PAR. Writing
// them as well would detach the label. Generic formulas and explicit label-only moves
// keep their existing write semantics.
pub(super) fn co_moved_labels(doc: &Document, page: u32, paths: &[(u32, ShapeRef, P)]) -> Result<HashSet<usize>, Problem> {
    let mut work = Budget::DEFAULT_STEPS;
    let mut candidates = Vec::new();
    for (i, (_, at, _)) in paths.iter().enumerate() {
        if let Some(shape) = doc.shape(at)
            && let Some(owner) = local_label_owner(shape, &mut work)?
        {
            candidates.push((i, owner));
        }
    }
    if candidates.is_empty() {
        return Ok(HashSet::new());
    }
    let owner_ids: HashSet<u32> = candidates.iter().map(|(_, id)| *id).collect();
    let References { wanted, endpoints, uncertain } = label_references(doc, page, &owner_ids, &mut work)?;
    let owners = scan::find_named(doc, page, &wanted)?;
    let moves = PathMoves::of(paths);
    let mut carried = HashSet::new();
    let reader = Reader::new(doc);
    let same = |a: P, b: P| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
    for (i, owner_id) in candidates {
        let Some(owner) = owners.get(&owner_id) else {
            continue;
        };
        let Some((_, label, _)) = paths.get(i) else {
            continue;
        };
        let (Some(owner_delta), Some(label_delta)) = (moves.total(owner, &mut work)?, moves.total(label, &mut work)?) else {
            continue;
        };
        let follows = if reader.is_one_d(&SheetRef::Shape(owner.clone())) {
            if uncertain.contains(&owner_id) {
                continue;
            }
            let mut follows = true;
            for end in [false, true] {
                let delta = match endpoints.get(&(owner_id, end)) {
                    None => Some(owner_delta),
                    Some(Some(target)) => {
                        if let Some(target) = owners.get(target) {
                            moves.total(target, &mut work)?
                        } else {
                            None
                        }
                    }
                    Some(None) => None,
                };
                follows &= delta.is_some_and(|d| same(d, label_delta));
            }
            follows
        } else {
            same(owner_delta, label_delta)
        };
        if follows {
            carried.insert(i);
        }
    }
    Ok(carried)
}

fn label_references(doc: &Document, page: u32, owner_ids: &HashSet<u32>, work: &mut u64) -> Result<References, Problem> {
    let mut wanted = owner_ids.clone();
    let mut endpoints = BTreeMap::new();
    let mut uncertain = HashSet::new();
    if let Some(p) = doc.page(page) {
        for connection in p.connects.iter() {
            *work = work.checked_sub(1).ok_or_else(|| Problem::failed("too many label movement references"))?;
            if !owner_ids.contains(&connection.from_sheet) {
                continue;
            }
            let end = match connection.from_cell.as_deref() {
                Some("BeginX") => false,
                Some("EndX") => true,
                _ => {
                    uncertain.insert(connection.from_sheet);
                    continue;
                }
            };
            wanted.insert(connection.to_sheet);
            endpoints
                .entry((connection.from_sheet, end))
                .and_modify(|target| {
                    if *target != Some(connection.to_sheet) {
                        *target = None;
                    }
                })
                .or_insert(Some(connection.to_sheet));
        }
    }
    Ok(References { wanted, endpoints, uncertain })
}

// Recognize only small, paired owner-local geometry points, not arbitrary scalar
// references to an owner's pin. Every AST node is charged and the walk is iterative.
fn local_label_owner(shape: &Shape, work: &mut u64) -> Result<Option<u32>, Problem> {
    use diacraft_formula::{Expr, Qualifier};
    if shape.text.is_none() {
        return Ok(None);
    }
    let points = ["PinX", "PinY"].map(|key| {
        let cell = shape.sheet.cells.get(key)?;
        if cell.formula.text()?.len() > 2048 {
            return None;
        }
        super::super::lift::parent_coordinate_point(&cell.formula, key)
    });
    let [Some(x), Some(y)] = points else {
        return Ok(None);
    };
    let mut stack = vec![x];
    let mut nodes = 0;
    let mut owner = None;
    while let Some(e) = stack.pop() {
        *work = work.checked_sub(2).ok_or_else(|| Problem::failed("too many label movement references"))?;
        nodes += 1;
        if nodes > 128 {
            return Ok(None);
        }
        match e {
            Expr::Number(_) => {}
            Expr::Unary(_, e) => stack.push(e),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Call(c)
                if c.qualifiers.is_empty()
                    && ["PNT", "PNTX", "PNTY", "POINTALONGPATH", "ANGLEALONGPATH", "COS", "SIN"].iter().any(|name| c.is(name)) =>
            {
                if stack.len().saturating_add(c.args.len()) > 128 {
                    return Ok(None);
                }
                for arg in &c.args {
                    let Some(arg) = arg else {
                        return Ok(None);
                    };
                    stack.push(arg);
                }
            }
            Expr::Ref(r) => {
                let [Qualifier::Path(q)] = r.qualifiers.as_slice() else {
                    return Ok(None);
                };
                let [sheet, id] = q.as_slice() else {
                    return Ok(None);
                };
                if !sheet.name.eq_ignore_ascii_case("Sheet") || sheet.index.is_some() || id.index.is_some() {
                    return Ok(None);
                }
                let Ok(id) = id.name.parse::<u32>() else {
                    return Ok(None);
                };
                let geometry = match r.path.as_slice() {
                    [field] => field.index.is_none() && (field.name.eq_ignore_ascii_case("Width") || field.name.eq_ignore_ascii_case("Height")),
                    [section, field] => {
                        section.name.eq_ignore_ascii_case("Geometry1")
                            && section.index.is_none()
                            && field.name.eq_ignore_ascii_case("Path")
                            && field.index.is_none()
                    }
                    _ => false,
                };
                if !geometry || id == shape.id || owner.is_some_and(|old| old != id) {
                    return Ok(None);
                }
                owner = Some(id);
            }
            _ => return Ok(None),
        }
    }
    Ok(if x == y { owner } else { None })
}
