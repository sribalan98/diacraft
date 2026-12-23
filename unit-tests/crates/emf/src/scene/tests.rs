use super::*;
use crate::limits::MAX_CUTS;

pub(super) fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((x0, y0));
    p.line_to((x1, y0));
    p.line_to((x1, y1));
    p.line_to((x0, y1));
    p.close_path();
    p
}

#[test]
fn an_upright_rectangle_is_known_and_others_are_not() {
    assert_eq!(rectangle(&square(1.0, 2.0, 5.0, 7.0)), Some(Rect::new(1.0, 2.0, 5.0, 7.0)));
    let mut back = square(1.0, 2.0, 5.0, 7.0);
    back.pop();
    back.line_to((1.0, 2.0));
    back.close_path();
    assert_eq!(rectangle(&back), Some(Rect::new(1.0, 2.0, 5.0, 7.0)), "a fifth point back at the start");
    let mut tilted = BezPath::new();
    tilted.move_to((0.0, 0.0));
    tilted.line_to((2.0, 1.0));
    tilted.line_to((1.0, 3.0));
    tilted.line_to((-1.0, 2.0));
    tilted.close_path();
    assert_eq!(rectangle(&tilted), None);
    let mut two = square(0.0, 0.0, 1.0, 1.0);
    two.extend(square(2.0, 2.0, 3.0, 3.0));
    assert_eq!(rectangle(&two), None, "two figures");
    let mut flat = BezPath::new();
    flat.move_to((0.0, 0.0));
    flat.line_to((1.0, 0.0));
    flat.line_to((2.0, 0.0));
    flat.line_to((3.0, 0.0));
    flat.close_path();
    assert_eq!(rectangle(&flat), None);
}

#[test]
fn a_layer_under_a_clip_covers_only_what_the_clip_lets_through() {
    let mut s = Scene::default();
    s.push_clip(Some(ClipArea::new(square(0.0, 0.0, 40.0, 100.0), true)));
    s.fill(square(0.0, 0.0, 100.0, 100.0), false, Under::Solid(Rgba::WHITE));
    s.pop_clip();
    let pieces = s.cut(&square(20.0, 20.0, 80.0, 80.0), false).unwrap();
    assert_eq!(pieces.len(), 2);
    assert_eq!(pieces[0].path.as_ref().unwrap().bounding_box(), Rect::new(20.0, 20.0, 40.0, 80.0));
    assert!(pieces[1].under.is_none());
}

#[test]
fn a_layer_whose_making_is_refused_is_refused_again() {
    let mut budget = Budget { cuts: MAX_CUTS, ..Budget::default() };
    let clip = Arc::new(ClipArea::new(square(0.0, 0.0, 50.0, 50.0), false));
    let mut layer = Layer {
        area: Area::NotYet(Shape::Fill(square(0.0, 0.0, 100.0, 100.0), false)),
        under: Under::Solid(Rgba::WHITE),
        clips: vec![clip],
        bbox: Rect::new(0.0, 0.0, 100.0, 100.0),
    };
    assert!(layer.area(&mut budget).is_err(), "the making is refused");
    assert!(layer.area(&mut budget).is_err(), "and the refusal is kept, not read as empty");
}

#[test]
fn past_the_scene_s_elements_it_is_lost_and_fills_are_not_cut() {
    let mut s = Scene::default();
    let big = MAX_SCENE_ELEMENTS / 5 + 1;
    for i in 0..6 {
        let x = f64::from(i) * 10.0;
        s.fill(square(x, 0.0, x + 5.0, 5.0), false, Under::Solid(Rgba::WHITE));
        s.elements = s.elements.saturating_add(big);
    }
    assert!(s.lost);
    assert!(s.layers.is_empty());
    assert!(s.cut(&square(0.0, 0.0, 1.0, 1.0), false).is_err());
}

