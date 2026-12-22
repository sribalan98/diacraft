//! Counted twins of the counted tests, run by hand beside a **yardstick**, the plain work the same page costs to read: a pass over the page's top-level shapes reading
//! forty cells of each through the model's own reader, which is what reading a shape's box and flags comes to.
//! Run by hand with `cargo nextest run -p diacraft-engine --lib --run-ignored only --no-capture -E 'test(/route_scene::scene::tests::timed::/)'`.

use diacraft_doc::{Document, Owner, ShapeRef, SheetRef};

use super::build::{boxed, nudge_at, page, shift};
use super::plenty;
use crate::draw::read::Reader;
use crate::draw::route_scene::{Reads, Scene};

/// The yardstick: forty cells of each top-level shape of page 1, read through the model's reader, counted.
fn yardstick(doc: &Document) -> u64 {
    let reader = Reader::new(doc);
    let mut sum = 0.0;
    let mut cells = 0_u64;
    for at in 0..doc.page(1).map_or(0, |p| p.shapes.len()) {
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![u32::try_from(at).unwrap_or(0)] });
        for name in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "ObjType"].iter().cycle().take(40) {
            sum += reader.number(&sheet, name);
            cells += 1;
        }
    }
    std::hint::black_box(sum);
    cells
}

fn delta(now: Reads, before: Reads) -> Reads {
    Reads {
        walked: now.walked - before.walked,
        shapes: now.shapes - before.shapes,
        peeks: now.peeks - before.peeks,
        lines: now.lines - before.lines,
        connect_rows: now.connect_rows - before.connect_rows,
        route_rows: now.route_rows - before.route_rows,
        whole: now.whole - before.whole,
    }
}

fn boxes(n: u32) -> Document {
    page((1..=n).map(|k| boxed(k, (f64::from(k % 200) * 3.0, f64::from(k / 200) * 3.0, 1.0, 1.0)).cell("ObjType", "1")).collect(), Vec::new())
}

#[test]
#[ignore = "counts the same pages beside the yardstick; run by hand"]
fn the_first_read_a_second_put_right_and_an_edit_of_every_shape_beside_the_yardstick() {
    let mut doc = boxes(10_000);
    let plain = yardstick(&doc);
    let mut work = plenty();
    let mut scene = Scene::read(&doc, 1, &mut work);
    let first = work.spent();
    let first_reads = scene.reads();
    shift(&mut doc, 4_321, 0.0, 0.25);
    let before = scene.reads();
    let mut work = plenty();
    scene.put_right(&doc, 1, &mut work);
    let second = work.spent();
    let second_reads = delta(scene.reads(), before);
    for at in 0..10_000 {
        nudge_at(&mut doc, at, 0.25);
    }
    let before = scene.reads();
    let mut work = plenty();
    scene.put_right(&doc, 1, &mut work);
    let every = work.spent();
    let every_reads = delta(scene.reads(), before);
    eprintln!("COUNTED yardstick {plain} cells; first read {first} steps; one move {second} steps; every shape moved {every} steps");
    assert!(first <= plain * 6, "the first read costs {first} steps against the yardstick's {plain} cells");
    assert!(
        second_reads.shapes * 20 <= first_reads.shapes,
        "a put right after one move looks at {} shapes against the first read's {}",
        second_reads.shapes,
        first_reads.shapes
    );
    assert!(
        every_reads.shapes <= first_reads.shapes * 3,
        "an edit of every shape looks at {} shapes against the first read's {}",
        every_reads.shapes,
        first_reads.shapes
    );
}

#[test]
#[ignore = "counts the same pages beside the yardstick; run by hand"]
fn a_page_of_30000_shapes_costs_no_more_than_the_cap_and_the_compares() {
    let ten = boxes(10_000);
    let thirty = boxes(30_000);
    let mut base_work = plenty();
    let base = Scene::read(&ten, 1, &mut base_work);
    let base_steps = base_work.spent();
    let base_reads = base.reads();
    let mut work = plenty();
    let mut scene = Scene::read(&thirty, 1, &mut work);
    let first = work.spent();
    let first_reads = scene.reads();
    let mut next = thirty.clone();
    shift(&mut next, 77, 0.0, 0.25);
    let before = scene.reads();
    let mut work = plenty();
    scene.put_right(&next, 1, &mut work);
    let again = work.spent();
    let again_reads = delta(scene.reads(), before);
    eprintln!(
        "COUNTED 10,000 shapes {base_steps} steps and {} shapes; 30,000 shapes {first} steps and {} shapes; one move after it {again} steps and {} shapes",
        base_reads.shapes, first_reads.shapes, again_reads.shapes
    );
    assert!(first <= base_steps * 3, "30,000 shapes cost {first} steps against the 10,000's {base_steps}");
    assert!(
        again_reads.shapes * 10 <= first_reads.shapes,
        "an edit after the first read looks at {} shapes against {}",
        again_reads.shapes,
        first_reads.shapes
    );
}

