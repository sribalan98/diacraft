//! Original contract vectors, not observations of another application.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use serde_json::json;

use super::flowchart_tests::{blank, id_of, ink_near, px, render, run};
use super::{MasterSpec, Outline, find_master, find_master_in, stencils};
use crate::Session;

/// The first batch's Gane-Sarson masters (`synthetic::legacy`), which a test reads while it holds `synthetic::legacy::install()`.
const LEGACY_GANE_SARSON: [&str; 4] =
    ["legacy.gane-sarson.interface", "legacy.gane-sarson.process", "legacy.gane-sarson.data-store", "legacy.gane-sarson.data-flow"];

/// The stencils of the first batches (the seven a new session opens). The second batch's stencils are shipped after them, and have their own tests (`network/tests.rs` and the like).
fn first_seven() -> impl Iterator<Item = &'static super::StencilSpec> {
    stencils().iter().filter(|s| s.default_open)
}

/// The masters of this batch that DiaCraft draws as it did: the General family draws the observed figures of Decorative Shapes (`family_general`), which its own tests hold, and leaves
/// the 8-Point Star and the Burst.
pub(super) fn batch() -> impl Iterator<Item = &'static MasterSpec> {
    // Left out: Arrow Shapes' ordinals 9 to 35, which their specification's vectors check (`family_flowchart/tests.rs`), the Cross-Functional
    // masters, whose drop makes a structure or a part of one (`integration-tests/crates/engine/it/stencil/model/stencil_xfunc.rs`), and the
    // catalogued ones, which the General family holds.
    // Gane-Sarson's masters here are their first-batch forms, test-only legacy masters: their spec draws them anew (`family_software_notation`).
    first_seven()
        .skip(2)
        .flat_map(|stencil| stencil.masters())
        .filter(|m| !(m.identity.0 == 5 && m.identity.1 > 8) && m.identity.0 != 7 && m.catalog().is_none())
        .chain(LEGACY_GANE_SARSON.iter().filter_map(|id| super::synthetic::legacy::master(id)))
}

pub(super) fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y})))
}

pub(super) fn shape(s: &Session, id: u32) -> &diacraft_doc::Shape {
    let doc = s.document().unwrap();
    doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap()
}

fn geometry_number(s: &Session, id: u32, row: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(doc)
        .resolve(&sheet, &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), name))
        .unwrap()
        .value
        .cell
        .unwrap()
        .value
        .as_ref()
        .unwrap()
        .number()
        .unwrap()
}

pub(super) fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} != {b}");
}

/// The GUID text of the series and ordinal a master's descriptor declares: the `BaseID` it writes, but for a master renewed, which writes a new ordinal and keeps this place in its
/// tables (`catalogue_tests::renewed` holds what it writes).
fn declared(master: &MasterSpec) -> String {
    let (series, at) = master.identity;
    format!("{{D1AC{series:04X}-0000-4000-8000-{at:012X}}}")
}

#[test]
fn catalogue_identity_and_process_lookup_remain_compatible() {
    // Basic Flowchart, Arrow Shapes, Gane-Sarson, the Cross-Functional Flowchart's and the Organization Chart's masters: five appended to Basic
    // Flowchart (ordinals 19 to 23), twenty-seven to Arrow Shapes (ordinals 9 to 35), and the Cross-Functional parts; Basic and Decorative Shapes' earlier ones are held by their
    // identities below, and their observed inventory by their family's tests.
    let counts: Vec<usize> = first_seven().map(|s| s.masters().len()).collect();
    // The Organization Chart Shapes keep the ordinals of their six positions and gain the Outline family's nine other masters.
    assert_eq!([counts[1], counts[3], counts[4], counts[5], counts[6]], [23, 35, 4, 7, 15]);
    for (ordinal, master) in stencils()[1].masters().iter().enumerate() {
        assert_eq!(declared(master), format!("{{D1AC0002-0000-4000-8000-{:012X}}}", ordinal + 1));
    }
    // The masters Basic and Decorative Shapes hold keep the ordinals their descriptors declare wherever they stand; one drawn anew writes another
    // identity (below).
    let basic = [
        "rectangle",
        "square",
        "ellipse",
        "circle",
        "triangle",
        "right_triangle",
        "diamond",
        "pentagon",
        "hexagon",
        "octagon",
        "parallelogram",
        "trapezoid",
    ];
    let decorative = [
        "decorative.star-5",
        "decorative.star-6",
        "decorative.star-8",
        "decorative.burst",
        "decorative.heart",
        "decorative.lightning-bolt",
        "decorative.cross",
    ];
    for (series, ids) in [(1, &basic[..]), (4, &decorative[..])] {
        for (ordinal, id) in ids.iter().enumerate() {
            let master = find_master(id).unwrap();
            if matches!(*id, "pentagon" | "decorative.star-6" | "decorative.heart" | "decorative.cross") {
                continue;
            }
            assert_eq!(declared(master), format!("{{D1AC000{series}-0000-4000-8000-{:012X}}}", ordinal + 1), "{id}");
        }
    }
    // Pentagon (ordinal 56 of series 1), the 6-Point Star, Heart and Cross (24 to 26 of series 4) were drawn anew (S-R8, S-R10); Heart writes that
    // identity alone, and the three Basic Shapes holds write the ordinals item 1 gave them (`meta/renewed.rs`), each alone.
    for (id, now) in [
        ("pentagon", "{D1AC0001-0000-4000-8000-000000000048}"),
        ("decorative.star-6", "{D1AC0004-0000-4000-8000-000000000021}"),
        ("decorative.heart", "{D1AC0004-0000-4000-8000-000000000019}"),
        ("decorative.cross", "{D1AC0004-0000-4000-8000-000000000022}"),
    ] {
        let master = find_master(id).unwrap();
        assert_eq!(master.guid(), now, "{id}");
        assert_eq!(master.identities(), [now], "{id}");
    }
    // Up Ribbon, the generic Ribbon rebuilt, has an identity of its own (ordinal 23) and not the Ribbon's (ordinal 8).
    let up_ribbon = find_master("decorative.ribbon").unwrap();
    assert_eq!(up_ribbon.guid(), "{D1AC0004-0000-4000-8000-000000000017}");
    assert_eq!(up_ribbon.identities(), [up_ribbon.guid()]);
    assert_eq!(find_master("Process").unwrap().id, "process");
    assert_eq!(find_master("gane-sarson.process").unwrap().identity, (6, 2));
    assert_eq!(find_master_in(&stencils()[4], "Process").unwrap().id, "gane-sarson.process");
    // Arrows 5, Gane-Sarson 6, Cross-Functional Flowchart 7 and Organization Chart 8: each library its own series.
    // The Cross-Functional masters are listed in their specification's order, the Swimlane and the Separator keeping the ordinals they have.
    for (namespace, stencil) in (5..=8).zip(stencils().iter().skip(3)) {
        for (at, master) in stencil.masters().iter().enumerate() {
            let ordinal = if namespace == 7 { [1, 3, 2, 4, 5, 6, 7][at] } else { at + 1 };
            assert_eq!(declared(master), format!("{{D1AC000{namespace}-0000-4000-8000-{ordinal:012X}}}"));
        }
    }
}

