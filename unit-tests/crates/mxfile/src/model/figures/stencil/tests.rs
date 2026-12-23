use diacraft_doc::Document;

use super::*;
use crate::Limits;
use crate::cells::{Link, Role};
use crate::geom::Pt;
use crate::style::{CellKind, Direction};

/// A drawing of the figures, with no more.
fn drawing(figures: Vec<Painted>) -> Drawing {
    Drawing { w: 10.0, h: 10.0, fixed: false, figures, connections: Vec::new(), dropped: false, overlap: false, compared: 0, cost: 20_000 }
}

/// A shape of no box and no text, for the words of a warning.
fn shape_cell() -> Cell {
    Cell {
        id: "2".to_owned(),
        renamed: false,
        parent: None,
        role: Role::Shape,
        depth: 2,
        vertex: true,
        edge: false,
        connectable: None,
        collapsed: false,
        visible: true,
        label: None,
        style: String::new(),
        source: Link::None,
        target: Link::None,
        user: None,
        geometry: None,
        frame: Pt { x: 0.0, y: 0.0 },
        rect: None,
    }
}

#[test]
fn the_rows_of_a_stencil_are_held_against_the_models_budget_before_they_are_made() {
    let limits = Limits { max_model_bytes: 64 << 10, ..Limits::default() };
    let mut b = Builder::new(&mut Document::empty(), &limits);
    let mut reading = Reading::new(&limits);
    let commands = std::iter::once(Command::Move((0.0, 0.0))).chain(std::iter::repeat_n(Command::Line((1.0, 1.0)), 10_000)).collect();
    let lines = Painted { fill: false, line: true, figure: Figure::Path(commands) };
    b.stencils.texts.insert(Box::from("k"), Arc::new(Decoded::Read(drawing(vec![lines]))));
    let style = b.styles.resolve(Some("shape=stencil(k)"), CellKind::Shape, &mut reading).unwrap();
    let ctx = Ctx { style: &style, w: 100.0, h: 100.0, direction: Direction::East, body_filled: false };
    let made = outline(&mut b, &mut reading, &shape_cell(), &ctx, (false, false));
    assert_eq!(made.map(|paths| paths.map(|p| p.len())).unwrap_err().class, "out_of_memory");
}

#[test]
fn the_rows_surely_made_are_counted_as_the_path_makes_them() {
    let arc = |to| Command::Arc { rx: 5.0, ry: 5.0, rotation: 0.0, large: false, sweep: true, to };
    let commands = vec![
        Command::Line((9.0, 9.0)),
        Command::Move((0.0, 0.0)),
        Command::Line((5.0, 0.0)),
        arc((5.0, 0.0)),
        arc((9.0, 4.0)),
        Command::Quad((1.0, 1.0), (2.0, 2.0)),
        Command::Close,
        arc((0.0, 0.0)),
    ];
    let space = Space { w: 10.0, h: 10.0, fixed: false, frame: (100.0, 100.0), direction: Direction::East, flip: (false, false) };
    let made = path_rows(&space, &commands).len();
    assert_eq!(Figure::Path(commands).least_rows(), made);
}

#[test]
fn an_arc_is_found_for_every_finite_input_without_a_division_by_zero() {
    let numbers = [0.0, 1.0, -1.0, 1.0e-300, 1.0e7, -1.0e7, 5.0];
    for &rx in &numbers {
        for &ry in &numbers {
            for &x in &numbers {
                for &y in &numbers {
                    match arc_form((0.0, 0.0), rx, ry, 30.0, true, false, (x, y)) {
                        ArcForm::Ellipse(a) => {
                            assert!([a.centre.0, a.centre.1, a.rx, a.ry, a.start, a.sweep].iter().all(|v| v.is_finite()), "{a:?}");
                        }
                        ArcForm::Nothing => assert_eq!((x, y), (0.0, 0.0)),
                        ArcForm::Line => {}
                    }
                }
            }
        }
    }
}

