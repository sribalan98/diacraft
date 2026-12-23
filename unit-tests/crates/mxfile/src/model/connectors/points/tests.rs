use super::base::parse_points;
use super::*;
use crate::model::connectors::perimeter::Xf;
use crate::report::Reading;

fn pt(x: f64, y: f64) -> Pt {
    Pt { x, y }
}

#[test]
fn a_points_list_is_read_in_order_with_its_offsets_and_a_bad_one_is_no_list() {
    let list = parse_points("[[0.25,0],[1,0.5,0,10,-5],[0.5, 1]]", 100).unwrap();
    assert_eq!(list.len(), 3);
    assert_eq!(list[1], Cp { x: 1.0, y: 0.5, dx: 10.0, dy: -5.0 });
    assert_eq!(parse_points("[]", 10), Some(Vec::new()));
    assert_eq!(parse_points(" [ ] ", 10), Some(Vec::new()));
    assert_eq!(parse_points("nonsense", 10), None);
    assert_eq!(parse_points("[[a,b],[1,2]]", 10).map(|l| l.len()), Some(1), "an entry that is no point is skipped");
    assert_eq!(parse_points("[[1],[1,2,3,4,5,6]]", 10).map(|l| l.len()), Some(0), "one number and six numbers are no point");
    assert_eq!(parse_points("[[1,2],[3,4],[5,6]]", 2).map(|l| l.len()), Some(2), "at most `most`");
    assert_eq!(parse_points("[[1e999,2]]", 10).map(|l| l.len()), Some(0));
}

#[test]
fn the_outward_normal_is_the_nearest_side_and_ties_go_top_right_bottom_left() {
    assert_eq!(outward(pt(50.0, 0.0), 100.0, 50.0), (0.0, 1.0));
    assert_eq!(outward(pt(100.0, 25.0), 100.0, 50.0), (1.0, 0.0));
    assert_eq!(outward(pt(50.0, 50.0), 100.0, 50.0), (0.0, -1.0));
    assert_eq!(outward(pt(0.0, 25.0), 100.0, 50.0), (-1.0, 0.0));
    assert_eq!(outward(pt(0.0, 0.0), 100.0, 50.0), (0.0, 1.0), "a corner is on the top first");
    assert_eq!(outward(pt(100.0, 50.0), 100.0, 50.0), (1.0, 0.0), "the right before the bottom");
    assert_eq!(outward(pt(f64::NAN, f64::NAN), 100.0, 50.0), (0.0, 1.0));
}

#[test]
fn a_point_in_the_middle_of_a_shape_faces_no_side() {
    let middle = Base::List(vec![Cp { x: 0.5, y: 0.5, dx: 0.0, dy: 0.0 }]);
    let mut b = crate::model::Builder::new(&mut diacraft_doc::Document::empty(), &crate::Limits::default());
    for (w, h) in [(0.8, 0.8), (1.6, 0.8), (0.8, 1.6)] {
        let added = [Added { at: pt(w * 50.0, h * 50.0) }];
        for (base, added) in [(&middle, &[][..]), (&Base::None, &added[..])] {
            let rows = section(&mut b.forms(), base, added, w, h).unwrap().unwrap().rows.clone();
            let direction = |axis: &str| rows[0].cells.get(axis).and_then(|c| c.value.as_ref()).and_then(Value::number);
            assert_eq!((direction("DirX"), direction("DirY")), (Some(0.0), Some(0.0)), "the direction of the middle of {w} by {h} in");
        }
    }
}

#[test]
fn the_grid_finds_the_row_within_half_a_px_and_no_other() {
    let xf = Xf { centre: pt(50.0, 25.0), w: 100.0, h: 50.0, rotation: 0.0, flip: (false, false) };
    let mut grid = Grid::new(&Base::Standard, &xf);
    let limits = crate::Limits::default();
    let mut reading = Reading::new(&limits);
    assert_eq!(grid.find(pt(100.0, 25.0), &mut reading).unwrap().map(|f| f.0), Some(3));
    assert_eq!(grid.find(pt(100.4, 25.0), &mut reading).unwrap().map(|f| f.0), Some(3));
    assert_eq!(grid.find(pt(100.6, 25.0), &mut reading).unwrap(), None);
    assert_eq!(grid.find(pt(50.0, 0.3), &mut reading).unwrap().map(|f| f.0), Some(0));
    let ix = grid.add(pt(90.0, 25.0), pt(90.0, 25.0));
    assert_eq!(ix, 4);
    assert_eq!(grid.find(pt(90.2, 25.1), &mut reading).unwrap().map(|f| f.0), Some(4));
    assert!(grid.has_room());
}

