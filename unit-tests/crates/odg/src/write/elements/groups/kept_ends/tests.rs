use diacraft_doc::{Cell, CellName, Sheet};

use super::super::super::own::{self, PageTurn};
use super::super::{ATTR_ENDS, KeptFrame};
use super::KeptEnds;

/// A sheet with the cells `cells`, each a number.
fn sheet(cells: &[(&str, f64)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::read(None, Some(&value.to_string()), None, None, &mut 1_000));
    }
    sheet
}

/// A line of 2 inches from (3, 4), half an inch high, that is turned by `angle` and flipped as `flips` say.
fn line(angle: f64, flips: (f64, f64)) -> Sheet {
    let (dx, dy) = (2.0 * angle.cos(), 2.0 * angle.sin());
    sheet(&[
        ("PinX", 3.0 + dx / 2.0),
        ("PinY", 4.0 + dy / 2.0),
        ("Width", 2.0),
        ("Height", 0.5),
        ("LocPinX", 1.0),
        ("LocPinY", 0.25),
        ("Angle", angle),
        ("FlipX", flips.0),
        ("FlipY", flips.1),
        ("BeginX", 3.0),
        ("BeginY", 4.0),
        ("EndX", 3.0 + dx),
        ("EndY", 4.0 + dy),
    ])
}

#[track_caller]
fn assert_near(a: (f64, f64), b: (f64, f64), what: &str) {
    assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9, "{what}: {a:?} against {b:?}");
}

/// The ends are kept in the group's own frame whatever its turn and its flips, their text reads back as they are, and the group's frame takes them to where the sheet has them.
#[test]
fn the_ends_are_kept_in_the_groups_own_frame_and_the_frame_gives_them_back() {
    for (angle, flips) in [(0.0, (0.0, 0.0)), (0.7, (0.0, 0.0)), (-2.5, (0.0, 1.0)), (0.7, (1.0, 0.0)), (1.2, (1.0, 1.0))] {
        let what = format!("turned by {angle}, flips {flips:?}");
        let sheet = line(angle, flips);
        let kept = KeptEnds::of(&sheet).unwrap_or_else(|| panic!("{what}: ends to keep"));
        // Flipped left to right, the begin is at the right side of the frame.
        let (left, right) = if flips.0 == 1.0 { (2.0, 0.0) } else { (0.0, 2.0) };
        assert_near(kept.begin, (left, 0.25), &what);
        assert_near(kept.end, (right, 0.25), &what);
        let (name, text) = kept.attr();
        assert_eq!(name, ATTR_ENDS);
        let read = KeptEnds::parse(&text).unwrap_or_else(|| panic!("{what}: {text} reads"));
        assert_eq!(read.attr().1, text, "{what}: what is read is written as it was");
        let map = own::local_to_parent(&sheet).unwrap();
        let [begin, end] = read.placed(&map);
        assert_near(begin, (3.0, 4.0), &what);
        assert_near(end, (3.0 + 2.0 * angle.cos(), 4.0 + 2.0 * angle.sin()), &what);
    }
}

/// A shape without a begin has none to keep, and neither has one whose end is no number an entry can say.
#[test]
fn a_sheet_without_a_begin_and_one_whose_ends_are_not_numbers_have_none_to_keep() {
    assert_eq!(KeptEnds::of(&sheet(&[("PinX", 1.0), ("Width", 2.0)])), None);
    let mut text = line(0.0, (0.0, 0.0));
    text.cells.insert(CellName::new("EndX"), Cell::read(None, Some("over there"), None, None, &mut 1_000));
    assert_eq!(KeptEnds::of(&text), None);
    let mut far = line(0.0, (0.0, 0.0));
    far.cells.insert(CellName::new("EndX"), Cell::read(None, Some("1e300"), None, None, &mut 1_000));
    assert_eq!(KeptEnds::of(&far), None);
}

#[test]
fn an_attribute_that_is_not_four_numbers_reads_as_no_ends() {
    for bad in ["", "1 2 3", "1 2 3 4 5", "1 2 3 x", "1 2 3 NaN", "1 2 3 inf", "1 2 3 1e300"] {
        assert_eq!(KeptEnds::parse(bad), None, "{bad:?}");
    }
    assert_eq!(KeptEnds::parse("0 0.25 2 0.25"), Some(KeptEnds { begin: (0.0, 0.25), end: (2.0, 0.25) }));
}

/// A group read as the box of its members is upright and as large as that box: each end is as far from the box's middle, along the page's axes, as it was from the members' middle.
#[test]
fn the_ends_beside_other_members_are_as_far_from_their_middle_as_they_were() {
    // The members take up (0.5, 0) to (1.5, 1) of a frame 2 by 1: their middle is (1, 0.5), and the ends are 1 inch to its left and to its right.
    let ends = KeptEnds { begin: (0.0, 0.5), end: (2.0, 0.5) };
    let frame = |turn| KeptFrame { members: (0.5, 0.0, 1.5, 1.0), size: (2.0, 1.0), pin: (1.0, 0.5), turn, own_turn: None };
    let upright = ends.in_box_of_members(&frame(None), (4.0, 3.0));
    assert_near(upright.begin, (1.0, 1.5), "the begin");
    assert_near(upright.end, (3.0, 1.5), "the end");
    // Turned a quarter counterclockwise on the page, the begin is below the middle and the end above it.
    let quarter = PageTurn { angle: std::f64::consts::FRAC_PI_2, flips: (1.0, 1.0) };
    let turned = ends.in_box_of_members(&frame(Some(quarter)), (4.0, 3.0));
    assert_near(turned.begin, (2.0, 0.5), "the begin of the turned group");
    assert_near(turned.end, (2.0, 2.5), "the end of the turned group");
    // Flipped left to right, the begin is at the right.
    let flipped = PageTurn { angle: 0.0, flips: (-1.0, 1.0) };
    let mirrored = ends.in_box_of_members(&frame(Some(flipped)), (4.0, 3.0));
    assert_near(mirrored.begin, (3.0, 1.5), "the begin of the flipped group");
    assert_near(mirrored.end, (1.0, 1.5), "the end of the flipped group");
}
