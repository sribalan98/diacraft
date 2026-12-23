use diacraft_doc::{CellName, RawAttrs, Sheet};

use super::*;
use crate::draw::{delete_shapes, move_shapes};
use crate::snap::guides::{guide_shape, move_guide};
use crate::tally::snap::{self, CELLS_WRITTEN, FOLLOWERS_READ, ROWS_READ, SHAPES_READ};

fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

/// A box 2 by 1 with its pin in its middle at (`x`, `y`), as a drop makes one (constants of its own).
fn box_shape(id: u32, (x, y): (f64, f64)) -> Arc<Shape> {
    let mut sheet = Sheet::default();
    for (name, v) in [("PinX", x), ("PinY", y), ("Width", 2.0), ("Height", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5)] {
        sheet.cells.insert(CellName::new(name), length(v));
    }
    Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(id) })
}

/// `n` rows between shapes that are not on the page, as a page of many connectors has.
fn other_rows(n: u32) -> Vec<Connect> {
    (0..n)
        .map(|i| Connect {
            from_sheet: 1_000_000 + i,
            from_cell: Some(Arc::from("BeginX")),
            from_part: Some(9),
            to_sheet: 2_000_000 + i,
            to_cell: Some(Arc::from("PinX")),
            to_part: Some(3),
            raw: RawAttrs::new(),
            ext: Default::default(),
            derived: false,
        })
        .collect()
}

fn page_with(shapes: Vec<Arc<Shape>>, rows: Vec<Connect>) -> Document {
    let mut doc = Document::new_blank();
    let p = page_mut(&mut doc, 1).unwrap();
    p.shapes = ShapeList::from_vec(shapes);
    p.connects = Connects::from_vec(rows);
    doc
}

/// An upright guide (`ID` 1) at x 3 and `n` boxes (`ID` 2 up) whose left edges are on it, one above another, and `extra` other rows.
fn on_one_guide(n: u32, extra: u32) -> Document {
    let mut shapes = vec![Arc::new(guide_shape(1, Axis::X, 3.0))];
    shapes.extend((0..n).map(|i| box_shape(i + 2, (4.0, 1.0 + 2.0 * f64::from(i)))));
    page_with(shapes, other_rows(extra))
}

fn upright(line: f64) -> Hold {
    Hold { guide: 1, axis: Axis::X, anchor: Anchor::Low, line }
}

fn pin(doc: &Document, id: u32) -> (f64, f64) {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    (reader.number(&sheet, "PinX"), reader.number(&sheet, "PinY"))
}

#[test]
fn holding_shapes_looks_at_each_shape_and_reads_the_rows_once_and_writes_eight_cells_each() {
    for n in [256_u32, 512] {
        let mut doc = on_one_guide(n, n);
        let ids: Vec<u32> = (2..n + 2).collect();
        snap::reset();
        let holding = hold_shapes(&mut doc, 1, &ids, &[upright(3.0)]).unwrap();
        let n = n as usize;
        assert_eq!((holding.held.len(), holding.written.len()), (n, n));
        assert_eq!(snap::get(&SHAPES_READ), n + 1, "each shape of the page is looked at once");
        assert_eq!(snap::get(&CELLS_WRITTEN), 8 * n, "six alignment cells and two pins for each");
        // The rows: one pass for the shapes' own (the `n` others), one to replace them, and one by the release of the recalculation (the others and the
        // `n` new ones), which finds every hold whole and releases nothing.
        assert_eq!(snap::get(&ROWS_READ), 2 * n + 2 * n);
        assert_eq!(doc.page(1).unwrap().connects.len(), 2 * n);
        // Held again where they are, nothing is written: the same passes over the shapes and the rows, and no cell.
        let before = doc.clone();
        snap::reset();
        let again = hold_shapes(&mut doc, 1, &ids, &[upright(3.0)]).unwrap();
        assert_eq!((again.held.len(), again.written.len()), (n, 0));
        assert_eq!((snap::get(&SHAPES_READ), snap::get(&ROWS_READ), snap::get(&CELLS_WRITTEN)), (n + 1, 2 * n, 0));
        assert_eq!(doc, before);
    }
}