/// The counted twin of `a_wide_group_is_not_read_past_the_work_the_put_right_has_left`: a put right with one step left for the members of a group of 10,000 reads one of them, and costs a small
/// part of the read of the whole group (it does not read up to the cap of 10,000 members before the work is asked).
#[test]
#[ignore = "counts the same pages beside the whole read; run by hand"]
fn a_put_right_with_one_step_left_for_a_wide_group_costs_a_fraction_of_reading_it() {
    let members: Vec<_> = (1..=10_000u32).map(|k| super::build::placeable(100_000 + k, (f64::from(k % 100), f64::from(k / 100), 0.5, 0.5))).collect();
    let doc = page(vec![super::build::group(1, (0.0, 0.0, 100.0, 100.0), "8", members)], Vec::new());
    let mut whole_work = plenty();
    let _ = Scene::read(&doc, 1, &mut whole_work);
    let whole = whole_work.spent();
    let mut short_work = diacraft_route::Work::new(3);
    let stopped = {
        let mut scene = Scene::new(1);
        scene.put_right(&doc, 1, &mut short_work).incomplete
    };
    let short = short_work.spent();
    eprintln!("COUNTED a group of 10,000 members read whole {whole} steps; with three steps of work {short} steps");
    assert!(stopped, "three steps are not the group");
    assert!(short * 50 <= whole, "a put right with three steps costs {short} steps against {whole} for the group read whole");
}

#[test]
#[ignore = "counts the same pages beside the yardstick; run by hand"]
fn a_page_of_10000_shapes_and_10000_connectors_and_deep_groups_beside_the_yardstick() {
    let mut doc = super::counted::big();
    let plain = yardstick(&doc);
    let mut work = plenty();
    let mut scene = Scene::read(&doc, 1, &mut work);
    let first = work.spent();
    let first_reads = scene.reads();
    shift(&mut doc, 4_321, 0.0, 0.25);
    let before = scene.reads();
    let mut work = plenty();
    scene.put_right(&doc, 1, &mut work);
    let second = work.spent();
    let second_reads = delta(scene.reads(), before);
    for at in 0..20_000 {
        nudge_at(&mut doc, at, 0.25);
    }
    let before = scene.reads();
    let mut work = plenty();
    scene.put_right(&doc, 1, &mut work);
    let every = work.spent();
    let every_reads = delta(scene.reads(), before);
    // 150 nested groups, and one of 20,000 members.
    let mut inner = super::build::placeable(1_000, (0.0, 0.0, 1.0, 1.0));
    for level in 0..150u32 {
        inner = super::build::group(900 - level, (0.0, 0.0, 4.0, 4.0), "8", vec![inner]);
    }
    let deep = page(vec![inner], Vec::new());
    let members: Vec<_> = (1..=20_000u32).map(|k| super::build::placeable(100_000 + k, (f64::from(k % 100), f64::from(k / 100), 0.5, 0.5))).collect();
    let wide = page(vec![super::build::group(1, (0.0, 0.0, 100.0, 200.0), "8", members)], Vec::new());
    let mut deep_work = plenty();
    let _ = Scene::read(&deep, 1, &mut deep_work);
    let deep_read = deep_work.spent();
    let mut wide_work = plenty();
    let _ = Scene::read(&wide, 1, &mut wide_work);
    let wide_read = wide_work.spent();
    eprintln!(
        "COUNTED yardstick {plain} cells; first read {first} steps; one move {second} steps; every shape moved {every} steps; 150 deep groups {deep_read} steps; a group of 20,000 members {wide_read} steps"
    );
    assert!(first <= plain * 8, "the first read costs {first} steps against the yardstick's {plain} cells");
    assert!(
        second_reads.shapes * 10 <= first_reads.shapes,
        "one move looks at {} shapes against the first read's {}",
        second_reads.shapes,
        first_reads.shapes
    );
    assert!(
        every_reads.shapes <= first_reads.shapes * 3,
        "an edit of every shape looks at {} shapes against the first read's {}",
        every_reads.shapes,
        first_reads.shapes
    );
    assert!(deep_read * 100 <= first, "150 nested groups cost {deep_read} steps against {first}");
    assert!(wide_read <= first, "a group of 20,000 members costs {wide_read} steps against {first}");
}