#[test]
fn polygons_are_bounded_simple_and_have_the_specified_star_radii() {
    let cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    // The polygons of the batch: the Decorative and Arrow Shapes it holds. Bent Arrow is drawn to its specification, as formulas with a handle.
    for spec in
        batch().take_while(|spec| spec.id.starts_with("decorative.") || spec.id.starts_with("arrows.")).filter(|spec| spec.id != "arrows.bent")
    {
        let Outline::Polygon(vertices) = spec.outline else { panic!("{} is not a polygon", spec.id) };
        assert!((6..=64).contains(&vertices.len()));
        if spec.id.starts_with("arrows.") {
            assert!(vertices.len() <= 32);
        }
        assert!(vertices.iter().all(|(x, y)| (0.0..=1.0).contains(x) && (0.0..=1.0).contains(y)), "{}", spec.id);
        for i in 0..vertices.len() {
            let (a, b) = (vertices[i], vertices[(i + 1) % vertices.len()]);
            for j in i + 2..vertices.len() {
                if i == 0 && j + 1 == vertices.len() {
                    continue;
                }
                let (c, d) = (vertices[j], vertices[(j + 1) % vertices.len()]);
                assert!(!(cross(a, b, c) * cross(a, b, d) < -1e-12 && cross(c, d, a) * cross(c, d, b) < -1e-12), "{} crosses itself", spec.id);
            }
        }
    }
    for (id, n, inner) in [("decorative.star-8", 8, 0.28), ("decorative.burst", 12, 0.39)] {
        let Outline::Polygon(points) = find_master(id).unwrap().outline else { panic!("star polygon") };
        assert_eq!(points.len(), n * 2);
        for (i, (x, y)) in points.iter().enumerate() {
            near((x - 0.5).hypot(y - 0.5), if i % 2 == 0 { 0.5 } else { inner });
        }
        assert_eq!(points[0], (0.5, 1.0));
    }
    for (id, tip) in [("arrows.right", (1.0, 0.5)), ("arrows.left", (0.0, 0.5)), ("arrows.up", (0.5, 1.0)), ("arrows.down", (0.5, 0.0))] {
        let Outline::Polygon(points) = find_master(id).unwrap().outline else { panic!("arrow polygon") };
        assert!(points.contains(&tip));
    }
}

#[test]
fn rounded_process_recomputes_circular_corners_and_store_remains_open() {
    let _legacy = super::synthetic::legacy::install();
    let mut s = blank();
    let legacy = drop_at(&mut s, "Process", 7.0, 4.0);
    let process = drop_at(&mut s, "legacy.gane-sarson.process", 3.0, 4.0);
    assert_ne!(shape(&s, legacy).master, shape(&s, process).master);
    near(geometry_number(&s, process, 1, "X"), 0.12);
    run(&mut s, "shape.resize", json!({"id":process,"x":1.0,"y":3.0,"width":3.2,"height":0.5}));
    near(geometry_number(&s, process, 1, "X"), 0.06);
    near(geometry_number(&s, process, 2, "X"), 3.2 - 0.06);
    near(geometry_number(&s, process, 3, "Y"), 0.06);
    near(geometry_number(&s, process, 3, "D"), 1.0);
    let store = drop_at(&mut s, "legacy.gane-sarson.data-store", 4.0, 1.0);
    run(&mut s, "shape.resize", json!({"id":store,"x":2.0,"y":1.0,"width":3.6,"height":0.4}));
    let drawn = render(&s);
    assert_eq!(px(&drawn, 5.6, 1.2)[3], 0, "open right side");
    for at in [(2.0, 1.2), (4.0, 1.0), (4.0, 1.4)] {
        assert!(ink_near(&drawn, at) > 0);
    }
    assert_eq!(px(&drawn, 1.005, 3.005)[3], 0, "rounded corner is bare");
}