#[test]
fn moving_a_guide_with_a_thousand_shapes_held_to_it_is_linear() {
    // The recalculation works out what names the guide and what reads those: four cells for each shape (its two guide cells and its pins).
    let (mut steps, mut lookups) = (Vec::new(), Vec::new());
    for n in [500_u32, 1_000] {
        let mut doc = on_one_guide(n, 0);
        let ids: Vec<u32> = (2..n + 2).collect();
        assert_eq!(hold_shapes(&mut doc, 1, &ids, &[upright(3.0)]).unwrap().held.len(), n as usize);
        snap::reset();
        diacraft_calc::work::reset();
        diacraft_doc::work::reset();
        crate::tally::draw::reset();
        assert!(move_guide(&mut doc, 1, 1, 5.0).unwrap());
        // The shapes visited to find shapes by their `ID`: the searches of `find_shape` and the walks that note many shapes at once (the shapes the guide
        // carries are in the edit's `touched`, and are looked for by every step of the settling).
        lookups.push(diacraft_doc::work::finds_visited() + crate::tally::draw::nodes_walked() as u64);
        for id in [2, n / 2, n + 1] {
            assert!((pin(&doc, id).0 - 6.0).abs() < 1e-9, "{id}: {:?}", pin(&doc, id));
        }
        // The guide's pin was written: the shapes it carries are found (one walk of the page) so that their connectors are routed again, and the
        // release reads the rows once and releases nothing.
        assert_eq!(snap::get(&ROWS_READ), n as usize);
        assert_eq!(snap::get(&SHAPES_READ), n as usize + 1);
        assert_eq!(snap::get(&CELLS_WRITTEN), 0);
        assert_eq!(diacraft_calc::work::commits(), 1, "one recalculation");
        steps.push(diacraft_calc::work::steps());
    }
    // Twice the shapes, twice the steps (to 10%), and at most 250 steps for each shape (205 measured: two calls of six arguments, two pins).
    assert!(steps[1] * 10 <= steps[0] * 22, "{steps:?}");
    assert!(steps[1] <= 250 * 1_000, "{steps:?}");
    // The lookups too: not one walk of the page for each shape the guide carries (1,003,003 visits for 1,000 shapes; the walk that finds
    // them is `SHAPES_READ` above).
    assert!(lookups[1] * 10 <= lookups[0] * 22, "{lookups:?}");
    // One walk of the page of 1,001 shapes, for the settling, and the search for the guide (1,002 measured): a shape looked up once is not looked for
    // again by a later step of the settling.
    assert!(lookups[1] <= 1_001 + 10, "{lookups:?}");
}

#[test]
fn moving_one_guide_of_a_thousand_crossings_is_linear_too() {
    // Every box is held at the crossing of the upright guide 1 at x 3 and the level guide 2 at y 1, by its left and bottom edges.
    let mut steps = Vec::new();
    for n in [500_u32, 1_000] {
        let mut shapes = vec![Arc::new(guide_shape(1, Axis::X, 3.0)), Arc::new(guide_shape(2, Axis::Y, 1.0))];
        shapes.extend((0..n).map(|i| box_shape(i + 3, (4.0, 1.5))));
        let mut doc = page_with(shapes, Vec::new());
        let ids: Vec<u32> = (3..n + 3).collect();
        let level = Hold { guide: 2, axis: Axis::Y, anchor: Anchor::Low, line: 1.0 };
        assert_eq!(hold_shapes(&mut doc, 1, &ids, &[upright(3.0), level]).unwrap().held.len(), n as usize);
        assert_eq!(doc.page(1).unwrap().connects.len(), 2 * n as usize, "a row from each of the two cells");
        diacraft_calc::work::reset();
        assert!(move_guide(&mut doc, 1, 2, 2.0).unwrap());
        assert!((pin(&doc, n + 2).1 - 2.5).abs() < 1e-9 && (pin(&doc, n + 2).0 - 4.0).abs() < 1e-9, "{:?}", pin(&doc, n + 2));
        steps.push(diacraft_calc::work::steps());
    }
    assert!(steps[1] * 10 <= steps[0] * 22, "{steps:?}");
}

