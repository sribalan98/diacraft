use super::*;

const NONE: SizeLocks = SizeLocks { width: false, height: false, aspect: false };
const WIDTH: SizeLocks = SizeLocks { width: true, height: false, aspect: false };
const HEIGHT: SizeLocks = SizeLocks { width: false, height: true, aspect: false };
const ASPECT: SizeLocks = SizeLocks { width: false, height: false, aspect: true };

fn to(width: f64, height: f64, held: bool) -> Sizes {
    Sizes::To { width, height, held }
}

/// A kept axis keeps its length, `LockAspect` goes by the axis that changes, and two locks that keep the size whole refuse.
#[test]
fn the_size_locks_keep_an_axis_or_the_proportions_or_the_whole_size() {
    assert_eq!(NONE.size((2.0, 1.0), (Some(3.0), Some(4.0))), to(3.0, 4.0, false));
    assert_eq!(WIDTH.size((2.0, 1.0), (Some(3.0), Some(4.0))), to(2.0, 4.0, true));
    assert_eq!(HEIGHT.size((2.0, 1.0), (Some(3.0), Some(4.0))), to(3.0, 1.0, true));
    assert_eq!(ASPECT.size((2.0, 1.0), (Some(3.0), Some(1.0))), to(3.0, 1.5, true));
    assert_eq!(ASPECT.size((2.0, 1.0), (None, Some(2.0))), to(4.0, 2.0, true));
    assert_eq!(ASPECT.size((2.0, 1.0), (Some(4.0), Some(2.0))), to(4.0, 2.0, false), "a size in proportion is not held");
    assert_eq!(ASPECT.size((2.0, 1.0), (Some(4.0), Some(0.5))), Sizes::Kept, "twice as wide and half as high is a factor of 1");
    assert_eq!(WIDTH.size((2.0, 1.0), (None, Some(3.0))), to(2.0, 3.0, false), "an axis not asked for is not held");
    assert_eq!(WIDTH.size((2.0, 1.0), (Some(3.0), None)), Sizes::Kept, "the one axis asked for is locked");
    assert_eq!(WIDTH.size((2.0, 1.0), (Some(3.0), Some(1.0))), Sizes::Kept);
    let both = SizeLocks { width: true, height: true, aspect: false };
    assert_eq!(both.size((2.0, 1.0), (Some(3.0), None)), Sizes::Refused);
    assert_eq!(both.size((2.0, 1.0), (Some(2.0), Some(1.0))), to(2.0, 1.0, false), "no change is no refusal");
    assert_eq!(SizeLocks { width: true, height: false, aspect: true }.size((2.0, 1.0), (None, Some(3.0))), Sizes::Refused);
}
