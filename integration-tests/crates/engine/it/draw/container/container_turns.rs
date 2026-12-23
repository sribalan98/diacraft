//! The turns of a container's heading, of a lane's label and of a whole flowchart (`docs/commands/containers.md`, "Containers"): a turn writes
//! what lies on the side and nothing else of the look, so that a turn back gives the drawing there was, and what a container in a lane holds goes with its container.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::check::explain;
use diacraft_engine::draw::container::GALLERY;
use diacraft_engine::draw::container::swimlane_style::FLOWCHART_STYLES;
use diacraft_engine::draw::shape_corners;
use serde_json::json;

use crate::draw::connect::connectors::connect_wholesave::changed_parts;
use crate::draw::container::classifier_lists::{dropped, items};
use crate::draw::container::container::{add_container, members, two_in_a_container};
use crate::draw::container::swimlane::{ids, made};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

// ---- helpers ------------------------------------------------------------------------------------------------------------------------------------------------

/// The drawing as a `.vsdx` package.
fn package(s: &mut Session) -> Vec<u8> {
    let dir = Dir::new();
    let path = dir.path("drawing.vsdx");
    run(s, "file.save_as", json!({ "path": path }));
    std::fs::read(&path).unwrap()
}

/// The parts of the drawing itself that differ between two packages: the properties hold the time of the save.
fn changed(before: &[u8], after: &[u8]) -> Vec<String> {
    changed_parts(before, after).into_iter().filter(|name| !name.starts_with("/docProps/")).collect()
}

/// The drawing is what it was in `before`, whose package is `saved`: every cell holds the formula it held and its number to a hundred-millionth (a turn works a length out again, which may
/// change its last decimals), and no part of the file but the page is another.
fn assert_as_it_was(s: &mut Session, before: &Document, saved: &[u8], what: &str) {
    assert_eq!(explain(before, doc(s)), Vec::<String>::new(), "{what}: what is not as it was");
    let other: Vec<String> = changed(saved, &package(s)).into_iter().filter(|name| !name.ends_with("/pages/page1.xml")).collect();
    assert_eq!(other, Vec::<String>::new(), "{what}: the parts of the file beside the page that changed");
}

/// The middle of the shape `id` on the page.
fn middle(s: &Session, id: u32) -> (f64, f64) {
    let corners = shape_corners(doc(s), 1, id).unwrap();
    let n = f64::from(u32::try_from(corners.len()).unwrap());
    (corners.iter().map(|c| c.0).sum::<f64>() / n, corners.iter().map(|c| c.1).sum::<f64>() / n)
}

// ---- a turn and a turn back ---------------------------------------------------------------------------------------------------------------------------------

/// Whichever style a flowchart wears, a turn and a turn back leave the file as it was, its colours, its lines and its strips with it.
#[test]
fn a_flowchart_turned_and_turned_back_is_saved_as_it_was_in_every_style() {
    for style in &FLOWCHART_STYLES {
        let (mut s, r) = made("horizontal");
        run(&mut s, "swimlane.style", json!({"id": r["frame"], "style": style.id}));
        let (before, saved) = (doc(&s).clone(), package(&mut s));
        run(&mut s, "swimlane.orientation", json!({"id": r["frame"], "orientation": "vertical"}));
        assert!(!explain(&before, doc(&s)).is_empty(), "{}: the turn is no change", style.id);
        run(&mut s, "swimlane.orientation", json!({"id": r["frame"], "orientation": "horizontal"}));
        assert_as_it_was(&mut s, &before, &saved, style.id);
        assert_eq!(check_session(&s), Ok(()), "{}", style.id);
    }
}

/// The same for the labels of the lanes alone.
#[test]
fn lane_labels_turned_and_turned_back_leave_the_file_as_it_was_in_every_style() {
    for style in &FLOWCHART_STYLES {
        let (mut s, r) = made("horizontal");
        run(&mut s, "swimlane.style", json!({"id": r["frame"], "style": style.id}));
        let (before, saved) = (doc(&s).clone(), package(&mut s));
        run(&mut s, "swimlane.rotate_label", json!({"ids": ids(&r["lanes"])}));
        assert!(!explain(&before, doc(&s)).is_empty(), "{}: the turn is no change", style.id);
        run(&mut s, "swimlane.rotate_label", json!({"ids": ids(&r["lanes"])}));
        assert_as_it_was(&mut s, &before, &saved, style.id);
    }
}

