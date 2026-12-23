//! **Which real outlines of polylines a save writes**. A read keeps at most [`Limits::max_items`] items of a drawing, and each point of a path is a row and two cells of the model
//! it makes, with their formulas. A drawing with outlines of hundreds of thousands of points written as paths is a file the writer cannot read back, so the save would be refused, where the shapes
//! written as rectangles (as they were before `PolylineTo` rows were written) save. So the shapes get their real outlines in the order of the pages until the room for points is used, and the ones
//! after it are written as rectangles with their own outlines carried in DiaCraft's data. A drawing with no `PolylineTo` row is written as it was.
//!
//! **Two steps, so that an ordinary save pays nothing.** A drawing that is well within a read by a pessimistic count ([`surely_fits`]) is written once, every outline real. Only a drawing above
//! that is measured: written once with every polyline outline a rectangle, that file read, and written again with the outlines that fit beside what the read took ([`past_the_room`]). A read that refuses
//! the real outlines all the same, or a limit of the save met in writing them ([`past_what_a_save_may_take`]), gives the rectangles, which is the file the writer made before it wrote `PolylineTo` rows.

mod share_texts;

use std::collections::HashSet;

use diacraft_doc::{Cell, Document, Row, Shape, Sheet};
use diacraft_geom::Polyline as Vertices;

use crate::read::{ITEM_BYTES, ITEMS_PER_CELL, cost};
use crate::write::{PAST_A_LIMIT, WALK_BYTES, WriteError, WriteWork};
use crate::{Form, LimitKind, Limits, WriteOptions, index};
use share_texts::ShareTexts;

/// What a read charges for one point of a path beside its formulas: the row it makes and its two cells (`read::cost::ROW` and twice `read::ITEMS_PER_CELL`: 21 and 8, the 29 the reader's refusal
/// words give). The figure is the reader's own, so that the two cannot drift apart. The two formulas add nothing where the read keeps their texts, and 18 where it does not, 22 below 0
/// ([`ShareTexts`]): a plan of a hundred kinds of crops takes 39 to 42 items a point.
pub(crate) const ITEMS_PER_POINT: usize = cost::ROW + 2 * ITEMS_PER_CELL;

/// What a read charges for the text of a point in the path, whose bytes the outline is told by (`read::kept::outputs`): about half an item for numbers of two decimals.
const TEXT_OF_A_POINT: usize = 1;

/// What a read charges for a `Geometry` section beside its rows: the section, and the cell that says it has no fill or no line.
const SECTION: usize = cost::SECTION + cost::SECTION_CELLS + ITEMS_PER_CELL;

/// The items of the rectangle a shape is written as in place of its outline: a section with a move, three lines and the line that closes it. The file of outlines does not have them.
const STAND_IN: usize = cost::SECTION + 5 * ITEMS_PER_POINT;

/// The room kept for what a read of a real file takes beyond the file of rectangles and its path points: a sixty-fourth of the items a read may take.
const MARGIN_PART: usize = 64;

/// **How many times the model's own figures ([`model_items`]) the cheap count takes a read of the drawing for.** A read of the file of rectangles of drawings of the stencils' crops takes 2.85 to 3.18
/// times the figures (100 fruit trees 2.85, 100 of Curly Endive, the densest crop, 2.91, 100 vegetables of every kind 3.00, 100 of Bibb Lettuce 3.18), their formulas charged by their parse and their
/// data read back beside their paths. The sixteenth [`surely_fits`] leaves holds the rest; a file it is wrong of is measured after all, when its read is refused.
const SURELY_TIMES: usize = 3;

/// A shape with a polyline outline: its page's place in the document, its `ID`, and the items a read takes for its outline more than for a rectangle.
pub(crate) type Polyline = (usize, u32, usize);

/// The shapes with `PolylineTo` rows, pages in order, each page's shapes in order and a group before its members: the order a save writes them in, and a read
/// meets their texts in.
pub(crate) fn polylines(doc: &Document) -> Vec<Polyline> {
    let mut shapes: Vec<Polyline> = Vec::new();
    let mut texts = ShareTexts::default();
    for (page_at, page) in doc.pages.iter().enumerate() {
        let mut stack: Vec<&Shape> = page.shapes.iter().rev().map(|s| &**s).collect();
        while let Some(shape) = stack.pop() {
            if let Some(items) = path_items(&shape.sheet, &mut texts) {
                shapes.push((page_at, shape.id, items));
            }
            stack.extend(shape.children.iter().rev().map(|s| &**s));
        }
    }
    shapes
}

