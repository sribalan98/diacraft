//! Expected values transcribed from the clean functional mapping, in native order.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
use super::{STENCIL, new_drawing, number_of, page_of, parts_of, rows_of, run};
use diacraft_doc::{Resolver, SectionKey};
use diacraft_engine::{Session, draw::shape_frame};
use serde_json::json;

pub(crate) const SLOTS: [Expected; 41] = [
    measured("embellishments.tide-spandrel", "Wave corner", (20.0, 20.0), 0.0, (true, false, false)),
    measured("embellishments.salt-stitch", "Braid section", (10.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.reed-rosette", "Op-art tile", (20.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.ink-weir", "Egyptian section", (10.0, 15.0), 0.0, (true, false, false)),
    measured("embellishments.tern-flights", "Triangle section", (20.0, 10.0), 0.0, (false, false, false)),
    measured("embellishments.pebble-stop", "Cross end-cap", (20.0, 10.0), 90.0, (false, false, false)),
    measured("embellishments.kelp-frond", "Celtic ornament", (22.0, 10.0), 0.0, (false, false, false)),
    measured("embellishments.folio-seal", "Art deco circle", (5.0, 5.0), 0.0, (false, false, false)),
    measured("embellishments.quay-knuckle", "Egyptian corner", (15.0, 15.0), 0.0, (true, false, false)),
    measured("embellishments.cairn-divider", "Roman section", (10.0, 10.0), 0.0, (false, false, false)),
    measured("embellishments.shell-fan", "Arc ornament", (75.0, 35.0), 0.0, (true, false, false)),
    measured("embellishments.ledger-sprout", "Egyptian end-cap", (2.5, 15.0), 0.0, (true, false, false)),
    measured("embellishments.drift-knot", "Greek corner", (30.0, 30.0), 0.0, (true, false, false)),
    measured("embellishments.copper-wake", "Wave section", (10.0, 10.0), 0.0, (true, false, false)),
    measured("embellishments.paper-burr", "Star section", (65.0, 7.0), 180.0, (false, true, false)),
    measured("embellishments.reef-compass", "Diamond tile", (20.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.firth-hook", "Wave corner 3", (20.0, 10.0), 0.0, (false, false, false)),
    measured("embellishments.silt-chain", "Greek border", (114.5, 17.5), 0.0, (false, true, true)),
    measured("embellishments.nacre-clasp", "Cross section", (20.0, 15.0), 90.0, (false, false, false)),
    measured("embellishments.scree-cascade", "Zigzag tile", (20.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.folio-wick", "Graphic tile", (15.0, 30.0), 0.0, (false, false, false)),
    measured("embellishments.shale-hourglass", "Art deco tile", (20.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.rush-weave", "Checker section", (10.0, 10.0), 0.0, (false, false, false)),
    measured("embellishments.cove-transit", "Wave section 2", (20.0, 10.0), 0.0, (false, false, false)),
    measured("embellishments.flint-suture", "Braid corner", (20.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.quill-comma", "Wave corner 2", (10.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.pebble-sill", "Button ornament", (10.0, 10.0), 0.0, (false, false, false)),
    measured("embellishments.rill-meander", "Greek section", (15.0, 17.5), 0.0, (true, true, false)),
    measured("embellishments.marsh-pod", "Braid end-cap", (20.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.lichen-mosaic", "Wave tile", (20.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.shoal-buoy", "Cross corner", (20.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.harbor-spool", "Weave tile", (20.0, 20.0), 0.0, (false, false, false)),
    measured("embellishments.ledge-arcade", "Classic frame", (185.0, 272.0), 0.0, (false, false, false)),
    measured("embellishments.polder-ladder", "Multi line frame", (186.0, 273.0), 0.0, (false, false, false)),
    measured("embellishments.reed-shuttle", "Jewel frame", (186.0, 273.0), 0.0, (false, false, false)),
    measured("embellishments.ink-comb", "Art deco frame", (185.0, 272.0), 0.0, (false, false, false)),
    measured("embellishments.dune-keystone", "Chiseled frame", (185.0, 272.0), 0.0, (false, false, false)),
    measured("embellishments.vellum-turn", "Square frame", (185.0, 272.0), 0.0, (false, false, false)),
    measured("embellishments.cairn-aperture", "Single line frame", (185.0, 272.0), 0.0, (false, false, false)),
    measured("embellishments.wren-tracks", "Fun frame", (185.0, 272.0), 0.0, (false, false, false)),
    measured("embellishments.frost-panes", "Photo frame", (185.0, 272.0), 0.0, (false, false, false)),
];

pub(crate) struct Expected {
    pub(crate) id: &'static str,
    pub(crate) key: &'static str,
    pub(crate) mm: (f64, f64),
    pub(crate) degrees: f64,
    pub(crate) aspect: bool,
    pub(crate) group: bool,
    pub(crate) height: bool,
}

const fn measured(id: &'static str, key: &'static str, mm: (f64, f64), degrees: f64, locks: (bool, bool, bool)) -> Expected {
    Expected { id, key, mm, degrees, aspect: locks.0, group: locks.1, height: locks.2 }
}

pub(crate) fn expected(id: &str) -> Option<&Expected> {
    SLOTS.iter().find(|slot| slot.id == id)
}

fn quick(s: &mut Session) -> serde_json::Value {
    run(s, "stencil.quick", json!({"stencil":STENCIL}))["stencils"][0].clone()
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "a shape id from the engine is a whole number within u32")]
fn resolved_aliases_are_scoped_and_drop_at_the_measured_size_on_either_page() {
    for metric in [false, true] {
        let mut s = new_drawing();
        let page = page_of(&s);
        if metric {
            crate::stencil::model::stencil_meta::make_metric(&mut s, page);
        }
        run(&mut s, "stencil.open", json!({"id":STENCIL}));
        for slot in &SLOTS {
            let found = run(&mut s, "stencil.search", json!({"text":slot.key}));
            assert!(
                found["results"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|group| group["id"] == STENCIL && group["masters"].as_array().unwrap().iter().any(|m| m["id"] == slot.id)),
                "search {}: {found}",
                slot.key
            );
            let p = json!({"master":slot.key,"page":page,"x":3,"y":4,"stencil":STENCIL});
            let id = run(&mut s, "shape.drop", p)["id"].as_u64().unwrap() as u32;
            let doc = s.document().unwrap();
            let (top, _) = parts_of(doc, page, id);
            let master = doc.master(doc.shape(&top).unwrap().master.unwrap()).unwrap();
            assert_eq!(master.name.as_deref(), Some(super::ORNAMENTS.iter().find(|o| o.id == slot.id).unwrap().name));
            let f = shape_frame(doc, page, id).unwrap();
            assert!((f.width * 25.4 - slot.mm.0).abs() < 1e-6 && (f.height * 25.4 - slot.mm.1).abs() < 1e-6, "{}: {f:?}", slot.key);
            assert!((f.angle.to_degrees() - slot.degrees).abs() < 1e-6, "{}: angle {}", slot.key, f.angle);
            let res = Resolver::new(doc);
            assert_eq!(number_of(&res, &top, "ObjType"), Some(12.0));
            assert_eq!(number_of(&res, &top, "GlueType"), Some(0.0));
            assert_eq!(
                number_of(&res, &top, "LockTextEdit").unwrap_or(0.0) != 0.0,
                !is_frame(slot) && !matches!(slot.key, "Arc ornament" | "Graphic tile" | "Button ornament")
            );
            for (name, on) in [("LockAspect", slot.aspect), ("LockGroup", slot.group), ("LockHeight", slot.height)] {
                assert_eq!(number_of(&res, &top, name).unwrap_or(0.) != 0., on, "{} {name}", slot.key);
            }
            assert_eq!(diacraft_engine::draw::connection_points(doc, page, id).len(), 0, "{}", slot.key);
            let controls = master.shapes.get(0).unwrap().sheet.section(&SectionKey::new("Control", None));
            let want = match slot.key {
                "Greek corner" => Some((0.5, 6.)),
                "Greek border" => Some((0.131, 1.)),
                "Button ornament" => Some((0.1, 1.)),
                "Chiseled frame" | "Photo frame" => Some((0.054, 1.0)),
                "Art deco frame" => Some((0.068, 1.0)),
                "Square frame" => Some((0.027, 1.0)),
                _ => None,
            };
            assert_eq!(controls.map_or(0, |s| s.rows.len()), usize::from(want.is_some()), "{}", slot.key);
            if let Some((fraction, y_con)) = want {
                let r = controls.unwrap().rows.first().unwrap();
                let n = |name: &str| r.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap();
                assert!((n("X") / f.width - fraction).abs() < 1e-6);
                assert_eq!((n("Y"), n("XCon"), n("YCon"), n("CanGlue")), (0., 2., y_con, 1.));
            }
            assert!(s.execute("shape.drop", &json!({"stencil":"decorative","master":slot.key,"page":page,"x":3,"y":4})).is_err());
        }
    }
}

pub(crate) fn is_frame(s: &Expected) -> bool {
    s.key.ends_with(" frame")
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "a frame's pixel index is a small count, exact in f64")]
fn all_nine_frames_enclose_an_empty_centre_and_store_their_page_margin() {
    use diacraft_doc::{CellAddr, RowKey};
    use diacraft_render::{Renderer, View};
    let frames: Vec<_> = SLOTS.iter().filter(|slot| is_frame(slot)).collect();
    assert_eq!(frames.len(), 9);
    for slot in frames {
        let mut s = new_drawing();
        let page = page_of(&s);
        run(&mut s, "page.size", json!({"page":page,"width":10,"height":14}));
        let shape = super::drop(&mut s, slot.id, 5., 7.);
        let doc = s.document().unwrap();
        let (top, _) = parts_of(doc, page, shape);
        let res = Resolver::new(doc);
        let v = |name: &str| super::value_of(&res, &top, &CellAddr::in_row("User", None, RowKey::name(name), "Value")).unwrap().number().unwrap();
        let margin = if matches!(slot.key, "Jewel frame" | "Multi line frame") { 6.0 } else { 6.25 };
        assert!((v("PageMargin") * 25.4 - margin).abs() < 1e-6, "{}", slot.key);
        assert_eq!(v("AntiScale"), 1.0);
        let margins = if matches!(slot.key, "Jewel frame" | "Art deco frame" | "Photo frame" | "Single line frame") { 0.0 } else { 4.0 };
        for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
            assert!((number_of(&res, &top, name).unwrap() * 72.0 - margins).abs() < 1e-6, "{} {name}", slot.key);
        }
        let (w, h) = (slot.mm.0 / 25.4, slot.mm.1 / 25.4);
        for (nw, nh) in [(w, h), (w * 0.8, h * 0.92)] {
            if nw != w {
                run(&mut s, "shape.resize", json!({"id":shape,"x":5.0-nw/2.0,"y":7.0-nh/2.0,"width":nw,"height":nh}));
            }
            let doc = s.document().unwrap();
            let box_ = shape_frame(doc, page, shape).unwrap();
            assert!((box_.width - nw).abs() < 1e-6 && (box_.height - nh).abs() < 1e-6, "{}", slot.key);
            let (w, h) = (nw, nh);
            if slot.key == "Multi line frame" {
                let rows = rows_of(doc, page, shape);
                let inner = rows.iter().filter(|r| r.part == 0 && r.section == 0).nth(2).unwrap();
                assert!(((1.0 - inner.to.1) * h * 25.4 - 6.0).abs() < 0.001, "fixed rail depth");
            }
            let view = View::fit_page(doc, page, 50.).unwrap();
            let mut renderer = Renderer::new();
            renderer.set_paper(None);
            let pixels = renderer.render(doc, page, &view);
            assert!(pixels.skipped.is_empty(), "{}", slot.key);
            let mut sides = [0; 4];
            for (idx, p) in pixels.rgba_premul.as_chunks::<4>().0.iter().enumerate() {
                if p[3] < 64 {
                    continue;
                }
                let x = ((idx % pixels.width as usize) as f64 + 0.5) / 50. - 5.;
                let y = 7. - ((idx / pixels.width as usize) as f64 + 0.5) / 50.;
                assert!(x.abs() >= w * 0.30 || y.abs() >= h * 0.30, "{}: painted inside the opening", slot.key);
                if x.abs() < w * 0.36 && y.abs() > h * 0.38 {
                    sides[usize::from(y > 0.)] += 1;
                }
                if y.abs() < h * 0.36 && x.abs() > w * 0.38 {
                    sides[2 + usize::from(x > 0.)] += 1;
                }
            }
            assert!(sides.iter().all(|n| *n > 20), "{}: side ink {sides:?}", slot.key);
        }
    }
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "a shape id from the engine is a whole number within u32")]
fn the_four_frame_thickness_cells_redraw_the_band_and_undo_restores_it() {
    for (key, fraction) in [("Chiseled frame", 0.054), ("Square frame", 0.027), ("Photo frame", 0.054), ("Art deco frame", 0.068)] {
        let mut s = new_drawing();
        let page = page_of(&s);
        let id = run(&mut s, "shape.drop", json!({"stencil":STENCIL,"master":key,"page":page,"x":5.0,"y":7.0}))["id"].as_u64().unwrap() as u32;
        let before = rows_of(s.document().unwrap(), page, id);
        let bounds = shape_frame(s.document().unwrap(), page, id).unwrap();
        run(&mut s, "sheet.set_cell", json!({"id":id,"cell":"Controls.Thickness.X","formula":format!("Width*{}",fraction/2.0)}));
        assert_ne!(rows_of(s.document().unwrap(), page, id), before, "{key} thickness");
        assert_eq!(shape_frame(s.document().unwrap(), page, id).unwrap(), bounds, "{key} outer box");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(rows_of(s.document().unwrap(), page, id), before, "{key} Undo");
    }
}

#[test]
fn quick_defaults_and_reset_follow_function_and_custom_empty_lists_survive_reopen() {
    let mut s = new_drawing();
    run(&mut s, "stencil.open", json!({"id":STENCIL}));
    let names = |v: &serde_json::Value| v["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(names(&quick(&mut s)), ["Copper Wake", "Tide Spandrel"]);
    run(&mut s, "stencil.remove_quick", json!({"stencil":STENCIL,"master":"Copper Wake"}));
    run(&mut s, "stencil.remove_quick", json!({"stencil":STENCIL,"master":"Tide Spandrel"}));
    let dir = super::Dir::new();
    let path = dir.path("empty.diacraft");
    run(&mut s, "file.save_as", json!({"path":path}));
    let mut read = Session::isolated();
    run(&mut read, "file.open", json!({"path":path}));
    assert!(names(&quick(&mut read)).is_empty());
    assert_eq!(quick(&mut read)["customized"], true);
    for name in ["Folio Seal", "Rush Weave"] {
        run(&mut read, "stencil.add_quick", json!({"stencil":STENCIL,"master":name}));
    }
    run(&mut read, "file.save", json!({}));
    let mut latest = Session::isolated();
    run(&mut latest, "file.open", json!({"path":path}));
    assert_eq!(names(&quick(&mut latest)), ["Folio Seal", "Rush Weave"]);
    run(&mut latest, "stencil.reset", json!({"stencil":STENCIL}));
    assert_eq!(names(&quick(&mut latest)), ["Copper Wake", "Tide Spandrel"]);
}

#[test]
fn editing_the_three_control_positions_changes_the_native_geometry_and_undo_restores_it() {
    for (id, row) in [("drift-knot", "Corner"), ("silt-chain", "Length"), ("pebble-sill", "Depth")] {
        let mut s = new_drawing();
        let page = page_of(&s);
        let shape = super::drop(&mut s, &format!("embellishments.{id}"), 3., 4.);
        let before = rows_of(s.document().unwrap(), page, shape);
        run(&mut s, "sheet.set_cell", json!({"id":shape,"cell":format!("Controls.{row}.X"),"formula":"Width*0.07"}));
        assert_ne!(rows_of(s.document().unwrap(), page, shape), before, "{row} contributes to the drawing");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(rows_of(s.document().unwrap(), page, shape), before, "undo {row}");
    }
}

#[test]
fn fitted_pulse_and_winding_weights_survive_resize_and_reopen() {
    fn weights(s: &Session) -> Vec<f64> {
        let doc = s.document().unwrap();
        let page = doc.pages.get(0).unwrap();
        page.shapes
            .iter()
            .flat_map(|shape| {
                let (_, members) = parts_of(doc, page.id, shape.id);
                members.into_iter().filter_map(|part| {
                    let paint = super::paint_of(doc, &part);
                    (paint.2.as_deref() == Some(super::TEAL) && paint.3 == 1.0).then_some(paint.4 * 25.4)
                })
            })
            .collect()
    }
    let want = [4.0 * 15.0 / 78.0, 2.0 * 10.0 / 74.0, 2.0 * 20.0 / 74.0];
    let check = |s: &Session, tolerance: f64| {
        let got = weights(s);
        assert_eq!(got.len(), 3);
        for (value, expected) in got.iter().zip(want) {
            assert!((value - expected).abs() < tolerance, "{got:?} mm against {want:?}");
        }
    };
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = new_drawing();
        let a = super::drop(&mut s, "embellishments.rill-meander", 3.0, 3.0);
        let b = super::drop(&mut s, "embellishments.harbor-spool", 5.0, 3.0);
        check(&s, 1e-6);
        for (id, x) in [(a, 2.0), (b, 5.0)] {
            run(&mut s, "shape.resize", json!({"id":id,"x":x,"y":2,"width":2,"height":2}));
        }
        check(&s, 1e-6);
        let dir = super::Dir::new();
        let path = dir.path(&format!("weights.{ext}"));
        run(&mut s, "file.save_as", json!({"path":path}));
        let mut read = Session::isolated();
        run(&mut read, "file.open", json!({"path":path}));
        check(&read, 0.01);
    }
}

#[test]
fn metric_border_h1_changes_height_and_first_member_in_one_model_edit() {
    let mut s = new_drawing();
    let page = page_of(&s);
    crate::stencil::model::stencil_meta::make_metric(&mut s, page);
    let spec = diacraft_engine::stencil::find_master("embellishments.silt-chain").unwrap();
    let selected = super::drop(&mut s, spec.id, 3.0, 3.0);
    let untouched = super::drop(&mut s, spec.id, 8.0, 3.0);
    let readings = |s: &Session, id: u32| {
        let doc = s.document().unwrap();
        let (top, members) = parts_of(doc, page, id);
        let res = Resolver::new(doc);
        let grip = super::value_of(&res, &top, &diacraft_doc::CellAddr::in_row("Control", None, diacraft_doc::RowKey::name("Length"), "X"))
            .unwrap()
            .number()
            .unwrap();
        (shape_frame(doc, page, id).unwrap().height, number_of(&res, &members[0], "Width").unwrap(), grip)
    };
    let before = readings(&s, selected);
    assert_eq!(readings(&s, untouched), before);
    let doc = s.document().unwrap();
    assert!(spec.border_control_writes(doc, page, selected, Some(1), "Length", (0.213, 0.142)).is_none());
    assert!(spec.border_control_writes(doc, page, selected, None, "Corner", (0.213, 0.142)).is_none());
    assert!(spec.border_control_writes(doc, page, selected, None, "Length", (f64::NAN, 0.142)).is_none());
    let writes = spec.border_control_writes(doc, page, selected, None, "Length", (0.213, 0.142)).unwrap();
    run(&mut s, "sheet.set_cells", writes);
    let after = readings(&s, selected);
    assert!((before.0 * 25.4 - 17.5).abs() < 1e-6 && (after.0 * 25.4 - 24.1).abs() < 0.2, "{before:?} -> {after:?}");
    assert!(after.2 > before.2 && (after.1 - before.1 - 0.064).abs() < 0.003, "{before:?} -> {after:?}");
    assert_eq!(readings(&s, untouched), before);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(readings(&s, selected), before);
    // The separate ordinary resize keeps Height; it does not invoke the grip model.
    run(&mut s, "shape.resize", json!({"id":selected,"x":2.0,"y":2.0,"width":5.0,"height":2.0}));
    assert!((readings(&s, selected).0 - before.0).abs() < 1e-9);
}

#[test]
fn metric_button_x_movement_and_comb_text_are_separate_effects() {
    let mut s = new_drawing();
    let page = page_of(&s);
    crate::stencil::model::stencil_meta::make_metric(&mut s, page);
    let button = super::drop(&mut s, "embellishments.pebble-sill", 3.0, 3.0);
    let other = super::drop(&mut s, "embellishments.pebble-sill", 5.0, 3.0);
    let x = |s: &Session, id| {
        let doc = s.document().unwrap();
        let (top, _) = parts_of(doc, page, id);
        super::value_of(&Resolver::new(doc), &top, &diacraft_doc::CellAddr::in_row("Control", None, diacraft_doc::RowKey::name("Depth"), "X"))
            .unwrap()
            .number()
            .unwrap()
            * 25.4
    };
    assert!((x(&s, button) - 1.0).abs() < 1e-6);
    run(&mut s, "sheet.set_cell", json!({"id":button,"cell":"Controls.Depth.X","formula":"1.4 mm"}));
    assert!((x(&s, button) - 1.4).abs() < 1e-6 && (x(&s, other) - 1.0).abs() < 1e-6);
    let comb = super::drop(&mut s, "embellishments.ink-comb", 4.0, 6.0);
    let text = |s: &Session| {
        let doc = s.document().unwrap();
        let (top, _) = parts_of(doc, page, comb);
        let res = Resolver::new(doc);
        ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY"].map(|key| number_of(&res, &top, key).unwrap())
    };
    let before = text(&s);
    run(&mut s, "sheet.set_cell", json!({"id":comb,"cell":"Controls.Thickness.X","formula":"Width*0.08"}));
    assert!(before.iter().zip(text(&s)).all(|(a, b)| (a - b).abs() > 1e-5));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text(&s), before);
}

#[test]
fn the_seven_named_control_rows_keep_their_positions_and_constraints_on_reopen() {
    use diacraft_doc::{CellAddr, RowKey};
    let controls = [
        ("drift-knot", "Corner"),
        ("silt-chain", "Length"),
        ("pebble-sill", "Depth"),
        ("ink-comb", "Thickness"),
        ("dune-keystone", "Thickness"),
        ("vellum-turn", "Thickness"),
        ("frost-panes", "Thickness"),
    ];
    let sample = |s: &Session| {
        let doc = s.document().unwrap();
        let page = doc.pages.get(0).unwrap();
        let res = Resolver::new(doc);
        page.shapes
            .iter()
            .zip(controls)
            .map(|(shape, (_, row))| {
                let (top, _) = parts_of(doc, page.id, shape.id);
                ["X", "Y", "XCon", "YCon", "CanGlue"]
                    .map(|key| super::value_of(&res, &top, &CellAddr::in_row("Control", None, RowKey::name(row), key)).unwrap().number().unwrap())
            })
            .collect::<Vec<_>>()
    };
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = new_drawing();
        for (name, row) in controls {
            let id = super::drop(&mut s, &format!("embellishments.{name}"), 5.0, 4.0);
            if row == "Thickness" {
                run(&mut s, "sheet.set_cell", json!({"id":id,"cell":"Controls.Thickness.X","formula":"Width*0.04"}));
            }
        }
        let before = sample(&s);
        let dir = super::Dir::new();
        let path = dir.path(&format!("controls.{ext}"));
        run(&mut s, "file.save_as", json!({"path":path}));
        let mut read = Session::isolated();
        run(&mut read, "file.open", json!({"path":path}));
        let after = sample(&read);
        assert_eq!(after.len(), 7);
        for (a, b) in before.iter().zip(after) {
            assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5), "{ext} {a:?} vs {b:?}");
        }
    }
}
