//! A group that draws in front of its members: its own cell is a `group;`, and its outline and words are one more
//! child cell after them, which the reader takes back as the group's own. And the cells of a list of shapes, in writing order, which a copy and a save write
//! alike.

use std::collections::HashMap;

use diacraft_doc::{CellAddr, Shape, ShapeType};
use diacraft_geom::kurbo::Rect;
use diacraft_mxfile::write::{Cell, Shape as Kind};
use diacraft_mxfile::write_file::FileCell;

use super::outline::{self, RowBudget};
use super::shape::{Mapper, Node};
use super::stacking::{self, MOST_PAIRS};
use super::tied;
use crate::draw::Problem;
use crate::draw::route::P;

/// The keys of a group's cell that stay on its own cell, which holds its connection points and protection.
const OWN_KEYS: [&str; 8] = ["points", "locked", "movable", "resizable", "rotatable", "deletable", "editable", "aspect"];

/// The keys of its place that both cells have: its turn and its flips.
const BOTH_KEYS: [&str; 4] = ["direction", "rotation", "flipH", "flipV"];

/// One cell to write, in writing order.
pub(super) enum Entry {
    /// A shape: its id and its parent's, and whether its outline and words go to a front cell.
    Shape { node: Node, id: String, parent: String, fronted: bool },
    /// The front cell of the latest fronted group whose members are all written.
    Front,
}

/// Which groups of a drawing get a front cell, within its budgets of rows read and of boxes compared.
pub(super) struct Fronts {
    rows: RowBudget,
    pairs: usize,
}

impl Fronts {
    pub(super) fn new() -> Fronts {
        Fronts { rows: RowBudget::new(outline::DRAWING_ROWS), pairs: MOST_PAIRS }
    }

    /// Whether the group of `node` draws its outline or its words over one of the members written with it. Past the budget of boxes compared, it is taken to.
    pub(super) fn needed(&mut self, mapper: &Mapper<'_, '_>, node: &Node, shape: &Shape) -> bool {
        if shape.kind != ShapeType::Group || !draws_in_front(mapper, node) {
            return false;
        }
        let members = stacking::members_written(mapper, node, shape);
        if members.is_empty() {
            return false;
        }
        let mut own = Vec::new();
        if tied::draws_a_figure(mapper, &node.sheet()) {
            stacking::figure_boxes(mapper, node, shape, &self.rows, &mut own);
        }
        own.extend(stacking::words_box(mapper, node));
        !own.is_empty() && self.lies_over_one(mapper, members, &own)
    }

    /// Whether a box of `own` shares a point with a box of one of `members` or of what is in them.
    fn lies_over_one(&mut self, mapper: &Mapper<'_, '_>, members: Vec<Node>, own: &[Rect]) -> bool {
        let mut waiting = members;
        let mut boxes = Vec::new();
        while let Some(node) = waiting.pop() {
            let Some(shape) = mapper.reader.resolver().shape(node.at()) else { continue };
            if shape.del || shape.kind == ShapeType::Guide {
                continue;
            }
            boxes.clear();
            stacking::boxes_of(mapper, &node, shape, &self.rows, &mut boxes);
            for &one in own {
                for &other in &boxes {
                    let Some(left) = self.pairs.checked_sub(1) else { return true };
                    self.pairs = left;
                    if stacking::share(one, other) {
                        return true;
                    }
                }
            }
            waiting.extend(stacking::members_written(mapper, &node, shape));
        }
        false
    }
}

/// Whether the shape of `node` draws its own outline and words after its members: `DisplayMode` 2, its own or inherited, which is what a shape with none has.
fn draws_in_front(mapper: &Mapper<'_, '_>, node: &Node) -> bool {
    let (sheet, addr) = (node.sheet(), CellAddr::direct("DisplayMode"));
    !mapper.reader.is_set(&sheet, &addr) || mapper.reader.addr_number(&sheet, &addr) >= 1.5
}

/// Takes the outline and the words of the group's cell `own` onto a front cell, which is given: the group's cell stays a `group;` that holds its place, turn, flips, data,
/// link, connection points and protection.
pub(super) fn split(own: &mut Cell) -> Cell {
    let (width, height) = match own.shape {
        Kind::Vertex { width, height, .. } => (width, height),
        _ => (0.0, 0.0),
    };
    let mut front = Cell {
        id: format!("{}_front", own.id),
        parent: own.id.clone(),
        label: std::mem::take(&mut own.label),
        style: Vec::new(),
        link: None,
        shape: Kind::Front { width, height },
    };
    let mut kept = vec![("group", String::new())];
    for (key, value) in std::mem::take(&mut own.style) {
        if OWN_KEYS.contains(&key) {
            kept.push((key, value));
            continue;
        }
        if BOTH_KEYS.contains(&key) {
            kept.push((key, value.clone()));
        }
        front.style.push((key, value));
    }
    own.style = kept;
    front
}

/// The cells of `entries`, each shape's place measured from its parent's corner. Only the glue rows of connectors that are written are kept.
pub(super) fn cells(mapper: &mut Mapper<'_, '_>, entries: Vec<Entry>) -> Result<Vec<FileCell>, Problem> {
    mapper.glue.retain(|from, _| mapper.ids.contains_key(from));
    let mut origins: HashMap<String, P> = HashMap::new();
    let mut cells = tied::Cells::default();
    // The front cells of the groups whose members are being written.
    let mut fronts: Vec<FileCell> = Vec::new();
    for entry in entries {
        let Entry::Shape { node, id, parent, fronted } = entry else {
            if let Some(front) = fronts.pop() {
                cells.push(front, None);
            }
            continue;
        };
        let origin = origins.get(&parent).copied().unwrap_or((0.0, 0.0));
        let (cell, second) = mapper.cell(&node, id, parent, origin, fronted)?;
        if let Kind::Vertex { x, y, .. } = &cell.cell.shape {
            origins.insert(cell.cell.id.clone(), (origin.0 + x, origin.1 + y));
        }
        if fronted {
            fronts.extend(second);
            cells.push(cell, None);
        } else {
            cells.push(cell, second);
        }
    }
    Ok(cells.finish())
}
