use super::*;

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
}

fn poses() -> Vec<Pose> {
    let mut out = Vec::new();
    for (fx, fy) in [(false, false), (true, false), (false, true), (true, true)] {
        for angle in [0.0, 0.4, std::f64::consts::FRAC_PI_2, 3.0, -2.2] {
            out.push(Pose { pin: (5.0, -3.0), loc: (1.0, 0.5), angle, flip_x: fx, flip_y: fy });
        }
    }
    out
}

#[test]
fn the_map_of_a_pose_is_what_the_pose_does_to_a_point_of_its_frame() {
    for pose in poses() {
        let map = Affine::of_pose(&pose);
        for p in [(0.0, 0.0), (2.0, 1.0), (-3.5, 7.25)] {
            assert!(near(map.apply(p), pose.up(p)), "{pose:?} {p:?}");
        }
    }
}

#[test]
fn two_maps_one_after_the_other_are_the_map_of_the_two_steps() {
    for inner in poses() {
        for outer in poses() {
            let (a, b) = (Affine::of_pose(&inner), Affine::of_pose(&outer));
            let both = a.then(&b);
            for p in [(0.0, 0.0), (2.0, 1.0), (-3.5, 7.25)] {
                assert!(near(both.apply(p), b.apply(a.apply(p))), "{inner:?} then {outer:?} at {p:?}");
            }
        }
    }
}

#[test]
fn a_lifted_pose_draws_every_point_where_it_drew_it() {
    // A shape in a frame, the frame carried by a map: the shape's pose after is the map's and its own together, whatever each flips and turns.
    for own in poses() {
        for outer in poses() {
            let map = Affine::of_pose(&outer);
            let (pin, angle, flip_x, flip_y) = map.lift(&own);
            let lifted = Pose { pin, loc: own.loc, angle, flip_x, flip_y };
            for p in [(0.0, 0.0), (2.0, 1.0), (-3.5, 7.25), (0.3, 0.9)] {
                assert!(near(lifted.up(p), map.apply(own.up(p))), "{own:?} lifted by {outer:?} at {p:?}");
            }
        }
    }
}

#[test]
fn the_inverse_of_a_map_takes_every_point_back_whatever_the_map_turns_and_flips() {
    for pose in poses() {
        let map = Affine::of_pose(&pose);
        let back = map.inverse();
        assert_eq!(back.reflects(), map.reflects(), "{pose:?}");
        for p in [(0.0, 0.0), (2.0, 1.0), (-3.5, 7.25)] {
            assert!(near(back.apply(map.apply(p)), p) && near(map.apply(back.apply(p)), p), "{pose:?} {p:?}");
        }
    }
}

#[test]
fn a_translation_moves_and_a_half_turn_is_not_a_mirror() {
    assert!(near(Affine::translation(2.0, -1.0).apply((1.0, 1.0)), (3.0, 0.0)));
    let half = Affine::of_pose(&Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: true, flip_y: true });
    assert!(!half.reflects());
    assert!(near(half.apply((1.0, 2.0)), (-1.0, -2.0)));
    assert!(Affine::of_pose(&Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: true, flip_y: false }).reflects());
}

#[test]
fn the_cells_that_carry_a_point_between_frames_are_found_by_their_formulas() {
    use diacraft_doc::Cell;
    let mut sheet = Sheet::default();
    sheet.cells.insert(diacraft_doc::CellName::new("BeginX"), Cell::with_formula("PAR(PNT(Sheet.4!Connections.X1,Sheet.4!Connections.Y1))", None));
    sheet.cells.insert(diacraft_doc::CellName::new("EndX"), Cell::with_formula("loctoloc(PNT(1,1),Sheet.2!Width,Width)", None));
    sheet.cells.insert(diacraft_doc::CellName::new("Width"), Cell::with_formula("Height*2", None));
    sheet.cells.insert(diacraft_doc::CellName::new("PinX"), Cell::with_formula("Sheet.4!PinX+1", None));
    let found: Vec<String> = frame_cells(&sheet).iter().map(|a| a.cell.as_str().to_owned()).collect();
    assert_eq!(found, ["BeginX", "EndX"]);
}
