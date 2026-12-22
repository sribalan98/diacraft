use super::*;

#[test]
fn a_pool_is_the_strip_of_its_name_and_its_lanes_either_way() {
    let frame = Frame { centre: (5.0, 2.0), size: (10.0, 4.0) };
    let level = PoolFrame { frame, strip: 0.3, lanes: vec![1.0, 3.0], is_vertical: false };
    assert_eq!(level.lane(1), Some(Frame { centre: (5.15, 1.5), size: (9.7, 3.0) }));
    let upright = PoolFrame { frame, strip: 0.5, lanes: vec![4.0, 6.0], is_vertical: true };
    assert_eq!(upright.lane(0), Some(Frame { centre: (2.0, 1.75), size: (4.0, 3.5) }));
    assert_eq!(upright.lane(2), None);
}
