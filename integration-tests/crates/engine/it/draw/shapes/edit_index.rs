//! What an edit asks of the formulas of the page. To say which cells an edit reaches, `calc` needs the cells that read a cell through another sheet,
//! which it finds by asking every formula of the page whether it reads beyond its own sheet; asked for every edit, on a page of twelve thousand
//! shapes, that would be most of what an edit costs. The session keeps the answer from one edit to the next (`calc_index.rs`,
//! `diacraft_calc::ReaderIndex`) and an edit puts right what it replaced. The cost is **counted** (`diacraft_calc::work::formulas_asked`: the
//! formulas the dependency walk was made to ask), not timed: a count does not move with the load.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, Value as Held};
use diacraft_engine::Session;
use diacraft_testkit::package::typical_drawing;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::Dir;

/// Shapes on the page: each holds fourteen formulas, so a walk of the page asks 21,000.
const SHAPES: u32 = 1_500;
const FORMULAS: u64 = 14 * SHAPES as u64;

/// A session holding a page of `SHAPES` typical shapes, opened from a file, and the `ID`s of the shapes.
fn page() -> (Session, Vec<u32>) {
    let dir = Dir::new();
    let path = dir.write("a.vsdx", &typical_drawing(1, SHAPES, None));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let ids = s.document().unwrap().pages.iter().next().unwrap().shapes.iter().map(|sh| sh.id).collect();
    (s, ids)
}

/// The formulas the dependency walk was made to ask for one command.
fn asked(s: &mut Session, command: &str, params: Value) -> u64 {
    diacraft_calc::work::reset();
    run(s, command, params);
    diacraft_calc::work::formulas_asked()
}

/// The first edit of a drawing makes the index, which asks every formula once; **the edits after it ask the formulas of the shapes they replaced and no others**. A move writes
/// values, which no formula of the page reads beyond its sheet, so it asks none; a fill writes a formula in a cell of one shape, which asks the formulas of that shape.
#[test]
fn an_edit_after_the_first_asks_the_formulas_of_what_it_replaced_and_no_others() {
    let (mut s, ids) = page();
    let first = asked(&mut s, "shape.move", json!({"ids": [ids[3]], "dx": 0.25, "dy": 0.0}));
    assert!(first >= FORMULAS, "the first edit asks every formula of the page once: {first} of {FORMULAS}");
    for (k, id) in ids.iter().copied().enumerate().skip(10).step_by(97).take(8) {
        let moved = asked(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.25}));
        assert!(moved <= 14, "a move of shape {id} (the {k}th) asked {moved} formulas of the {FORMULAS} on the page");
        let filled = asked(&mut s, "shape.format", json!({"ids": [id], "fill": "#3366CC"}));
        // A fill writes a formula in a cell of the shape: its fourteen and the new one, and no formula of another shape.
        assert!(filled <= 15, "a fill of shape {id} asked {filled} formulas of the {FORMULAS} on the page");
    }
}

/// An undo goes back to an earlier document, and the next edit is made from it: the index is put right by what is different, and is not asked for again.
#[test]
fn an_undo_and_the_edit_after_it_ask_no_formula_of_the_page_again() {
    let (mut s, ids) = page();
    asked(&mut s, "shape.move", json!({"ids": [ids[1]], "dx": 0.25, "dy": 0.0}));
    asked(&mut s, "shape.move", json!({"ids": [ids[2]], "dx": 0.25, "dy": 0.0}));
    let undone = asked(&mut s, "edit.undo", json!({}));
    let again = asked(&mut s, "shape.move", json!({"ids": [ids[5]], "dx": 0.25, "dy": 0.0}));
    assert!(undone <= 14 && again <= 28, "an undo asked {undone} formulas and the move after it {again} of the {FORMULAS} on the page");
}

