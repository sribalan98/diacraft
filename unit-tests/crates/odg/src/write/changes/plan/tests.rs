use std::collections::{HashMap, HashSet};

use super::{collect_kept, kept_bytes, longest_run, z_values};
use crate::index::{PageShapes, PageSource};
use crate::write::changes::compare::{FrameChange, PageDiff, ShapeDiff};
use crate::write::splice::shapes::route::Route;

/// The worst input to the `draw:z-index` plan: a page of `n` shapes, each with its attribute, the first deleted (so the others' places shift) or the
/// last put first, or the whole page reversed. Looking each shape up in a list of the others would be quadratic and uncharged: at 100,000 shapes it
/// would take seconds. **Counted, never timed** (the test asserted two seconds and failed once at a load of 75): the plan's own count of its steps is
/// linear, so a plan of twice the shapes takes at most 2.1 times the steps of the plan of the shapes, and each shape costs at most a bounded number.
/// A quadratic plan fails both at once.
fn steps_of_the_z_index_plan(n: u32) -> u64 {
    let before: Vec<u32> = (1..=n).collect();
    let z_was: HashMap<u32, i64> = before.iter().map(|o| (*o, i64::from(*o) * 2)).collect();
    let attr = z_was.clone();
    let survivors: Vec<u32> = (2..=n).collect();
    let reversed: Vec<u32> = survivors.iter().rev().copied().collect();
    let mut steps = 0u64;
    // The first deleted, nothing reordered: nothing to write.
    assert!(z_values(&before, &survivors, None, &z_was, &attr, &mut steps).unwrap().0.is_empty());
    // The last brought to the front of the drawing order: each shape takes the value of the place it has now.
    let mut front = vec![n];
    front.extend(2..n);
    let writes = z_values(&before, &survivors, Some(&front), &z_was, &attr, &mut steps).unwrap().0;
    assert_eq!(writes.len(), survivors.len(), "every shape takes the value of another place");
    // A whole page reversed: every shape's value changes.
    assert_eq!(
        z_values(&before, &survivors, Some(&reversed), &z_was, &attr, &mut steps).unwrap().0.len(),
        survivors.len() - usize::from(survivors.len() % 2 == 1)
    );
    steps
}

#[test]
fn the_z_index_plan_of_a_big_page_is_linear_in_the_steps_it_counts() {
    let (small, big) = (steps_of_the_z_index_plan(100_000), steps_of_the_z_index_plan(200_000));
    assert!(big * 10 <= small * 21, "twice the shapes took {big} steps against {small}: more than 2.1 times");
    assert!(big >= small * 19 / 10, "twice the shapes took {big} steps against {small}: the plan does not look at every shape");
    // Each shape costs a bounded number of steps over the three plans: about forty here.
    assert!(small <= 60 * 100_000 && big <= 60 * 200_000, "{small} and {big} steps are more than sixty a shape");
    // And a single pass is counted: one shape, a count of its own.
    let mut one = 0u64;
    z_values(&[1], &[1], None, &HashMap::from([(1, 0)]), &HashMap::new(), &mut one).unwrap();
    assert!(one > 0 && one <= 60, "{one}");
}

/// The steps the plan counts are the ones its comment says, to the step, for two small plans worked out by hand: the survivors' two maps (2 each), the drawing order now (the
/// model's, one a shape; or the baseline's, a lookup in two maps and the sort's pass, one a shape for each of the baseline's and two for each that remains), the values (two
/// a survivor), three for each shape the values reach (its place, its attribute and the value put down), and three a survivor for the read at the end. They are added to
/// what the counter held.
#[test]
fn the_z_index_plan_counts_each_pass_over_the_shapes_and_each_lookup() {
    let z_was: HashMap<u32, i64> = HashMap::from([(1, 0), (2, 1), (3, 2)]);
    // Three survivors in the order the model gives: 6 + 3 + 6 + 3 * 3 + 3 * 3.
    let mut steps = 0u64;
    z_values(&[1, 2, 3], &[1, 2, 3], Some(&[1, 3, 2]), &z_was, &HashMap::new(), &mut steps).unwrap();
    assert_eq!(steps, 6 + 3 + 6 + 9 + 9);
    // The second and fourth of five shapes deleted, the order the baseline's: 2 * 3 + 3 * 5 + 2 * 3 + 2 * 3 + 3 * 3 + 3 * 3, and the five the counter held. (The sizes are
    // such that a product is not a sum.)
    let five: HashMap<u32, i64> = HashMap::from([(1, 0), (2, 1), (3, 2), (4, 3), (5, 4)]);
    let mut steps = 5u64;
    z_values(&[1, 2, 3, 4, 5], &[1, 3, 5], None, &five, &HashMap::new(), &mut steps).unwrap();
    assert_eq!(steps, 5 + 6 + 15 + 6 + 6 + 9 + 9);
    // A plan that is refused has been counted all the same (the steps are the work, whether or not it was to the point).
    let repeated: HashMap<u32, i64> = HashMap::from([(1, 5), (2, 5), (3, 5)]);
    let mut steps = 0u64;
    assert!(z_values(&[1, 2, 3], &[1, 2, 3], Some(&[3, 2, 1]), &repeated, &repeated, &mut steps).is_err());
    assert_eq!(steps, 6 + 3 + 6 + 9 + 9);
}