#[test]
fn a_move_that_breaks_a_thousand_holds_reads_the_rows_twice_and_writes_two_cells_each() {
    let n = 1_000_u32;
    let mut doc = on_one_guide(n, 0);
    let ids: Vec<u32> = (2..n + 2).collect();
    hold_shapes(&mut doc, 1, &ids, &[upright(3.0)]).unwrap();
    snap::reset();
    assert_eq!(move_shapes(&mut doc, 1, &ids, 1.0, 0.0).unwrap(), n as usize);
    let n = n as usize;
    // One pass to find the rows of the shapes whose pins were written, one to take them out.
    assert_eq!(snap::get(&ROWS_READ), 2 * n);
    assert_eq!(snap::get(&CELLS_WRITTEN), 2 * n, "the two guide cells of each");
    assert!(doc.page(1).unwrap().connects.is_empty());
    assert!(!held_to(&doc, 1, 1), "nothing names the guide");
}

#[test]
fn the_refusal_reads_the_rows_and_walks_each_shape_once() {
    // Held by rows, the refusal is the first row it reads; held by none, it walks each shape once and finds none naming the guide.
    let n = 2_000_u32;
    let mut doc = on_one_guide(n, 0);
    hold_shapes(&mut doc, 1, &[2], &[upright(3.0)]).unwrap();
    snap::reset();
    assert!(held_to(&doc, 1, 1));
    assert_eq!(snap::get(&SHAPES_READ), 0);
    let doc = on_one_guide(n, n);
    snap::reset();
    assert!(!held_to(&doc, 1, 1));
    assert_eq!(snap::get(&SHAPES_READ), n as usize + 1);
}

#[test]
fn deleting_five_hundred_guides_at_once_walks_the_page_once() {
    // 500 upright guides (`ID` 1 to 500) each holding one box: deleting every guide as shapes releases the 500 boxes in one walk of the page.
    let n = 500_u32;
    let mut shapes: Vec<Arc<Shape>> = (0..n).map(|i| Arc::new(guide_shape(i + 1, Axis::X, 3.0 * f64::from(i)))).collect();
    shapes.extend((0..n).map(|i| box_shape(n + 1 + i, (3.0 * f64::from(i) + 1.0, 2.0))));
    let mut doc = page_with(shapes, Vec::new());
    for i in 0..n {
        let hold = Hold { guide: i + 1, axis: Axis::X, anchor: Anchor::Low, line: 3.0 * f64::from(i) };
        assert_eq!(hold_shapes(&mut doc, 1, &[n + 1 + i], &[hold]).unwrap().held, vec![n + 1 + i]);
    }
    let guides: Vec<u32> = (1..=n).collect();
    snap::reset();
    assert_eq!(delete_shapes(&mut doc, 1, &guides).unwrap(), n as usize);
    let n = n as usize;
    assert_eq!(snap::get(&SHAPES_READ), 2 * n, "the page's shapes, once");
    assert_eq!(snap::get(&CELLS_WRITTEN), 2 * n);
    assert!(doc.page(1).unwrap().connects.is_empty());
    for id in [501_u32, 750, 1_000] {
        let shape = doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap().clone();
        assert!(guide_cells(&shape).is_empty(), "{id} names no guide");
    }
}

#[test]
fn a_shape_is_held_only_where_its_own_edge_is_on_the_guide() {
    // The edge 0.001 inch off the line is not on it; turned, flipped, a line, a guide or a guarded pin is not held.
    let mut doc = on_one_guide(1, 0);
    assert!(hold_shapes(&mut doc, 1, &[2], &[upright(3.001)]).unwrap().held.is_empty());
    let mut sheet = Sheet::clone(&box_shape(3, (4.0, 5.0)).sheet);
    sheet.cells.insert(CellName::new("Angle"), Cell::constant(Value::from_text("0.5")));
    let turned = Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(3) });
    let mut sheet = Sheet::clone(&box_shape(4, (4.0, 7.0)).sheet);
    sheet.cells.insert(CellName::new("PinX"), Cell::with_formula("GUARD(4)", Some(Value::from_text("4"))));
    let guarded = Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(4) });
    let mut doc = page_with(vec![Arc::new(guide_shape(1, Axis::X, 3.0)), turned, guarded], Vec::new());
    let before = doc.clone();
    assert!(hold_shapes(&mut doc, 1, &[1, 3, 4], &[upright(3.0)]).unwrap().held.is_empty());
    assert_eq!(doc, before, "nothing written");
    // No hold, no page, no shape: nothing, and no error.
    assert!(hold_shapes(&mut doc, 1, &[3], &[]).unwrap().held.is_empty());
    assert!(hold_shapes(&mut doc, 1, &[], &[upright(3.0)]).unwrap().held.is_empty());
    assert!(hold_shapes(&mut doc, 9, &[3], &[upright(3.0)]).is_err());
}

