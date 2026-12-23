use diacraft_doc::Resolver;
use serde_json::json;

use super::super::tests::{
    MM, assert_mm, cell, drop_master, install_fixture, master_scale, metric_page, near, number, on_template, page_of, paper_mm, run, size_mm,
};
use crate::Session;
use crate::stencil::{Units, find_master};

/// Whether shape `id` holds a cell `name` of its own.
fn holds(s: &Session, id: u32, name: &str) -> bool {
    let doc = s.document().unwrap();
    let at = crate::draw::page_index::find_shape(doc, page_of(s), id).unwrap();
    Resolver::new(doc).shape(&at).is_some_and(|shape| shape.sheet.cell(name).is_some())
}

/// A session on a blank US drawing whose page is at 1:`denominator` in inches.
fn us_page(denominator: f64) -> Session {
    let mut s = Session::with_test_document(crate::snap::blank_drawing()).unwrap();
    run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": denominator}));
    s
}

/// The distance between the ends of the line `id`, in millimetres of drawing units.
fn length_mm(s: &Session, id: u32) -> f64 {
    let (bx, by, ex, ey) = (cell(s, id, "BeginX"), cell(s, id, "BeginY"), cell(s, id, "EndX"), cell(s, id, "EndY"));
    (ex - bx).hypot(ey - by) * MM
}

/// The Door, a 1:100 master of 900 by 150 mm (its blank-page 9 by 1.5 mm times 100), keeps its size in drawing units on pages within eight times of 1:100 and its size on
/// paper beyond: 1:100 (the metric Space Plan), 1:50 (the metric Floor Plan), the blank page at 1:1 (`DropOnPageScale` 0.01, the tester's size) and 1:1,000 (`DropOnPageScale` 10).
#[test]
fn the_door_keeps_its_drawing_size_within_the_range_and_its_paper_size_beyond() {
    let _fixture = install_fixture();
    for (mut s, page, want, factor) in [
        (on_template("space_plan", Units::Metric), "1:100", (900.0, 150.0), None),
        (on_template("floor_plan", Units::Metric), "1:50", (900.0, 150.0), None),
        (metric_page(1.0), "1:1", (9.0, 1.5), Some(0.01)),
        (metric_page(1000.0), "1:1000", (9000.0, 1500.0), Some(10.0)),
    ] {
        let id = drop_master(&mut s, "walls-shell-structure.door");
        assert_mm(size_mm(&s, id), want, page);
        match factor {
            None => assert!(!holds(&s, id, "DropOnPageScale") && !holds(&s, id, "Width"), "{page}: nothing is written within the range"),
            Some(r) => assert!(near(cell(&s, id, "DropOnPageScale"), r, 1e-12), "{page}"),
        }
        // The master holds 1:100, shown as 10 mm to 1,000 mm, and its size in drawing units.
        let ((paper, drawing), (pu, du)) = master_scale(&s, id);
        assert!(near(paper * MM, 10.0, 1e-9) && near(drawing * MM, 1000.0, 1e-9) && pu == "MM" && du == "MM", "{page}: {paper} {drawing} {pu} {du}");
    }
    // On the 1:50 Floor Plan the door is 18 by 3 mm on paper, twice the 1:100 page's 9 by 1.5 mm.
    let mut s = on_template("floor_plan", Units::Metric);
    let id = drop_master(&mut s, "walls-shell-structure.door");
    assert_mm(paper_mm(&s, id), (18.0, 3.0), "on paper at 1:50");
}