/// The formulas of a page that read other shapes 140,000 times, as those of some seven thousand glued connectors do, are asked by the first edit alone, as those of a smaller page are.
#[test]
fn an_edit_of_a_page_with_the_readers_of_seven_thousand_connectors_asks_no_formula_of_the_page_again() {
    /// Rows that each read ten cells of another shape.
    const ROWS: u32 = 14_000;
    let mut s = crate::blank_session();
    for x in [2.0, 6.0] {
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 2.0}));
    }
    s.edit("readers", |doc| {
        let formula = ["Sheet.1!Width"; 10].join("+");
        let mut shape = Shape::new(1_000);
        let mut section = Section::new("User", None);
        section.rows = (0..ROWS)
            .map(|n| {
                let mut row = Row { name: Some(Arc::from(format!("Reads{n}").as_str())), ..Row::default() };
                row.cells.insert(CellName::new("Value"), Cell::with_formula(&formula, Held::from_number(10.0)));
                Arc::new(row)
            })
            .collect();
        Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
        Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(shape));
        Ok(())
    })
    .unwrap();
    let first = asked(&mut s, "shape.format", json!({"ids": [2], "fill": "#3366CC"}));
    assert!(first >= u64::from(ROWS), "the first edit asks every formula of the page once: {first} of {ROWS}");
    let second = asked(&mut s, "shape.format", json!({"ids": [2], "fill": "#CC3366"}));
    assert!(second <= 40, "a fill of a rectangle nothing reads asked {second} formulas of the page, of which {ROWS} are another shape's");
}

/// What the index holds is counted, and goes with the drawing: a page of rectangles and the connectors glued between them (formulas that read the shape they are glued to) makes an
/// index that the session says it holds, which no edit grows past what it holds for the same page, and a new drawing lets go of.
#[test]
fn the_index_of_a_page_with_connectors_is_counted_and_goes_with_the_drawing() {
    let mut s = crate::draw::shapes::edit_cost::big_page();
    let ids: Vec<u32> = s.document().unwrap().pages.iter().next().unwrap().shapes.iter().map(|sh| sh.id).collect();
    run(&mut s, "shape.move", json!({"ids": [ids[30]], "dx": 0.25, "dy": 0.0}));
    let held = s.calc_index_held();
    assert!(held > 0, "the connectors read the shapes they are glued to: the index holds those readers");
    for id in [ids[31], ids[40], ids[60]] {
        run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.25, "dy": 0.1}));
        assert_eq!(s.calc_index_held(), held, "a move writes values: the readers of the page are the same");
    }
    run(&mut s, "file.new", json!({}));
    assert_eq!(s.calc_index_held(), 0, "a drawing that is replaced lets the index of the one that is gone go");
}