#[test]
fn a_pin_reads_a_cell_by_its_bare_name_anywhere_in_its_formula() {
    let reads_text = |formula: &str, name: &str| reads(Some(&Cell::with_formula(formula, None)), name);
    assert!(reads_text("LocPinX+AlignLeft", "AlignLeft"));
    assert!(reads_text("IF(1,(alignleft*2),0)", "AlignLeft"), "any case, inside a call");
    assert!(!reads_text("Sheet.4!AlignLeft+LocPinX", "AlignLeft"), "another sheet's");
    assert!(!reads_text("LocPinX+AlignLeftX", "AlignLeft"));
    assert!(!reads_text("\"AlignLeft\"", "AlignLeft"), "text is no reference");
    assert!(!reads_text("LocPinX+((", "AlignLeft"), "a formula that does not parse reads nothing");
    assert!(!reads(None, "AlignLeft"));
    assert!(!reads(Some(&length(3.0)), "AlignLeft"));
    // A deep formula (a chain of 400 sums is a tree 400 deep, within the parser's 512) is walked with a stack of its own.
    let deep = format!("{}AlignLeft", "1+".repeat(400));
    assert!(Cell::with_formula(&deep, None).owns_formula());
    assert!(reads_text(&deep, "AlignLeft"));
}

#[test]
fn a_shape_with_a_flood_of_rows_from_its_cells_is_read_for_six_holds_at_most() {
    // A hostile file: 100,000 rows from the alignment cells of one shape to a guide, on a page of 1,000 guides. Each row looked for among the
    // guides would be 1E8 comparisons; a shape has six alignment cells, and no more than six of its rows are read.
    let mut shapes: Vec<Arc<Shape>> = (0..1_000_u32).map(|i| Arc::new(guide_shape(i + 1, Axis::X, 0.01 * f64::from(i)))).collect();
    shapes.push(box_shape(5_000, (4.0, 2.0)));
    let rows: Vec<Connect> = (0..100_000_usize)
        .map(|i| Connect {
            from_sheet: 5_000,
            from_cell: Some(Arc::from(ALIGN_CELLS[i % ALIGN_CELLS.len()])),
            from_part: Some(1),
            to_sheet: 1,
            to_cell: Some(Arc::from(TO_CELL)),
            to_part: Some(TO_PART),
            raw: RawAttrs::new(),
            ext: Default::default(),
            derived: false,
        })
        .collect();
    let mut doc = page_with(shapes, rows);
    // The three x cells of the first six rows are held to the upright guide 1.
    assert_eq!(holds_of(&doc, 1, 5_000).len(), 3);
    // Moved, the shape is released, its names read once each however many rows hold them.
    snap::reset();
    move_shapes(&mut doc, 1, &[5_000], 0.5, 0.0).unwrap();
    assert_eq!(snap::get(&ROWS_READ), 2 * 100_000, "a pass to find the rows and one to take them out");
    assert!(doc.page(1).unwrap().connects.is_empty());
}

#[test]
fn an_edge_within_a_millionth_of_an_inch_is_on_the_guide_and_one_a_hundred_thousandth_off_is_not() {
    // `ON_LINE`: half a millionth off (the noise of a scaled drawing's arithmetic) is on the line; a hundred-thousandth off is a shape beside it.
    for (off, held) in [(0.0, true), (5.0e-7, true), (1.0e-5, false)] {
        let mut doc = page_with(vec![Arc::new(guide_shape(1, Axis::X, 3.0)), box_shape(2, (4.0 + off, 2.0))], Vec::new());
        let holding = hold_shapes(&mut doc, 1, &[2], &[upright(3.0)]).unwrap();
        assert_eq!(holding.held.len(), usize::from(held), "{off}");
    }
}

