#[test]
fn a_kept_frames_numbers_are_written_to_a_trillionth_so_its_members_box_read_again_writes_the_same_text() {
    let frame = |members| super::super::KeptFrame { members, size: (1.625, 0.875), pin: (0.8125, 0.4375), turn: None, own_turn: None };
    let saved = frame((0.0, 0.13999999999999996, 1.625, 0.7350000000000001)).attrs();
    let read_again = frame((4.440892098500626e-16, 0.1400000000000003, 1.6250000000000004, 0.7350000000000003)).attrs();
    assert_eq!(saved, read_again);
    assert_eq!(saved[0].1, "0 0.14 1.625 0.735");
    assert_eq!(frame((-0.0, -1e-15, 2.0, 3.0)).attrs()[0].1, "0 0 2 3", "no negative zero");
    assert!(super::trillionth(f64::NAN).is_nan());
}

/// A size below 0 or of 0 is a frame's (a line drawn to the left), a box whose far corner is before its near one is not a box, and text that is no numbers keeps nothing.
#[test]
fn a_kept_frame_may_have_a_side_of_0_or_below_and_its_members_box_may_not() {
    let read = |members, frame| super::super::KeptFrame::parse(members, frame, None);
    for (text, size) in [("-3 1 -1.5 0.5", (-3.0, 1.0)), ("4 0 2 0", (4.0, 0.0)), ("-2 -1 -1 -0.5", (-2.0, -1.0))] {
        let frame = read("0 0 1 1", text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(frame.size, size);
        assert_eq!(frame.attrs()[1].1, text);
        assert!(frame.fits((1.0, 1.0)) && !frame.fits((1.0, 1.5)));
    }
    assert!(read("1 0 0 1", "3 1 1.5 0.5").is_none(), "a box that ends before it begins");
    for frame in ["", "3 1 1.5", "3 1 1.5 x", "NaN 1 1.5 0.5", "inf 1 1.5 0.5"] {
        assert!(read("0 0 1 1", frame).is_none(), "{frame:?}");
    }
}

/// The angle a group holds itself stands behind its page turn and flips where it is another number, and a turn with more or other words is none.
#[test]
fn a_turn_says_the_angle_of_the_group_where_it_is_another_number() {
    let read = |turn: &str| super::super::KeptFrame::parse("0 0 1 1", "1 1 0.5 0.5", Some(turn));
    for (text, angle, own_turn) in [("0.5 0 1", 0.5, None), ("-2.25 0 0 4", -2.25, Some(4.0)), ("0 0 0 -6.25", 0.0, Some(-6.25))] {
        let frame = read(text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!((frame.turn.map(|turn| turn.angle), frame.own_turn), (Some(angle), own_turn), "{text}");
        assert_eq!(frame.attrs()[2].1, text);
    }
    for text in ["0.5 0", "0.5 0 2", "0.5 0 1 x", "0.5 0 1 NaN", "0.5 0 1 1e7", "0.5 0 1 4 4"] {
        assert!(read(text).is_none(), "{text}");
    }
}