/// A see-through fill with an edge 1.3e6 twips long that crosses the round cap of a dash under it: the path library's inputs of a cut the
/// fuzzer reached (`emf_write`, 2026-11-30). The sweep's debug check of the order of that edge and the cap's arc put the edge 1.2e-6 off
/// itself, from a root its root finder gave 9e-13 short, and panicked; the library caught it and refused the boolean, so in a debug build
/// the fill was its stopgap. The sweep now polishes that root, and the fill is cut in two: the part over the dash, and the rest.
#[test]
fn a_fill_with_a_long_edge_across_a_round_cap_is_cut() {
    const FILL: &str = concat!(
        "M 462.5664078142714,943.5264078142714 L 955.0464078142714,451.0464078142712 L 1295983.0464078144,-1294576.9535921856 ",
        "C 1295992.4096182333,-1294586.3168026048 1296007.5903817667,-1294586.3168026048 1296016.9535921856,-1294576.9535921856 ",
        "C 1296026.3168026048,-1294567.5903817667 1296026.3168026048,-1294552.4096182333 1296016.9535921856,-1294543.0464078144 ",
        "L 496.4735921857287,977.4335921857287 L 479.52000000000004,936.504 L 1418.3999999999996,936.504 C 1431.6415791619427,936.504 ",
        "1442.3759999999997,947.2384208380569 1442.3759999999997,960.48 C 1442.3759999999997,973.7215791619432 1431.6415791619427,984.456 ",
        "1418.3999999999996,984.456 L 479.52000000000004,984.456 C 466.27842083805695,984.456 455.54400000000004,973.7215791619432 ",
        "455.54400000000004,960.48 C 455.54400000000004,947.2384208380569 466.27842083805695,936.504 479.52000000000004,936.504 ",
        "L 1418.3999999999996,936.504 L 1418.3999999999996,984.456 L 479.52000000000004,984.456 C 469.8226132184405,984.456 ",
        "461.08009358704845,978.6144351407138 457.3690643285094,969.6552179743854 C 453.65803506997037,960.6960008080571 ",
        "455.70931986124185,950.3834957673009 462.5664078142714,943.5264078142714 L 1295983.0464078144,-1294576.9535921856 ",
        "L 1296016.9535921856,-1294543.0464078144 L 988.9535921857288,484.95359218572855 L 496.4735921857287,977.4335921857287 ",
        "L 462.5664078142714,943.5264078142714 Z",
    );
    const DASH: &str = concat!(
        "M 2670.6351791592638,-1047.3531014757104 L 2578.994140317487,-955.7120626339339 L 2395.712062633934,-1138.994140317487 ",
        "L 2487.3531014757104,-1230.6351791592638 C 2537.9650496866752,-1281.2471273702283 2620.023230948299,-1281.2471273702283 ",
        "2670.6351791592638,-1230.6351791592638 C 2721.247127370228,-1180.023230948299 2721.247127370228,-1097.9650496866752 ",
        "2670.6351791592638,-1047.3531014757104 L 2670.6351791592638,-1047.3531014757104 Z",
    );
    let mut s = Scene::default();
    s.fill(BezPath::from_svg(DASH).unwrap(), false, Under::Solid(Rgba { r: 1, g: 2, b: 3, a: 255 }));
    let pieces = s.cut(&BezPath::from_svg(FILL).unwrap(), false).expect("the fill is cut, not its stopgap");
    assert_eq!(pieces.len(), 2);
    assert!(matches!(pieces[0].under, Some(Under::Solid(c)) if c.r == 1), "the part over the dash");
    assert!(pieces[1].under.is_none(), "and the rest");
    assert!(pieces.iter().all(|p| p.path.as_ref().is_some_and(|p| area_of(p) > MIN_AREA)));
}

/// The run of the text vectors: its band is x 240 to 1013 and y 120 to 600 twips.
pub(super) fn a_run(s: &mut Scene) {
    s.text(Written::sample(240, 0, &[([360, 360], &[144, 115, 101, 173])]), Rect::new(0.0, 0.0, 1200.0, 700.0));
}

/// A shape from x0 to x1 that holds the band's whole height.
pub(super) fn a_shape(s: &mut Scene, x0: f64, x1: f64) {
    s.fill(square(x0, 100.0, x1, 700.0), false, Under::Solid(Rgba::WHITE));
}

/// The runs drawn again under a fill over them all.
pub(super) fn under_all(s: &mut Scene) -> usize {
    s.texts_under(&square(0.0, 0.0, 2000.0, 2000.0)).len()
}

#[test]
fn past_the_redrawn_cap_the_runs_inside_it_are_drawn_again_in_order() {
    let mut s = Scene::default();
    let colour = |i: u32| Rgba { r: (i & 0xff) as u8, g: ((i >> 8) & 0xff) as u8, b: 0, a: 255 };
    for i in 0..=MAX_REDRAWN_RUNS {
        let mut w = Written::sample(240, 0, &[([360, 360], &[144, 115, 101, 173])]);
        w.color = colour(i);
        s.text(w, Rect::new(0.0, 0.0, 1200.0, 700.0));
    }
    let out = s.texts_under(&square(0.0, 0.0, 2000.0, 2000.0));
    assert_eq!(out.len(), MAX_REDRAWN_RUNS as usize);
    for (i, w) in out.iter().enumerate() {
        assert_eq!(w.color, colour(u32::try_from(i).unwrap()), "run {i}");
    }
    assert_eq!(s.redrawn, MAX_REDRAWN_RUNS);
}

#[test]
fn a_see_through_fill_s_pieces_and_a_picture_are_no_covers() {
    let mut s = Scene::default();
    a_run(&mut s);
    s.begin_pieces();
    a_shape(&mut s, 0.0, 1100.0);
    s.end_pieces();
    s.fill(square(0.0, 0.0, 1100.0, 700.0), false, Under::Picture);
    assert!(s.covers.is_empty());
    assert_eq!(under_all(&mut s), 1);
    a_shape(&mut s, 0.0, 1100.0);
    assert_eq!(s.covers, vec![2]);
    assert_eq!(under_all(&mut s), 0);
}

#[test]
fn a_colour_over_a_gradient_is_the_gradient_of_its_colour_over_each_stop() {
    let g = Gradient {
        kind: diacraft_render::GradientKind::Radial { center: Point::ZERO, radius: 1.0 },
        stops: vec![GradientStop { offset: 0.0, color: Rgba { r: 0, g: 0, b: 0, a: 255 } }, GradientStop { offset: 0.5, color: Rgba::WHITE }],
    };
    let o = over_gradient(Rgba { r: 0, g: 192, b: 0, a: 128 }, &g);
    assert_eq!(o.kind, g.kind);
    assert_eq!(o.stops[0], GradientStop { offset: 0.0, color: Rgba { r: 0, g: 96, b: 0, a: 255 } });
    assert_eq!(o.stops[1], GradientStop { offset: 0.5, color: Rgba { r: 127, g: 223, b: 127, a: 255 } });
}

#[test]
fn an_outline_is_within_a_quarter_of_a_twip_or_a_share_of_a_large_extent() {
    assert_eq!(outline_tolerance(1_000.0), Some(0.25));
    assert_eq!(outline_tolerance(1.0e8), Some(10.0));
    assert_eq!(outline_tolerance(f64::INFINITY), None);
    assert_eq!(outline_tolerance(f64::NAN), None);
}