#[test]
fn a_flipped_shape_or_one_whose_alignment_cell_is_guarded_is_not_held() {
    let with = |id: u32, name: &str, cell: Cell| {
        let mut sheet = Sheet::clone(&box_shape(id, (4.0, 2.0 * f64::from(id))).sheet);
        sheet.cells.insert(CellName::new(name), cell);
        Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(id) })
    };
    let flipped = with(2, "FlipX", Cell::constant(Value::from_text("1")));
    let flipped_up = with(3, "FlipY", Cell::constant(Value::from_text("1")));
    let guarded = with(4, "AlignLeft", Cell::with_formula("GUARD(3)", Some(Value::from_text("3"))));
    let mut doc = page_with(vec![Arc::new(guide_shape(1, Axis::X, 3.0)), flipped, flipped_up, guarded], Vec::new());
    let before = doc.clone();
    let holding = hold_shapes(&mut doc, 1, &[2, 3, 4], &[upright(3.0)]).unwrap();
    assert!(holding.held.is_empty(), "{holding:?}");
    assert_eq!(doc, before, "nothing written");
}

#[test]
fn a_guide_whose_line_misses_its_pin_is_held_to_by_nothing() {
    // An upright guide with its pin at x 3 and a local pin of (0, 0.5) draws its line at x 3.5. A shape snapped to the line is not held:
    // the formulas name the pin, and would put it at 3.
    let mut off = guide_shape(1, Axis::X, 3.0);
    Arc::make_mut(&mut off.sheet).cells.insert(CellName::new("LocPinY"), length(0.5));
    let mut doc = page_with(vec![Arc::new(off), box_shape(2, (4.5, 2.0))], Vec::new());
    let snap = SnapPage::read(&doc, 1).unwrap();
    assert_eq!(snap.guides.first().map(|g| g.at), Some(3.5), "the line the snap pulls to");
    assert!(hold_shapes(&mut doc, 1, &[2], &[upright(3.5)]).unwrap().held.is_empty());
    // Through its pin, the same guide holds the shape.
    let mut doc = page_with(vec![Arc::new(guide_shape(1, Axis::X, 3.5)), box_shape(2, (4.5, 2.0))], Vec::new());
    assert_eq!(hold_shapes(&mut doc, 1, &[2], &[upright(3.5)]).unwrap().held, vec![2]);
}

#[test]
fn a_placing_holds_as_many_shapes_as_a_command_names() {
    let most = u32::try_from(crate::draw::MAX_SHAPES_NAMED).unwrap();
    let mut doc = on_one_guide(most, 0);
    let ids: Vec<u32> = (2..2 + most).collect();
    let holding = hold_shapes(&mut doc, 1, &ids, &[upright(3.0)]).unwrap();
    assert_eq!(holding.held.len(), ids.len());
}

/// A chain of `n` guides: each names the guide after it in the list, and the last names none.
fn chain_of_guides(n: u32) -> Document {
    let shapes: Vec<Arc<Shape>> = (1..=n)
        .map(|id| {
            let mut guide = guide_shape(id, Axis::X, f64::from(id));
            if let Some(next) = id.checked_add(1).filter(|next| *next <= n) {
                let formula = format!("Sheet.{next}!PinX");
                Arc::make_mut(&mut guide.sheet)
                    .cells
                    .insert(CellName::new("PinX"), Cell::with_formula(&formula, Some(Value::from_text(&number_text(f64::from(id))))).with_unit("IN"));
            }
            Arc::new(guide)
        })
        .collect();
    page_with(shapes, Vec::new())
}

#[test]
fn following_guides_are_each_looked_at_once_from_the_last() {
    for n in [50_u32, 100] {
        let doc = chain_of_guides(n);
        snap::reset();
        let found = with_following_guides(&doc, 1, HashSet::from([n]));
        assert_eq!(found.len(), n as usize, "all {n} guides follow the last");
        assert_eq!(snap::get(&FOLLOWERS_READ), n as usize - 1, "each guide but the last is looked at once");
    }
}