/// The US Door, 30 by 6 in at 1/8 in = 1 ft, is 30 by 6 in on the US Floor Plan (1:48) and on the US crime-scene page (1:50), 0.625 by 0.125 in on paper
/// on the first.
#[test]
fn the_us_door_keeps_thirty_by_six_inches_on_the_us_plans() {
    let _fixture = install_fixture();
    for template in ["floor_plan", "crime_scene"] {
        let mut s = on_template(template, Units::Us);
        let id = drop_master(&mut s, "walls-shell-structure.door");
        assert_mm(size_mm(&s, id), (762.0, 152.4), template);
        assert!(!holds(&s, id, "DropOnPageScale"), "{template}");
        let ((paper, drawing), (pu, du)) = master_scale(&s, id);
        assert!(near(paper, 0.125, 1e-12) && near(drawing, 12.0, 1e-12) && pu == "IN" && du == "FT", "{template}: {paper} {drawing} {pu} {du}");
    }
    let mut s = on_template("floor_plan", Units::Us);
    let id = drop_master(&mut s, "walls-shell-structure.door");
    assert_mm(paper_mm(&s, id), (762.0 / 48.0, 152.4 / 48.0), "on paper at 1:48");
}

/// The range of eight on each side of a 1:100 master: pages at 1:12.5 and 1:800 are eight times off and keep the drawing size; 1:12 and 1:801 are beyond and keep the paper size.
#[test]
fn the_range_of_eight_ends_on_each_side_of_a_scaled_master() {
    let _fixture = install_fixture();
    for (denominator, beyond) in [(12.5, false), (12.0, true), (800.0, false), (801.0, true)] {
        let mut s = metric_page(denominator);
        let id = drop_master(&mut s, "walls-shell-structure.door");
        let want = if beyond { (9.0 * denominator, 1.5 * denominator) } else { (900.0, 150.0) };
        assert_mm(size_mm(&s, id), want, &format!("1:{denominator}"));
        assert_eq!(holds(&s, id, "DropOnPageScale"), beyond, "1:{denominator}");
    }
}

/// A size on paper is made a size in drawing units once, at the build: a group's members follow the group (each leaf half of 1,800 mm), and a line's ends are its length apart (the Wire
/// connecter: 3,000 mm on the 1:50 Floor Plan, 30 mm on the blank page, 96 in on the US Floor Plan). Scaling twice would give 180,000 mm or 300 m.
#[test]
fn a_group_and_a_line_are_scaled_once() {
    let _fixture = install_fixture();
    let mut s = on_template("floor_plan", Units::Metric);
    let group = drop_master(&mut s, "walls-shell-structure.double");
    assert_mm(size_mm(&s, group), (1800.0, 200.0), "the double door");
    let doc = s.document().unwrap();
    let at = crate::draw::page_index::find_shape(doc, page_of(&s), group).unwrap();
    let shape = Resolver::new(doc).shape(&at).unwrap();
    assert_eq!(shape.children.len(), 2);
    for member in shape.children.iter() {
        let width = number(doc, page_of(&s), member.id, "Width").unwrap() * MM;
        assert!(near(width, 900.0, 1e-6), "a leaf is {width} mm wide");
    }
    for (mut s, want) in
        [(on_template("floor_plan", Units::Metric), 3000.0), (metric_page(1.0), 30.0), (on_template("floor_plan", Units::Us), 96.0 * MM)]
    {
        let line = drop_master(&mut s, "electrical-telecom.wire_connecter");
        assert!(near(length_mm(&s, line), want, 1e-6 * want), "{} mm, expected {want}", length_mm(&s, line));
    }
}

/// An explicitly data-sized master: the Elevator's size is given in drawing units, so the build keeps it (2,709 by 2,489 mm at 1:100, never times 100), the 1:50 Floor Plan keeps it,
/// and its size rows read the real lengths, once.
#[test]
fn a_master_sized_by_its_data_keeps_its_drawing_size_and_its_size_rows() {
    let _fixture = install_fixture();
    let mut s = on_template("floor_plan", Units::Metric);
    let id = drop_master(&mut s, "building-core.elevator");
    assert_mm(size_mm(&s, id), (2709.0, 2489.0), "the elevator");
    assert!(near(cell(&s, id, "User.CabDepth") * MM, 2709.0, 1e-6) && near(cell(&s, id, "User.CabWidth") * MM, 2489.0, 1e-6));
    let ((paper, drawing), _) = master_scale(&s, id);
    assert!(near(drawing / paper, 100.0, 1e-9));
}

