//! What a scene reads, reports, costs and settles: the put right of a page, the settings it gives the router, and that a scene put right equals one read whole.

mod counted;
mod diff;
mod links;
mod props;
mod read;
mod settings;
mod timed;

use crate::draw::route_scene::tests::build::{self, group, line, ours, page, placeable, shift};
use crate::draw::route_scene::tests::oracle::{self, assert_matches};
use crate::draw::route_scene::tests::{assert_same, plenty};
use crate::draw::route_scene::{MAX_SCENE_SHAPES, Scene};

/// Numbers that are not boxes: a shape at 1e300, one of no size, one whose size is 1e-300 and a connector whose route is at 1e300 are left out by the router's own checks, counted, and
/// nothing panics.
#[test]
fn hostile_numbers_are_left_out_and_nothing_panics() {
    let doc = page(
        vec![
            placeable(1, (1.0e300, 1.0e300, 1.0, 1.0)),
            placeable(2, (0.0, 0.0, 1.0e-300, 1.0e-300)),
            placeable(3, (-1.0e7, 0.0, 1.0, 1.0)),
            placeable(4, (0.0, 0.0, 1.0, 1.0)),
            ours(line(5, &[(0.0, 1.0e300), (4.0, 1.0e300)])),
            ours(line(6, &[(0.0, 0.0), (1.0, 1.0)])),
            ours(line(7, &[(0.0, 5.0), (4.0, 5.0)])),
        ],
        Vec::new(),
    );
    let scene = Scene::read(&doc, 1, &mut plenty());
    assert!(scene.obstacles().get(4).is_some() && scene.obstacles().get(1).is_none() && scene.obstacles().get(3).is_none(), "a box past 1e6 is none");
    assert_eq!(scene.wires().len(), 3, "each connector is a wire, and the router keeps the legs it can");
    assert_eq!(scene.wires().leg_count(), 1, "the leg at 1e300 and the slanted leg are left out");
    assert_eq!(scene.wires().skipped_legs(), 2);
    assert_matches(&scene, &doc, MAX_SCENE_SHAPES, "hostile numbers");
}

/// A repeated `ID` among the members of groups, and between a member and a top-level shape: the first holds it, in the order the page and its groups have, and the scene is the one read whole.
#[test]
fn a_repeated_id_among_members_is_the_first_ones() {
    let mut doc = page(
        vec![
            group(1, (0.0, 0.0, 8.0, 1.0), "8", vec![placeable(10, (0.0, 0.0, 1.0, 1.0)), placeable(10, (3.0, 0.0, 1.0, 1.0))]),
            placeable(10, (20.0, 0.0, 1.0, 1.0)),
            placeable(11, (40.0, 0.0, 1.0, 1.0)),
        ],
        Vec::new(),
    );
    let mut scene = Scene::read(&doc, 1, &mut plenty());
    assert_eq!(scene.obstacles().get(10).unwrap().rect.x0, 0.0, "the first member holds the ID");
    assert_matches(&scene, &doc, MAX_SCENE_SHAPES, "a repeated member ID");
    shift(&mut doc, 11, 0.0, 1.0);
    scene.put_right(&doc, 1, &mut plenty());
    assert_same(&scene, &Scene::read(&doc, 1, &mut plenty()), "an edit beside the repeat");
    assert_matches(&scene, &doc, MAX_SCENE_SHAPES, "an edit beside the repeat");
}

/// A kept shape is valid within the budget that is left when it fits the room it took, and one whose members were cut when it has the very budget that cut it.
#[test]
fn a_kept_shape_is_valid_when_a_read_now_would_give_what_it_gave() {
    use crate::draw::route_scene::put::fits;
    assert!(fits(1, None, 1) && fits(1, None, 2) && !fits(1, None, 0), "a plain shape needs one");
    assert!(fits(4, None, 4) && fits(4, None, 9) && !fits(4, None, 3), "a group read whole needs what it took");
    assert!(fits(0, None, 0), "a shape of no cost fits nothing left");
    assert!(fits(7, Some(7), 7) && !fits(7, Some(7), 8) && !fits(7, Some(7), 6), "a group that was cut is valid only at the budget that cut it");
    assert!(!fits(u32::MAX, None, 5) && fits(u32::MAX, None, usize::MAX) && !fits(1, Some(u32::MAX), 5));
}