/// The cheap, pessimistic count: whether the points of `shapes` and [`SURELY_TIMES`] times the drawing's figures are within the items a read may take, less a sixteenth.
pub(crate) fn surely_fits(doc: &Document, shapes: &[Polyline], limits: &Limits) -> bool {
    let outlines = shapes.iter().map(|s| s.2).fold(0, usize::saturating_add);
    let need = outlines.saturating_add(model_items(doc).saturating_mul(SURELY_TIMES));
    need <= limits.max_items.saturating_sub(limits.max_items / 16)
}

/// The shapes of `shapes` whose outlines are past a read of the file, where a read of the same drawing with every polyline outline a rectangle took `rectangles` items. None is when all of them fit
/// what that read left; where they do not, a margin is kept of it ([`MARGIN_PART`]) and the outlines past the rest are the ones.
pub(crate) fn past_the_room(shapes: &[Polyline], limits: &Limits, rectangles: u64) -> HashSet<(usize, u32)> {
    let left = limits.max_items.saturating_sub(usize::try_from(rectangles).unwrap_or(usize::MAX));
    let over = past(shapes, left);
    if over.is_empty() { over } else { past(shapes, left.saturating_sub(limits.max_items / MARGIN_PART)) }
}

/// The shapes of `shapes`, by page place and `ID`, whose outlines are past `room` items for their points: in order, one past the room closes it, so that a small shape after a big one does not
/// take what is left and the choice is plain.
pub(crate) fn past(shapes: &[Polyline], mut room: usize) -> HashSet<(usize, u32)> {
    let mut over = HashSet::new();
    for &(page_at, id, need) in shapes {
        if over.is_empty() && need <= room {
            room -= need;
        } else {
            over.insert((page_at, id));
        }
    }
    over
}

