use super::*;

/// A frame of 2 by 1 with its lower left corner at the origin, and the same turned by 30 degrees about it.
const SQUARE: [P; 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];

fn turned(p: P) -> P {
    let (s, c) = std::f64::consts::FRAC_PI_6.sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

#[test]
fn four_places_at_the_middles_of_the_sides_in_turn_are_the_standard_points() {
    let [top, left, bottom, right] = [(1.0, 1.0), (0.0, 0.5), (1.0, 0.0), (2.0, 0.5)];
    // As the `.odg` reader makes them, after a flip (the other way round), and from another side (DiaCraft's Rectangle: bottom first).
    for places in [[top, left, bottom, right], [top, right, bottom, left], [bottom, right, top, left]] {
        assert!(at_side_middles(&SQUARE, places), "{places:?}");
        assert!(at_side_middles(&SQUARE.map(turned), places.map(turned)), "turned with its shape: {places:?}");
    }
    // The box of a turned shape's outline, square to the page: (-0.5, 0) to (2.5, 2).
    assert!(at_side_middles(&SQUARE.map(turned), [(1.0, 2.0), (-0.5, 1.0), (1.0, 0.0), (2.5, 1.0)]));
}

#[test]
fn other_places_are_not() {
    let [top, left, bottom, right] = [(1.0, 1.0), (0.0, 0.5), (1.0, 0.0), (2.0, 0.5)];
    // Not each beside the one before: the second is opposite the first.
    assert!(!at_side_middles(&SQUARE, [right, left, top, bottom]));
    // A BPMN task's first rows: three on the left side and one on the top.
    assert!(!at_side_middles(&SQUARE, [(0.0, 0.75), (0.0, 0.5), (0.0, 0.25), (0.5, 1.0)]));
    // The four corners.
    assert!(!at_side_middles(&SQUARE, [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]));
    // One side's point off its middle.
    assert!(!at_side_middles(&SQUARE, [(1.25, 1.0), left, bottom, right]));
    // Four places at one point, and a place that is no number.
    assert!(!at_side_middles(&SQUARE, [top; 4]));
    assert!(!at_side_middles(&SQUARE, [(f64::NAN, 1.0), left, bottom, right]));
}

/// The evaluator lists the shapes of a page when a formula first names one. That is done once for the ends of all connectors, and what an end costs does not grow with the page.
#[test]
fn the_page_is_listed_once_for_all_the_ends_that_are_looked_at() {
    let edges: String = (1..400).map(|at| format!("n{} -> n{at};", at - 1)).collect();
    let doc = crate::dotfile::read_unattended(format!("digraph {{ {edges} }}").as_bytes(), "a.dot").unwrap().unwrap().0;
    let page = doc.page(1).unwrap();
    assert_eq!(page.shapes.len(), 799);
    let reader = Reader::new(&doc);
    let steps_of = |connectors: usize| {
        let all: BTreeSet<u32> = page.connects.iter().map(|row| row.from_sheet).collect();
        let followers: BTreeSet<u32> = all.into_iter().take(connectors).collect();
        let mut paths = Located::default();
        paths.find(&doc, 1, followers.iter().copied()).unwrap();
        let mut steps = 1 << 30;
        let found = unplaced_ends(&doc, &reader, 1, &followers, &paths, &mut steps, false).unwrap();
        assert_eq!(found.values().map(Vec::len).sum::<usize>(), 2 * connectors);
        (1_u64 << 30) - steps
    };
    let each = (steps_of(300) - steps_of(100)) / 400;
    assert!(each < 200, "{each} steps for an end on a page of 799 shapes");
}
