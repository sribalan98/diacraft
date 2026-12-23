use std::time::Instant;

use super::*;

/// The built-in masters, each turned 30 degrees alone on a page: what the box round its paths costs.
pub(super) fn measure_masters_turned_alone() {
    let (mut worst, mut sum) = (diacraft_engine::snap::OutlineWork::default(), diacraft_engine::snap::OutlineWork::default());
    let mut masters = 0usize;
    let mut by_cost = Vec::new();
    for spec in diacraft_engine::stencil::all_masters() {
        let mut doc = page_of(&[]);
        let Ok(info) = drop_shape(&mut doc, 1, spec, 5.0, 5.0) else { continue };
        turn_shapes(&mut doc, 1, &[info.id], Turn::To(30.0_f64.to_radians()), None).unwrap();
        let page = SnapPage::read(&doc, 1).unwrap();
        let index = page.shapes(&doc);
        if index.bounds_by_paths + index.bounds_by_corners == 0 {
            continue;
        }
        let c = index.box_cost;
        masters += 1;
        by_cost.push((c.points, c.elements, c.curve_work, c.bytes, spec.id, index.bounds_by_paths, index.bounds_by_corners));
        worst = diacraft_engine::snap::OutlineWork {
            points: worst.points.max(c.points),
            elements: worst.elements.max(c.elements),
            curve_work: worst.curve_work.max(c.curve_work),
            bytes: worst.bytes.max(c.bytes),
            ..worst
        };
        sum = diacraft_engine::snap::OutlineWork {
            bytes: sum.bytes + c.bytes,
            points: sum.points + c.points,
            elements: sum.elements + c.elements,
            curve_work: sum.curve_work + c.curve_work,
            ..sum
        };
    }
    by_cost.sort();
    eprintln!("MASTERS {masters} turned alone: the five dearest by points: {:?}", &by_cost[by_cost.len().saturating_sub(5)..]);
    eprintln!(
        "MASTERS worst a shape: points {} elements {} curve_work {} bytes {}; mean a shape: points {:.1} elements {:.1} curve_work {:.0} bytes {:.1}",
        worst.points,
        worst.elements,
        worst.curve_work,
        worst.bytes,
        sum.points as f64 / masters as f64,
        sum.elements as f64 / masters as f64,
        sum.curve_work as f64 / masters as f64,
        sum.bytes as f64 / masters as f64
    );
}

/// A crowded page: 5,000 turned shapes, the masters in turn.
pub(super) fn measure_crowded_page() -> Document {
    let specs: Vec<_> = diacraft_engine::stencil::all_masters().filter(|m| !m.is_connector()).collect();
    let mut doc = page_of(&[]);
    for i in 0..5_000usize {
        let (x, y) = ((i % 100) as f64 * 1.5 + 1.0, (i / 100) as f64 * 1.5 + 1.0);
        let info = drop_shape(&mut doc, 1, specs[i % specs.len()], x, y).unwrap();
        turn_shapes(&mut doc, 1, &[info.id], Turn::To((10.0 + (i % 7) as f64 * 11.0).to_radians()), None).unwrap();
    }
    let started = Instant::now();
    let page = SnapPage::read(&doc, 1).unwrap();
    let index = page.shapes(&doc);
    let took = started.elapsed();
    eprintln!(
        "CROWDED 5000 stock shapes turned: page read {:.1} ms; by paths {} by corners {} cost {:?}",
        took.as_secs_f64() * 1e3,
        index.bounds_by_paths,
        index.bounds_by_corners,
        index.box_cost
    );
    doc
}

/// The same page with no shape turned, as the yardstick: the frames alone.
pub(super) fn measure_crowded_page_unturned(doc: &Document) {
    let flat = {
        let mut flat = doc.clone();
        let ids: Vec<u32> = (1..=5_000).collect();
        // `Turn::To(0)` on all of them, one at a time through the same function.
        for id in &ids {
            turn_shapes(&mut flat, 1, &[*id], Turn::To(0.0), None).unwrap();
        }
        flat
    };
    let started = Instant::now();
    let page = SnapPage::read(&flat, 1).unwrap();
    let index = page.shapes(&flat);
    eprintln!(
        "CROWDED same page, none turned: page read {:.1} ms; by paths {} by corners {}",
        started.elapsed().as_secs_f64() * 1e3,
        index.bounds_by_paths,
        index.bounds_by_corners
    );
}

/// Hostile pages: 5,000 turned instances of a master that is dear to build in one thing each.
pub(super) fn measure_hostile_pages() {
    for (what, doc) in [
        ("400 rows of LineTo", turned_instances_of_a_big_master(5_000, 400)),
        ("a NURBS of 700 tuples (30 KB)", turned_instances_of_constructors(5_000, 700, 0, 3, 0)),
        ("a polyline of 3,000 points (50 KB)", turned_instances_of_constructors(5_000, 0, 3_000, 3, 0)),
        ("both constructors", turned_instances_of_constructors(5_000, 700, 3_000, 3, 0)),
        ("a NURBS of 700 tuples of degree 25 (30 KB)", turned_instances_of_constructors(5_000, 700, 0, 25, 0)),
    ] {
        let started = Instant::now();
        let page = SnapPage::read(&doc, 1).unwrap();
        let index = page.shapes(&doc);
        let took = started.elapsed();
        eprintln!(
            "HOSTILE 5000 turned instances of {what}: page read {:.1} ms; by paths {} by corners {} cost {:?}",
            took.as_secs_f64() * 1e3,
            index.bounds_by_paths,
            index.bounds_by_corners,
            index.box_cost
        );
    }
}
