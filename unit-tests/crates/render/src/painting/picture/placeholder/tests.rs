use super::*;

/// The numbers are the rule's: a label of four points at the least and a caption's size at the most, in a cut of 64 characters.
#[test]
fn the_limits_of_a_label_are_what_the_module_says() {
    assert_eq!((MOST_LABEL_CHARS, LABEL_MAX_SIZE, MARKER_ROW), (64, 0.14, "ODFObject"));
    assert!((LABEL_MIN_SIZE - 4.0 / 72.0).abs() < 1.0e-12);
}

/// The size of the letters follows the frame: at most [`LABEL_MAX_SIZE`], at most what the width and the height give, none below [`LABEL_MIN_SIZE`], none
/// for no letters or a frame that is no size, and a frame of no height (a line) is held by its width alone.
#[test]
fn the_size_of_a_label_follows_its_frame_and_is_none_where_it_could_not_be_read() {
    // Big frames: the caption's size.
    assert_eq!(label_size(10.0, 10.0, 5), Some(LABEL_MAX_SIZE));
    assert_eq!(label_size(10.0, 0.0, 5), Some(LABEL_MAX_SIZE), "a line is held by its width alone");
    // The height gives a third of itself (0.3 of 0.4 inch is 0.12), the width a letter 0.6 em wide for each character (3.0 inches, 50 letters: 0.1).
    let near = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1.0e-9);
    assert!(near(label_size(10.0, 0.4, 5), 0.4 * LABEL_SHARE_OF_HEIGHT), "{:?}", label_size(10.0, 0.4, 5));
    assert!(near(label_size(3.0, 10.0, 50), 3.0 / (50.0 * LETTER_EMS)), "{:?}", label_size(3.0, 10.0, 50));
    assert!(near(label_size(3.0, 0.0, 50), 3.0 / (50.0 * LETTER_EMS)), "{:?}", label_size(3.0, 0.0, 50));
    // The smallest size that is read: the width that gives exactly four points is drawn, a hair less is not.
    let narrowest = 10.0 * LETTER_EMS * LABEL_MIN_SIZE;
    assert!(label_size(narrowest * 1.001, 0.0, 10).is_some() && label_size(narrowest * 0.999, 0.0, 10).is_none());
    let shortest = LABEL_MIN_SIZE / LABEL_SHARE_OF_HEIGHT;
    assert!(label_size(10.0, shortest * 1.001, 3).is_some() && label_size(10.0, shortest * 0.999, 3).is_none());
    assert!(label_size(LETTER_EMS * LABEL_MIN_SIZE, 0.0, 1).is_some(), "exactly four points is read");
    // No letters, no frame, no number.
    assert_eq!(label_size(10.0, 10.0, 0), None);
    for (w, h) in [(-1.0, 1.0), (1.0, -1.0), (f64::NAN, 1.0), (1.0, f64::NAN), (f64::INFINITY, 1.0), (1.0, f64::INFINITY), (f64::NEG_INFINITY, 0.0)] {
        assert_eq!(label_size(w, h, 5), None, "{w} by {h}");
    }
    assert_eq!(label_size(0.0, 0.0, 5), None, "a frame of no size has no room for letters");
}