/// And one identity at the drop: the US Boiler (36 by 48 in, its US scale unknown, built at the metric 1:50) keeps its size on the US 1:48 plan; the Valve (one identity) is built at its
/// metric 1:200 on a US page too.
#[test]
fn an_unknown_us_scale_is_the_metric_ratio_and_one_identity_is_metric() {
    let _fixture = install_fixture();
    let mut s = on_template("plumbing_piping_plan", Units::Us);
    let id = drop_master(&mut s, "plumbing.boiler");
    assert_mm(size_mm(&s, id), (914.4, 1219.2), "the US Boiler");
    let ((paper, drawing), (pu, du)) = master_scale(&s, id);
    assert!(near(drawing / paper, 50.0, 1e-9) && pu == "MM" && du == "MM");
    let mut s = us_page(1.0);
    let id = drop_master(&mut s, "irrigation.valve");
    let ((paper, drawing), _) = master_scale(&s, id);
    assert!(near(drawing / paper, 200.0, 1e-9));
    assert_mm(size_mm(&s, id), (7.5, 7.5), "the valve on a US page at 1:1");
}

/// The window's preview is the drop itself: on the metric Floor Plan the Door's box is 18 by 3 mm on paper, on the blank page 9 by 1.5 mm.
#[test]
fn the_preview_has_the_size_the_drop_makes() {
    let _fixture = install_fixture();
    let door = find_master("walls-shell-structure.door").unwrap();
    for (s, want) in [(on_template("floor_plan", Units::Metric), (18.0, 3.0)), (metric_page(1.0), (9.0, 1.5))] {
        let doc = s.document().unwrap();
        let preview = crate::snap::drop_preview(doc, page_of(&s), crate::snap::DropMaster::Stock(door), (4.0, 4.0)).unwrap();
        assert_mm((preview.width() * MM, preview.height() * MM), want, "the preview on paper");
    }
}

/// Independently resizable lengths: a dropped Door resized to 2 m by 400 mm holds that size alone, its master and the other door keep theirs, and an undo gives it back.
#[test]
fn a_dropped_scaled_shape_is_resized_alone() {
    let _fixture = install_fixture();
    let mut s = on_template("floor_plan", Units::Metric);
    let (one, two) = (drop_master(&mut s, "walls-shell-structure.door"), drop_master(&mut s, "walls-shell-structure.door"));
    // `shape.size` takes inches on paper: 2 m by 400 mm at 1:50 is 40 by 8 mm.
    let k = crate::draw::units_per_inch(s.document().unwrap(), page_of(&s));
    run(&mut s, "shape.size", json!({"ids": [one], "width": 2000.0 / MM / k, "height": 400.0 / MM / k}));
    assert_mm(size_mm(&s, one), (2000.0, 400.0), "resized");
    assert_mm(size_mm(&s, two), (900.0, 150.0), "the other");
    assert_eq!(master_scale(&s, one), master_scale(&s, two));
    run(&mut s, "edit.undo", json!({}));
    assert_mm(size_mm(&s, one), (900.0, 150.0), "after undo");
}

/// Text size and line weight are lengths on paper, the same on a 1:1 page and a 1:100 page.
#[test]
fn text_size_and_line_weight_stay_on_paper() {
    let _fixture = install_fixture();
    let read = |mut s: Session| {
        let id = drop_master(&mut s, "walls-shell-structure.door");
        (cell(&s, id, "Char.Size"), cell(&s, id, "LineWeight"))
    };
    let (blank, plan) = (read(metric_page(1.0)), read(on_template("space_plan", Units::Metric)));
    assert_eq!(blank, plan);
}