/// The hand check the counted test above replaced: at 100,000 and 200,000 shapes the plan costs a bounded number of steps each, well under sixty a shape.
#[test]
#[ignore = "real time: the counted test above runs by default"]
fn the_z_index_plan_of_a_big_page_takes_less_than_two_seconds() {
    for n in [100_000u32, 200_000] {
        let steps = steps_of_the_z_index_plan(n);
        assert!(steps > 0 && steps <= 60 * u64::from(n), "{n} shapes took {steps} steps");
    }
}

#[test]
fn the_longest_run_is_what_need_not_move() {
    assert_eq!(longest_run(&[]), Vec::<usize>::new());
    assert_eq!(longest_run(&[0, 1, 2, 3]), [0, 1, 2, 3]);
    assert_eq!(longest_run(&[3, 0, 1, 2]), [0, 1, 2], "the first goes last: the others stay");
    assert_eq!(longest_run(&[1, 2, 3, 0]), [1, 2, 3]);
    assert_eq!(longest_run(&[1, 0]).len(), 1);
    assert_eq!(longest_run(&[2, 0, 3, 1, 4]).len(), 3);
    let up: Vec<usize> = (0..1000).collect();
    assert_eq!(longest_run(&up).len(), 1000);
    let down: Vec<usize> = (0..1000).rev().collect();
    assert_eq!(longest_run(&down).len(), 1);
    // A run is strictly increasing: a value that repeats is not a longer run.
    assert_eq!(longest_run(&[2, 2, 2]), [2]);
    assert_eq!(longest_run(&[0, 1, 1, 2]), [0, 1, 2]);
}

#[test]
fn a_shape_without_an_attribute_is_written_unless_the_value_it_gets_is_the_place_it_is_read_at() {
    // Three shapes in a page that carries `draw:z-index` on none of the three here: the values are their places 0, 1, 2. The model puts the
    // third second. The first keeps its place and value (no write); the other two each take the value of the place the other had.
    let (before, survivors) = (vec![1, 2, 3], vec![1, 2, 3]);
    let z_was: HashMap<u32, i64> = HashMap::from([(1, 0), (2, 1), (3, 2)]);
    let writes = z_values(&before, &survivors, Some(&[1, 3, 2]), &z_was, &HashMap::new(), &mut 0).unwrap().0;
    assert_eq!(writes, [(3, 1), (2, 2)]);
    // One with an attribute: written when the value it now gets is another, and not when it is the same.
    let attr: HashMap<u32, i64> = HashMap::from([(2, 1)]);
    let writes = z_values(&before, &survivors, Some(&[1, 3, 2]), &z_was, &attr, &mut 0).unwrap().0;
    assert_eq!(writes, [(3, 1), (2, 2)], "shape 2 had 1 and gets 2");
    let same = z_values(&before, &survivors, Some(&[1, 2, 3]), &z_was, &HashMap::from([(1, 0), (2, 1), (3, 2)]), &mut 0).unwrap().0;
    assert!(same.is_empty(), "nothing moved, so nothing is written: {same:?}");
    // Shapes with the same value cannot be told apart by the reader once the order changes: refused.
    let repeated: HashMap<u32, i64> = HashMap::from([(1, 5), (2, 5), (3, 5)]);
    assert!(z_values(&before, &survivors, Some(&[3, 2, 1]), &repeated, &repeated, &mut 0).is_err());
    // A delete with no reorder: the survivors keep the order their values gave; the third, now second by place, is written with the value it
    // had (2), since the reader would read it at its place (1) otherwise, and the first keeps place and value.
    assert_eq!(z_values(&before, &[1, 3], None, &z_was, &HashMap::new(), &mut 0).unwrap().0, [(3, 2)]);
}

/// A change of connector `id` with a route, as `classify` makes it: its `route`, and the corners the file holds when the route is one the save does not write.
fn routed(id: u32, route: Option<Route>, file_route: Option<Vec<(f64, f64)>>) -> ShapeDiff {
    ShapeDiff {
        ord: id,
        id,
        one_d: true,
        connector: true,
        group: false,
        frame: FrameChange::None,
        route,
        file_route,
        style: None,
        text: None,
        geo: None,
        alt: None,
        tier2: None,
        turned_glue: None,
        layer: None,
        sheet: std::sync::Arc::default(),
        outer: crate::read::Affine::IDENTITY,
        glue_rows: None,
        flip: None,
        extrusion: None,
        shown: Default::default(),
        shown_before: Default::default(),
        inherited: false,
    }
}

