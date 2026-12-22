#[test]
fn a_kept_frames_numbers_are_written_to_a_trillionth_so_its_members_box_read_again_writes_the_same_text() {
    let frame = |members| super::super::KeptFrame { members, size: (1.625, 0.875), pin: (0.8125, 0.4375), turn: None };
    let saved = frame((0.0, 0.13999999999999996, 1.625, 0.7350000000000001)).attrs();
    let read_again = frame((4.440892098500626e-16, 0.1400000000000003, 1.6250000000000004, 0.7350000000000003)).attrs();
    assert_eq!(saved, read_again);
    assert_eq!(saved[0].1, "0 0.14 1.625 0.735");
    assert_eq!(frame((-0.0, -1e-15, 2.0, 3.0)).attrs()[0].1, "0 0 2 3", "no negative zero");
    assert!(super::trillionth(f64::NAN).is_nan());
}