#[test]
fn dense_lookup_charges_only_the_neighbouring_rows_and_keeps_the_first_coincident_row() {
    let xf = Xf { centre: pt(50.0, 50.0), w: 100.0, h: 100.0, rotation: 0.0, flip: (false, false) };
    let mut grid = Grid::new(&Base::None, &xf);
    for at in [pt(10.01, 10.01), pt(10.49, 10.49), pt(10.49, 10.49), pt(50.0, 50.0)] {
        grid.add(at, at);
    }
    let limits = crate::Limits { max_read_work: 2, ..crate::Limits::default() };
    assert_eq!(grid.find(pt(10.49, 10.49), &mut Reading::new(&limits)).unwrap_err().class, "drawio_too_complex");
    let limits = crate::Limits { max_read_work: 3, ..limits };
    let mut reading = Reading::new(&limits);
    assert_eq!(grid.find(pt(10.49, 10.49), &mut reading).unwrap(), Some((1, pt(10.49, 10.49))));
    assert_eq!(reading.report.work.model_items, 3);
}

#[test]
fn custom_point_offsets_and_large_fractions_obey_the_pixel_coordinate_limit() {
    let base = Base::List(vec![Cp { x: 1.0e6, y: -1.0e6, dx: 1.0, dy: -1.0 }]);
    let px = base.local(0, 11.0, 11.0).unwrap();
    let cap = crate::limits::MAX_COORD_PX;
    assert!((px.x - cap).abs() < 1.0e-6 && (px.y + cap).abs() < 1.0e-6);
    let mut b = crate::model::Builder::new(&mut diacraft_doc::Document::empty(), &crate::Limits::default());
    let rows = base_rows(&mut b.forms(), &base, 0.11, 0.11).unwrap();
    let cached = |axis: &str| rows[0].cells.get(axis).unwrap().value.as_ref().unwrap().number().unwrap() * 100.0;
    assert!((cached("X") - px.x).abs() < 1.0e-6 && (11.0 - cached("Y") - px.y).abs() < 1.0e-6);
}

#[test]
fn declared_and_added_rows_share_the_same_admitted_large_fraction() {
    let base = Base::List(vec![Cp { x: 1001.0, y: 1.0, dx: 0.0, dy: 0.0 }]);
    let added = [Added { at: pt(1001.0, 1.0) }];
    let mut b = crate::model::Builder::new(&mut diacraft_doc::Document::empty(), &crate::Limits::default());
    let rows = section(&mut b.forms(), &base, &added, 0.01, 0.01).unwrap().unwrap();
    assert_eq!(rows.rows.len(), 2);
    for row in &rows.rows {
        let x = row.cells.get("X").unwrap();
        assert_eq!(x.formula.text(), Some("Width*1001"));
        assert_eq!(x.value.as_ref().unwrap().number(), Some(10.01));
    }
    let cost = b.tally.bytes();
    let limits = crate::Limits { max_model_bytes: cost, ..crate::Limits::default() };
    let mut exact = crate::model::Builder::new(&mut diacraft_doc::Document::empty(), &limits);
    assert!(section(&mut exact.forms(), &base, &added, 0.01, 0.01).unwrap().is_some());
    assert_eq!(exact.parsed.len(), 1);

    let short = crate::Limits { max_model_bytes: cost - 1, ..limits };
    for (base, added) in [(&base, &[][..]), (&Base::None, &added[..])] {
        let mut b = crate::model::Builder::new(&mut diacraft_doc::Document::empty(), &short);
        assert_eq!(section(&mut b.forms(), base, added, 0.01, 0.01).unwrap_err().class, "out_of_memory");
        assert!(b.parsed.is_empty());
        assert_eq!(b.tally.bytes(), 0);
    }
}

#[test]
fn rows_are_formulas_of_the_box_and_offsets_are_added_in_the_models_direction() {
    let mut b = crate::model::Builder::new(&mut diacraft_doc::Document::empty(), &crate::Limits::default());
    let rows = base_rows(&mut b.forms(), &Base::List(vec![Cp { x: 1.0, y: 0.5, dx: 10.0, dy: -5.0 }]), 1.0, 0.5).unwrap();
    let x = rows[0].cells.get("X").unwrap();
    let y = rows[0].cells.get("Y").unwrap();
    assert_eq!((x.formula.text(), y.formula.text()), (Some("Width+0.1"), Some("Height*0.5+0.05")));
}