/// `container.heading`: a heading moved round the four sides is back where it was, and the container looks as it did, with the colours a person gave it.
#[test]
fn a_heading_moved_round_the_four_sides_leaves_the_container_as_it_was_in_every_style() {
    for style in &GALLERY {
        let (mut s, _a, _b, c) = two_in_a_container();
        run(&mut s, "container.style", json!({"ids": [c], "style": style.id}));
        // The size stays, so that only the turn is looked at, and a colour is the person's.
        run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": "none"}));
        run(&mut s, "sheet.set_cell", json!({"id": c, "page": 1, "cell": "LineColor", "formula": "RGB(200,0,0)"}));
        run(&mut s, "container.heading", json!({"ids": [c], "side": "top"}));
        let (before, saved) = (doc(&s).clone(), package(&mut s));
        run(&mut s, "container.heading", json!({"ids": [c], "rotate": true}));
        assert!(!explain(&before, doc(&s)).is_empty(), "{}: the turn is no change", style.id);
        for _ in 0..3 {
            run(&mut s, "container.heading", json!({"ids": [c], "rotate": true}));
        }
        assert_as_it_was(&mut s, &before, &saved, style.id);
    }
}

// ---- what a lane holds --------------------------------------------------------------------------------------------------------------------------------------

/// What a lane holds directly goes over the diagonal, and what that holds, at every depth, goes the same way as its holder: a container, a container in it, a class in that and
/// the items of the class. A turn back puts each where it was.
#[test]
fn what_a_container_in_a_lane_holds_goes_the_way_the_container_goes_at_every_depth() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"lanes": 2, "phases": 0, "x": 1.0, "y": 9.0, "length": 8.0, "thickness": 4.0}));
    let lane = ids(&made["lanes"])[0];
    let class = dropped(&mut s, "uml-class.class", 4.0, 7.0);
    let inner = add_container(&mut s, json!({"ids": [class]}));
    let square = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6.2, 6.8], [6.6, 7.1]]})));
    let outer = add_container(&mut s, json!({"ids": [inner, square]}));
    // A shape joins a lane when it is dropped in it, and not when it is drawn there.
    let alone = dropped(&mut s, "rectangle", 8.0, 6.0);
    let named = items(&mut s, class);
    let whole: Vec<u32> = std::iter::once(class).chain(named.iter().copied()).collect();
    assert_eq!((members(&mut s, outer), members(&mut s, inner)), (vec![inner, square], whole), "the fixture: a container in a container");
    assert_eq!(members(&mut s, lane), [outer, alone], "the fixture: the lane holds the outer one and a shape beside it");
    assert_eq!(named.len(), 3, "the fixture: a class of three items");

    let inside: Vec<u32> = [inner, square, class].into_iter().chain(named).collect();
    let places = |s: &Session| -> Vec<(f64, f64)> { [outer, alone].iter().chain(&inside).map(|id| middle(s, *id)).collect() };
    let was = places(&s);
    run(&mut s, "swimlane.orientation", json!({"id": made["frame"], "orientation": "vertical"}));
    let now = places(&s);
    let ways: Vec<(f64, f64)> = now.iter().zip(&was).map(|(now, was)| (now.0 - was.0, now.1 - was.1)).collect();
    let same = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6;
    assert!(!same(ways[0], ways[1]), "the shape beside the container goes over the diagonal by itself: {ways:?}");
    for (id, way) in inside.iter().zip(&ways[2..]) {
        assert!(same(*way, ways[0]), "shape {id} went by {way:?}, and the container that holds it by {:?}", ways[0]);
    }
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "swimlane.orientation", json!({"id": made["frame"], "orientation": "horizontal"}));
    for (now, was) in places(&s).into_iter().zip(was) {
        assert!(same(now, was), "turned back, a shape is at {now:?} and was at {was:?}");
    }
}
