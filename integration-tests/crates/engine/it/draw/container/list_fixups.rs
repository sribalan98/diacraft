//! Faults seen on the way. The lengths are paper inches on a page of the default scale, where they are the cells' own.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::snap::{DropMaster, drop_preview};
use diacraft_engine::stencil::find_master;
use serde_json::json;

use crate::draw::container::swimlane::structure;
use crate::draw::shapes::edit::{doc, id_of, num};
use crate::{blank_session, check_session, run};

/// The paper-inch length of a flowchart lane's title strip, 10 mm; a "3" style's is a fifth wider, 12 mm.
const LANE_STRIP: f64 = 10.0 / 25.4;

fn number_row(d: &Document, id: u32, row: &str) -> f64 {
    let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")));
    let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    let found = Resolver::new(d).resolve(&at, &addr);
    found
        .as_ref()
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref().and_then(|v| v.text().parse().ok())))
        .unwrap_or_else(|| panic!("shape {id} has no number in User.{row}"))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

// ---- an explicit style on a flowchart dropped on a scaled page keeps the drop's unit ------------------------------------------------

fn first_lane(s: &mut Session) -> u32 {
    u32::try_from(structure(s)["lanes"][0]["id"].as_u64().unwrap()).unwrap()
}

/// A Swimlane dropped on a page drawn at `drawing` to 1. → the session and the first lane.
fn dropped_swimlane(drawing: f64) -> (Session, u32) {
    let mut s = blank_session();
    if drawing != 1.0 {
        run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": drawing}));
    }
    let out = run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane", "stencil": "cross-functional", "page": 1, "x": 4.0, "y": 5.0}));
    let id = id_of(&out);
    (s, id)
}

#[test]
fn a_style_chosen_on_a_flowchart_dropped_on_a_scaled_page_keeps_the_strips_length() {
    for drawing in [4.0, 1.0] {
        let (mut s, lane) = dropped_swimlane(drawing);
        assert!(near(number_row(doc(&s), lane, "DiaCraftContainerBand"), LANE_STRIP), "{drawing}: the drop's strip");
        for (style, want) in [("fill-1", LANE_STRIP), ("no-fill-3", LANE_STRIP * 1.2), ("side-fill-2", LANE_STRIP)] {
            run(&mut s, "swimlane.style", json!({"style": style, "id": lane}));
            let strip = number_row(doc(&s), lane, "DiaCraftContainerBand");
            assert!(near(strip, want), "{drawing} {style}: the strip is {strip} in, not {want}");
        }
        check_session(&s).unwrap();
    }
}

/// A structure made by `swimlane.create` is measured in paper inches, on a scaled page too, and a style keeps that.
#[test]
fn a_style_chosen_on_a_structure_made_by_command_keeps_paper_inches() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": 4.0}));
    run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1}));
    let lane = first_lane(&mut s);
    let before = number_row(doc(&s), lane, "DiaCraftContainerBand");
    run(&mut s, "swimlane.style", json!({"style": "no-fill-3"}));
    assert!(near(number_row(doc(&s), lane, "DiaCraftContainerBand"), before * 1.2), "{before}");
}

// ---- a page-sized frame's drop answers, and previews, the size it is placed at (S-R8) -----------------------------------------------------

#[test]
fn a_page_sized_frame_answers_and_previews_the_size_the_page_gives_it() {
    for drawing in [1.0, 4.0] {
        for master in ["title-blocks.frame", "title-blocks.zones-4", "title-blocks.zones-8"] {
            let mut s = blank_session();
            if drawing != 1.0 {
                run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": drawing}));
            }
            let page = s.document().unwrap().pages.get(0).unwrap().id;
            let spec = find_master(master).unwrap();
            let preview = drop_preview(s.document().unwrap(), page, DropMaster::Stock(spec), (2.0, 3.0)).unwrap();
            let r = run(&mut s, "shape.drop", json!({"master": master, "page": page, "x": 2.0, "y": 3.0}));
            let id = id_of(&r);
            let d = doc(&s);
            let k = diacraft_engine::draw::units_per_inch(d, page);
            let (width, height) = (num(d, id, "Width") / k, num(d, id, "Height") / k);
            let said = (r["width"].as_f64().unwrap(), r["height"].as_f64().unwrap());
            assert!(near(said.0, width) && near(said.1, height), "{master} {drawing}: the drop says {said:?}, the shape is {width} by {height}");
            assert!(
                near(preview.width(), width) && near(preview.height(), height),
                "{master} {drawing}: the preview {} by {}",
                preview.width(),
                preview.height()
            );
            assert!(preview.page_sized(), "{master}: the preview says the page sizes it");
        }
        // An ordinary master is not.
        let s = blank_session();
        let rect = drop_preview(s.document().unwrap(), 1, DropMaster::Stock(find_master("rectangle").unwrap()), (2.0, 3.0)).unwrap();
        assert!(!rect.page_sized());
    }
}
