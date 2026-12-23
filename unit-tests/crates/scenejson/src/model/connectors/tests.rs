use super::*;
#[test]
fn point_capacity_is_admitted_before_processing_any_point() {
    for count in [1usize, 1000] {
        let mut e: Element =
            serde_json::from_value(serde_json::json!({"id":"line","type":"line","x":0,"y":0,"width":96,"height":96,"points":vec![[0.,0.];count]}))
                .unwrap();
        // As the reader does: the points are the saved ones that are two numbers.
        e.points = std::mem::take(&mut e.saved_points.kept);
        let limits = crate::Limits { max_live_bytes: SHAPE + (count.max(2) * 32) as u64 - 1, ..Default::default() };
        let mut b = Budget::new(&limits, crate::Form::Scene);
        let bounds = crate::geom::Bounds { min: Point { x: 0., y: 0. }, max: Point { x: 96., y: 96. } };
        let place = PageTransform::for_bounds(bounds, &limits).unwrap();
        let error = build(&e, 1, &place, &mut b).unwrap_err();
        assert!(error.words.contains("memory"), "{error}");
        assert_eq!(b.report.work.total, 1, "no point walk before capacity admission");
    }
}
