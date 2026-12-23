use super::*;

use crate::draw::Pose;

#[test]
fn requested_layer_lists_share_the_byte_budget_in_shape_operations() {
    use crate::draw::layers::MAX_PAGE_MEMBER_BYTES;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    let drawing = |layer, lock| {
        let page = PageBuilder::new()
            .row_cell("Layer", None, RowKey::Ix(layer), "Lock", lock)
            .shape(ShapeBuilder::new(1).cell("LayerMember", "1"))
            .shape(ShapeBuilder::new(2).cell("LayerMember", "1"));
        DocBuilder::new().page(1, page).build()
    };
    let remaining = |bytes| MemberBudget { read: MAX_PAGE_MEMBER_BYTES - bytes, ..MemberBudget::default() };
    let check = |doc: &Document, bytes| validate_with_budget(doc, 1, Op::Union, &[1, 2], remaining(bytes));
    check(&drawing(0, "0"), 0).expect("no lock on the page, so no lists are read");
    let locked = check(&drawing(1, "1"), 2).unwrap_err();
    assert!(locked.bad_params && locked.message.contains("shape 1 is on a locked layer"), "{}", locked.message);
    let doc = drawing(0, "1");
    check(&doc, 2).expect("two bytes fit and neither operand lists the locked layer");
    let refused = check(&doc, 1).unwrap_err();
    assert!(!refused.bad_params && refused.message.contains("bytes of layer lists"), "{}", refused.message);
}

#[test]
fn a_turned_and_flipped_pose_carries_a_point_as_the_poses_own_steps_do() {
    for (fx, fy) in [(false, false), (true, false), (false, true), (true, true)] {
        for angle in [0.0, 0.5, std::f64::consts::FRAC_PI_2, -2.0] {
            let pose = Pose { pin: (5.0, 3.0), loc: (1.0, 0.5), angle, flip_x: fx, flip_y: fy };
            let map = pose.to_affine();
            for p in [(0.0, 0.0), (2.0, 1.0), (-3.5, 7.25)] {
                let by_map = map * Point::new(p.0, p.1);
                let by_pose = pose.up(p);
                assert!((by_map.x - by_pose.0).abs() < 1e-9 && (by_map.y - by_pose.1).abs() < 1e-9, "{pose:?} {p:?}");
            }
        }
    }
}

#[test]
fn a_run_that_does_not_come_back_is_open_and_one_that_closes_is_not() {
    let mut open = BezPath::new();
    open.move_to((0.0, 0.0));
    open.line_to((1.0, 1.0));
    assert!(has_open_run(&open));
    let mut ring = BezPath::new();
    ring.move_to((0.0, 0.0));
    ring.line_to((1.0, 0.0));
    ring.line_to((1.0, 1.0));
    ring.line_to((0.0, 0.0));
    assert!(!has_open_run(&ring));
    let mut closed = BezPath::new();
    closed.move_to((0.0, 0.0));
    closed.line_to((1.0, 0.0));
    closed.line_to((1.0, 1.0));
    closed.close_path();
    assert!(!has_open_run(&closed));
    let mut two = open.clone();
    two.move_to((5.0, 5.0));
    two.line_to((6.0, 5.0));
    two.line_to((6.0, 6.0));
    two.line_to((5.0, 5.0));
    assert!(has_open_run(&two), "one open run among closed ones");
}