/// A resize of several shapes as one and a turn of several about a point (`shape.resize` with `ids`, `shape.rotate` with `by` and `about`) are worked out
/// through the session's index as every other edit is (`draw::settle`, which calls `calc_index`): after the first edit they ask the formulas of the shapes they replaced and no
/// others, and so does a resize of a group, whose members follow.
#[test]
fn a_set_resize_a_set_turn_and_a_group_resize_after_the_first_edit_ask_the_formulas_of_their_shapes_only() {
    let (mut s, ids) = page();
    asked(&mut s, "shape.move", json!({"ids": [ids[3]], "dx": 0.25, "dy": 0.0}));
    // The joint box of some shapes of the page: (left, bottom, right, top).
    let joint = |s: &Session, of: &[u32]| {
        let d = s.document().unwrap();
        let points: Vec<(f64, f64)> = of.iter().flat_map(|id| diacraft_engine::draw::shape_corners(d, 1, *id).unwrap()).collect();
        let (xs, ys) = (points.iter().map(|p| p.0), points.iter().map(|p| p.1));
        (
            xs.clone().fold(f64::INFINITY, f64::min),
            ys.clone().fold(f64::INFINITY, f64::min),
            xs.fold(f64::NEG_INFINITY, f64::max),
            ys.fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let set = [ids[10], ids[400], ids[901]];
    let (x0, y0, x1, y1) = joint(&s, &set);
    let resized = asked(&mut s, "shape.resize", json!({"ids": set, "x": x0, "y": y0, "width": 1.5 * (x1 - x0), "height": 1.25 * (y1 - y0)}));
    let (nx0, _, nx1, _) = joint(&s, &set);
    assert!(((nx1 - nx0) - 1.5 * (x1 - x0)).abs() < 1e-6, "the three were stretched as one");
    assert!(resized <= 3 * 15, "a resize of three shapes asked {resized} formulas of the {FORMULAS} on the page");
    let turned = asked(&mut s, "shape.rotate", json!({"ids": set, "by": 30, "about": {"x": x0, "y": y0}}));
    assert!(turned <= 3 * 15, "a turn of three shapes about a point asked {turned} formulas of the {FORMULAS} on the page");
    // A group is a shape added to the page: the edit after it makes the index again whole, and the resize of the group after that asks only what it replaced.
    let group = crate::draw::shapes::edit::id_of(&run(&mut s, "shape.group", json!({"ids": [ids[20], ids[21]]})));
    asked(&mut s, "shape.move", json!({"ids": [ids[5]], "dx": 0.25, "dy": 0.0}));
    let (gx0, gy0, gx1, gy1) = joint(&s, &[group]);
    let grown = asked(&mut s, "shape.resize", json!({"id": group, "x": gx0, "y": gy0, "width": 2.0 * (gx1 - gx0), "height": gy1 - gy0}));
    assert!((joint(&s, &[group]).2 - (gx0 + 2.0 * (gx1 - gx0))).abs() < 1e-6, "the group was stretched");
    assert!(grown <= 3 * 15, "a resize of a group of two asked {grown} formulas of the {FORMULAS} on the page");
}

/// What one drop of an organization chart's position asks of the formulas of the page, inside an edit that drops `n` of them one after another: (formulas asked, the evaluator's steps) of
/// the `at`-th drop of each `at` of `counted`. A position is a group whose members read rows of the group's sheet (`Sheet.5!User.DiaCraftOrgPictureHidden`, `Sheet.5!Prop.Name`),
/// the formulas each drop would pay for again on every shape of the page if the index did not follow the shapes added.
#[expect(clippy::cast_precision_loss, reason = "a page of at most five hundred positions is exact in f64")]
fn drops_in_one_edit(n: usize, counted: &[usize]) -> Vec<(u64, u64)> {
    let mut s = crate::blank_session();
    let spec = diacraft_engine::stencil::find_master("orgchart.position").unwrap();
    let mut work = Vec::new();
    s.edit("positions", |d| {
        for k in 1..=n {
            let (x, y) = (1.0 + 2.5 * (k % 50) as f64, 1.0 + 1.5 * (k / 50) as f64);
            diacraft_calc::work::reset();
            diacraft_engine::draw::drop_shape(d, 1, spec, x, y).unwrap();
            if counted.contains(&k) {
                work.push((diacraft_calc::work::formulas_asked(), diacraft_calc::work::steps()));
            }
        }
        Ok(())
    })
    .unwrap();
    work
}

/// **A drop asks the formulas of the shapes it adds, however many the page holds.** The session's index follows a shape added at the end of the page
/// and does not ask every formula of the page again: the 500th drop of an edit asks what the 50th asks, and so does a drop that is a command of its
/// own on a page of 500 positions and on one of 50.
#[test]
#[expect(clippy::cast_precision_loss, reason = "a page of at most five hundred positions is exact in f64")]
fn a_drop_asks_the_formulas_of_what_it_adds_and_no_others_however_many_shapes_the_page_holds() {
    let within = drops_in_one_edit(500, &[50, 500]);
    let (fiftieth, last) = (within[0], within[1]);
    assert_eq!(fiftieth.0, last.0, "formulas asked by the 50th and the 500th drop of one edit");
    // A walk of a page of 500 positions asks about 8,500 formulas: the drop asks those of the position it adds (a hundred, its members' with the ones they inherit), fewer than one a position.
    assert!(last.0 > 0 && last.0 < 500, "the drop asks the formulas of the position it adds: {last:?}");
    assert!(last.1 <= fiftieth.1 + 64, "the steps of the 500th drop of one edit, {}, against the 50th's, {}", last.1, fiftieth.1);
    // A drop that is an edit of its own, after one that made the session's index.
    let command = |n: usize| {
        let mut s = crate::blank_session();
        let spec = diacraft_engine::stencil::find_master("orgchart.position").unwrap();
        s.edit("positions", |d| {
            for k in 0..n {
                diacraft_engine::draw::drop_shape(d, 1, spec, 1.0 + 2.5 * (k % 50) as f64, 1.0 + 1.5 * (k / 50) as f64).unwrap();
            }
            Ok(())
        })
        .unwrap();
        // Beside the rows of positions (they end at 123.5 inches across), so that the drop lands on none: one dropped on a position becomes its report, and the chart is laid out again.
        run(&mut s, "shape.drop", json!({"master": "orgchart.position", "page": 1, "x": 140.0, "y": 1.0}));
        (0..3)
            .map(|k| {
                diacraft_calc::work::reset();
                run(&mut s, "shape.drop", json!({"master": "orgchart.position", "page": 1, "x": 145.0 + 5.0 * f64::from(k), "y": 1.0}));
                (diacraft_calc::work::formulas_asked(), diacraft_calc::work::steps())
            })
            .fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
    };
    let (small, big) = (command(50), command(500));
    assert_eq!(small.0, big.0, "formulas asked by a drop on a page of 50 positions and of 500");
    assert!(big.1 <= small.1 + 64, "the steps of a drop on a page of 500 positions, {}, against 50, {}", big.1, small.1);
}