/// A page's diff with the changes `shapes` and a height `grew` inches more than the file's (the page is 10 inches high in the file).
fn page_diff(shapes: Vec<ShapeDiff>, grew: f64) -> PageDiff {
    PageDiff {
        page_at: 0,
        held_at: Some(0),
        source: PageSource::Page(0),
        height: 10.0 + grew,
        height_was: 10.0,
        unit: crate::read::values::units::LenUnit::Cm,
        size: None,
        elements: 0,
        shapes,
        deleted: Vec::new(),
        levels: Vec::new(),
        glue: Vec::new(),
        survivors: Vec::new(),
        new: Vec::new(),
        new_connects: Vec::new(),
        line_groups: HashSet::new(),
        layers: Default::default(),
        unkept: Vec::new(),
        kept_frames: Default::default(),
        faces: Vec::new(),
        glued_to_groups: Vec::new(),
        target_flips: Default::default(),
        width: 0.0,
        renumber: Vec::new(),
        layer_flags: Vec::new(),
        comments: None,
        tied: Vec::new(),
        stamped: Default::default(),
        stamped_groups: Vec::new(),
        regroup: None,
    }
}

fn page_with(kept: &[(u32, Vec<(f64, f64)>)]) -> PageShapes {
    PageShapes::new(PageSource::Page(0)).with_kept_routes(kept.iter().cloned().collect())
}

/// The index's half: the corners of the route the file holds are kept for the connector a save kept (the hop said), carried across a save that
/// does not route it again (a change of it with no route, or no change at all), replaced by a save that keeps it again, and dropped by a save that writes its route, or
/// when the connector is gone.
#[test]
fn the_routes_the_file_holds_of_the_connectors_a_save_kept_are_carried_replaced_and_dropped() {
    let old: Vec<(f64, f64)> = vec![(1.0, 2.0), (3.0, 4.0)];
    let new: Vec<(f64, f64)> = vec![(5.0, 6.0), (7.0, 8.0), (9.0, 10.0)];
    let held = page_with(&[(1, old.clone()), (2, old.clone()), (3, old.clone()), (4, old.clone()), (5, old.clone())]);
    let path =
        Route::Path(vec![crate::write::splice::shapes::route::Seg::Move((0.0, 0.0)), crate::write::splice::shapes::route::Seg::Line((1.0, 0.0))]);
    let changes = vec![
        // Kept again, the file's corners are the ones the index held: the same.
        routed(1, Some(Route::Unreadable), Some(old.clone())),
        // Written: the file holds the model's route now, no entry.
        routed(2, Some(path), None),
        // Changed in another way, not routed: carried.
        routed(3, None, None),
        // A connector that had none, kept now: the baseline's corners.
        routed(6, Some(Route::Unreadable), Some(new.clone())),
    ];
    // Connector 4 is not in the model any more; 5 is, and no change touches it.
    let kept = collect_kept(&page_diff(changes, 0.0), &held, |id| id != 4);
    let mut ids: Vec<u32> = kept.keys().copied().collect();
    ids.sort_unstable();
    assert_eq!(ids, [1, 3, 5, 6], "2 was written, 4 is gone: {kept:?}");
    assert_eq!((kept.get(&1), kept.get(&3), kept.get(&5), kept.get(&6)), (Some(&old), Some(&old), Some(&old), Some(&new)));
    // A route the save kept replaces the entry the index held (the index's own is what `classify` gave it back as the file's, so a new value is a new fact).
    let again = collect_kept(&page_diff(vec![routed(1, Some(Route::Unreadable), Some(new.clone()))], 0.0), &held, |_| true);
    assert_eq!(again.get(&1), Some(&new));
    // Nothing held and nothing kept: nothing.
    assert!(collect_kept(&page_diff(Vec::new(), 0.0), &page_with(&[]), |_| true).is_empty());
}

/// The page's height: an entry is carried **as it is** across a save of a page that grew or shrank, and one the save
/// kept is the corners `classify` gave it, as given. The corners are measured from the page's bottom, and the save shifts the file's path by what the page grew, so the
/// path the file holds is at the same corners in the page as the save leaves it.
#[test]
fn a_carried_route_is_carried_as_it_is_across_a_page_that_grew_or_shrank() {
    let old: Vec<(f64, f64)> = vec![(1.0, 2.0), (3.0, 4.0)];
    let held = page_with(&[(1, old.clone()), (3, old.clone())]);
    let now = vec![(5.0, 6.0)];
    let changes = || vec![routed(1, Some(Route::Unreadable), Some(now.clone()))];
    for grew in [2.5, -1.0, 0.0] {
        let kept = collect_kept(&page_diff(changes(), grew), &held, |_| true);
        assert_eq!(kept.get(&3), Some(&old), "carried across a page that grew by {grew}: as it was");
        assert_eq!(kept.get(&1), Some(&now), "kept by this save: as it was given");
    }
}

/// What the routes kept cost the memory a save may hold: 64 bytes for each connector and 16 for each corner.
#[test]
fn the_routes_kept_are_charged_by_the_connector_and_the_corner() {
    let kept: HashMap<u32, Vec<(f64, f64)>> = HashMap::from([(1, vec![(0.0, 0.0); 3]), (2, vec![(0.0, 0.0); 5]), (3, Vec::new())]);
    assert_eq!(kept_bytes(&kept), 3 * 64 + 8 * 16);
    assert_eq!(kept_bytes(&HashMap::new()), 0);
}