/// What a read of `bytes`, the file of rectangles, takes of the items, to find the room for points. The read is held as the other reads of what a save makes are: it is not made when the file is past
/// a fifth of the memory a save may hold (the figure of the model writer's read of its first pass) or the bytes a save may scan are used up; it is charged to those bytes before it starts; and it is
/// kept within what the write left of that memory beside the file ([`measuring_limits`]). `None` when it is not made or refuses the file: the file of rectangles is then the save.
pub(crate) fn items_of_a_read(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Option<u64> {
    let len = bytes.len() as u64;
    if len.saturating_mul(5) > limits.max_write_memory {
        return None;
    }
    work.charge_scan(bytes.len(), limits).ok()?;
    let held = measuring_limits(bytes, work.memory_room.checked_sub(len)?, limits, work)?;
    work.outline_reads = work.outline_reads.saturating_add(1);
    crate::read::read(bytes, &held).ok().map(|(_, report)| report.work.items)
}

/// The limits of the read that measures `bytes`, with `room` bytes of memory for all it holds at once ([`read_limits`]). The parts it inflates and the other files are held whole, whatever the media
/// budget, since a read inflates every picture the drawing names before it looks at that budget (`package::Inflate`). A flat drawing is one part, with its pictures in it, and its pictures are decoded
/// within the budget. `None` when the parts and pictures are past the room, or the package does not open.
fn measuring_limits(bytes: &[u8], room: u64, limits: &Limits, work: &mut WriteWork) -> Option<Limits> {
    let (parts, pictures) = if Form::of(bytes) == Form::Flat {
        (bytes.len() as u64, (bytes.len() as u64).min(limits.max_media_bytes))
    } else {
        let opened = crate::package::open(bytes, limits, &mut work.package).ok()?;
        opened.archive.entries().iter().filter(|e| !e.folder).fold((0u64, 0u64), |(parts, pictures), e| {
            if e.name.ends_with(".xml") { (parts.saturating_add(e.size), pictures) } else { (parts, pictures.saturating_add(e.size)) }
        })
    };
    let held = read_limits(parts.saturating_add(pictures), room, limits)?;
    Some(Limits { max_media_bytes: pictures.min(limits.max_media_bytes), ..held })
}

/// What a read is held to with `room` bytes of memory, `held` of them taken by the parts and the pictures it inflates. The parsed tree has what it may take at the reader's own cap, and at most half
/// of the rest; the model has what is left. Equal thirds would leave a model of the largest drawings no room, with a third held for pictures they do not have. `None` when what it inflates is past the
/// room.
pub(crate) fn read_limits(held: u64, room: u64, limits: &Limits) -> Option<Limits> {
    let rest = room.checked_sub(held)?;
    let tree = (limits.max_read_xml_nodes as u64).saturating_mul(index::TREE_NODE_BYTES).min(rest / 2);
    let count = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
    Some(Limits {
        max_items: limits.max_items.min(count((rest - tree) / index::ITEM_BYTES)),
        max_read_xml_nodes: limits.max_read_xml_nodes.min(count(tree / index::TREE_NODE_BYTES)),
        ..limits.clone()
    })
}

/// The options of the write after the measure: the rectangles it made stay held beside it (their bytes, and for each shape what a save holds for a shape element), so it may hold that much less.
pub(crate) fn beside(options: &WriteOptions, bytes: usize, shapes: u64) -> WriteOptions {
    let held = (bytes as u64).saturating_add(shapes.saturating_mul(WALK_BYTES));
    let limits = Limits { max_write_memory: options.limits.max_write_memory.saturating_sub(held), ..options.limits.clone() };
    WriteOptions { limits, ..options.clone() }
}

/// Whether a write with real outlines was refused for what a save may take: one of its limits, also as a check of the bytes made says it, or a file of more items than a read keeps.
pub(crate) fn past_what_a_save_may_take(e: &WriteError) -> bool {
    matches!(e, WriteError::Limit { .. }) || matches!(e, WriteError::SelfCheck(why) if why.contains(PAST_A_LIMIT)) || items_refusal(e)
}

/// Whether a save was refused because the file it made takes more items than a read may: the read back says so in its words, and the model writer's own base in its.
pub(crate) fn items_refusal(e: &WriteError) -> bool {
    let words = LimitKind::Items.what();
    match e {
        WriteError::Limit { what, .. } => *what == words,
        WriteError::SelfCheck(why) => why.contains(words),
        _ => false,
    }
}

/// The items a read takes for the path of a shape with `PolylineTo` rows, more than for the rectangle that stands for it ([`STAND_IN`]): each section of its `Geometry`, all of which the rectangle
/// stands for, and a point for each vertex of a constructor and for the end of each row. `None` for a shape with no such row. A row the writer refuses for its constructor has no vertices in the file.
fn path_items(sheet: &Sheet, texts: &mut ShareTexts) -> Option<usize> {
    let is_polyline = |row: &Row| row.row_type.as_deref() == Some("PolylineTo");
    let sections = || sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    let rows = || sections().flat_map(|s| s.rows.iter());
    if !rows().any(|row| is_polyline(row)) {
        return None;
    }
    let size = ["Width", "Height"].map(|name| number(sheet.cell(name)).filter(|v| *v > 0.0));
    let mut items = sections().count().saturating_mul(SECTION);
    for row in rows() {
        if is_polyline(row) {
            let text = row.cells.get("A").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
            if let Ok(line) = Vertices::from_text(text) {
                let shares = [line.x_is_share, line.y_is_share];
                items = line.points.iter().map(|&(x, y)| point_items([Some(x), Some(y)], shares, size, texts)).fold(items, usize::saturating_add);
            }
        } else {
            // What a curve has beside its end: cells whose formulas are not known.
            let more = row.cells.len().saturating_sub(2);
            items = items.saturating_add(more.saturating_mul(ITEMS_PER_CELL + texts.items(false, None)));
        }
        let shares = [row.row_type.as_deref().is_some_and(|t| t.starts_with("Rel")); 2];
        items = items.saturating_add(point_items([number(row.cells.get("X")), number(row.cells.get("Y"))], shares, size, texts));
    }
    Some(items.saturating_sub(STAND_IN))
}

/// The items of one point: its row, its cells and its text, and the formula of each coordinate, a share of the frame's `size` along its axis where `shares` says so and else a length.
fn point_items(at: [Option<f64>; 2], shares: [bool; 2], size: [Option<f64>; 2], texts: &mut ShareTexts) -> usize {
    let mut items = ITEMS_PER_POINT + TEXT_OF_A_POINT;
    for (upright, ((v, is_share), extent)) in [false, true].into_iter().zip(at.into_iter().zip(shares).zip(size)) {
        // A coordinate of 0 is at 0 of any size.
        let share = v.and_then(|v| if is_share || v == 0.0 { Some(v) } else { extent.map(|extent| v / extent) });
        items = items.saturating_add(texts.items(upright, share));
    }
    items
}

fn number(cell: Option<&Cell>) -> Option<f64> {
    cell?.value.as_ref()?.number().filter(|v| v.is_finite())
}

/// What the model holds, each thing at what the reader charges for it, from the figures the save counts by ([`crate::figures`]).
fn model_items(doc: &Document) -> usize {
    let figures = crate::figures::of(doc);
    let items = |n: u64, each: usize| usize::try_from(n).unwrap_or(usize::MAX).saturating_mul(each);
    let text = usize::try_from(figures.text_bytes).map_or(usize::MAX, cost::text) / ITEM_BYTES;
    items(figures.cells, ITEMS_PER_CELL)
        .saturating_add(items(figures.shapes, cost::SHAPE))
        .saturating_add(items(figures.nodes, cost::ROW))
        .saturating_add(text)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/budget/tests.rs"]
mod tests;