#[test]
fn a_figure_is_counted_for_the_most_rows_its_arcs_can_make() {
    // A large arc whose axes are past 1,000 to 1 is two pieces of two lines each.
    let arc = Command::Arc { rx: 5_000.0, ry: 1.0, rotation: 0.0, large: true, sweep: true, to: (0.001, 0.0) };
    let commands = vec![Command::Move((0.0, 0.0)), arc];
    let space = Space { w: 10.0, h: 10.0, fixed: false, frame: (100.0, 100.0), direction: Direction::East, flip: (false, false) };
    let made = path_rows(&space, &commands).len();
    assert_eq!(made, 5, "the move and four lines");
    let counted = Figure::Path(commands).rows();
    assert!(counted >= made, "{counted} rows counted, {made} made");
}

#[test]
fn a_half_circle_goes_round_the_way_the_sweep_flag_says() {
    let ArcForm::Ellipse(arc) = arc_form((0.0, 0.0), 5.0, 5.0, 0.0, false, true, (10.0, 0.0)) else { panic!("an arc") };
    let mid = arc.at(arc.start + arc.sweep / 2.0);
    assert!((mid.0 - 5.0).abs() < 1e-9 && (mid.1 + 5.0).abs() < 1e-9, "{mid:?}: positive angle, y down, goes over the top");
    let end = arc.at(arc.start + arc.sweep);
    assert!((end.0 - 10.0).abs() < 1e-9 && end.1.abs() < 1e-9, "{end:?}");
}

#[test]
fn what_is_kept_counts_every_entry_and_the_bytes_of_its_key() {
    let mut stencils = Stencils::default();
    let nothing = Arc::new(Decoded::Read(drawing(Vec::new())));
    stencils.keep(Known::Def(0), &nothing);
    assert!(stencils.kept >= 1, "an entry of no figure still holds a place");
    let before = stencils.kept;
    stencils.keep(Known::Text(&"k".repeat(6_000)), &nothing);
    assert!(stencils.kept >= before + 100, "the key is 100 commands of bytes: {} after {before}", stencils.kept);
}

#[test]
fn a_drawing_past_what_is_kept_is_not_kept_and_a_page_begins_empty() {
    let mut stencils = Stencils::default();
    let big = Arc::new(Decoded::Read(Drawing {
        w: 1.0,
        h: 1.0,
        fixed: false,
        figures: Vec::new(),
        connections: vec![Cp { x: 0.0, y: 0.0, dx: 0.0, dy: 0.0 }; MOST_KEPT + 1],
        dropped: false,
        overlap: false,
        compared: 0,
        cost: 0,
    }));
    stencils.keep(Known::Text("x"), &big);
    assert!(stencils.texts.is_empty());
    stencils.keep(Known::Text("y"), &Arc::new(Decoded::Broken));
    assert_eq!(stencils.texts.len(), 1);
    stencils.new_page(&["image=data".to_owned(), "stencil(abc)".to_owned()]);
    assert!(stencils.texts.is_empty() && stencils.kept == 0);
    assert_eq!(stencils.defs.get(&1).map(AsRef::as_ref), Some("abc"));
    assert_eq!(stencils.defs.len(), 1);
}

/// A filled box of 1 by 1, the `k`-th of a row of boxes that stand apart.
fn box_apart(k: u32) -> Painted {
    Painted { fill: true, line: true, figure: Figure::Rect { x: f64::from(k) * 2.0, y: 0.0, w: 1.0, h: 1.0 } }
}

#[test]
fn figures_apart_from_one_another_are_paid_for_as_their_boxes_are_compared() {
    let mut figures: Vec<Painted> = (0..200).map(box_apart).collect();
    let compared = overlap::one_fill(&mut figures, 400.0, 1.0);
    assert!(!compared.overlap, "200 boxes are compared to the last");
    // 800 points, and 19,900 pairs of boxes at one for sixteen of them.
    assert_eq!(compared.pairs, 800 + 19_900 / 16);
}

#[test]
fn a_stencil_of_more_boxes_than_are_compared_keeps_the_fill_of_the_rest_and_is_counted() {
    // 6,000 figures make 17,997,000 pairs of boxes, past the 16,000,000 that are compared.
    let mut figures: Vec<Painted> = (0..6_000).map(box_apart).collect();
    let compared = overlap::one_fill(&mut figures, 12_000.0, 1.0);
    assert!(compared.overlap);
    assert!(figures.iter().all(|painted| painted.fill), "no figure lies over another");
}
