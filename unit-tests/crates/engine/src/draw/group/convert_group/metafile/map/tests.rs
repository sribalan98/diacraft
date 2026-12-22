use super::*;

#[test]
fn a_frame_unit_is_the_box_over_the_frame_each_way_and_lengths_take_the_smaller() {
    let picture = mf::Picture {
        kind: mf::Kind::Emf,
        width: 80.0,
        height: 40.0,
        items: Vec::new(),
        clips: vec![mf::Clip::default()],
        report: mf::Report::default(),
    };
    let map = Map::new(&picture, Place { image: (8.0, 2.0), per_inch: 2.0 }).unwrap();
    for (got, want) in [(map.x, 0.1), (map.y, 0.05), (map.lengths, 0.025)] {
        assert!((got / PX_PER_IN - want).abs() < 1.0e-12, "{got} is not {want} inches");
    }
    assert!(Map::new(&picture, Place { image: (f64::INFINITY, 2.0), per_inch: 1.0 }).is_none());
    assert!(map.reaches(Rect::new(0.0, 0.0, 1.0e6, 1.0e6)) && !map.reaches(Rect::new(0.0, 0.0, 1.0e7, 1.0)));
}
