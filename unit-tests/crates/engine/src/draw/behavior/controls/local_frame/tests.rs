use super::LocalFrame;

#[test]
fn a_frame_carries_a_point_to_the_page_and_back() {
    // Turned a quarter to the left about (3, 1), at a scale of 2 drawing inches to the paper inch.
    let frame = LocalFrame { origin: (3.0, 1.0), ex: (0.0, 0.5), ey: (-0.5, 0.0) };
    assert_eq!(frame.to_page((2.0, 0.0)), (3.0, 2.0));
    let back = frame.to_local((2.5, 2.0)).unwrap();
    assert!((back.0 - 2.0).abs() < 1e-12 && (back.1 - 1.0).abs() < 1e-12, "{back:?}");
    let flat = LocalFrame { origin: (0.0, 0.0), ex: (1.0, 0.0), ey: (2.0, 0.0) };
    assert_eq!(flat.to_local((1.0, 1.0)), None);
}
