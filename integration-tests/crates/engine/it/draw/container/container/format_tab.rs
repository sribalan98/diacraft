//! `container.info` says for each container whether a selection of it brings the
//! Container Format tab (`format_tab`). A container that holds `User.msvSDContainerNoRibbon` TRUE, its own or inherited, does not: a cross-functional flowchart's frame, lists, lanes,
//! phases and separators, a BPMN pool and lane, a UML Activity's containers and a legend's containers all hold it. A UML classifier does not either. A container with no such row,
//! or with it FALSE, does. `window_acts` says whether the window's container commands act on it: not on a list that holds the row, nor on a
//! classifier.

use diacraft_doc::{CellAddr, Owner, RowKey, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use super::{add_container, info};
use crate::draw::container::swimlane::{codes, ids, made, user_text};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run};

/// The masters of the parts: each holds the row TRUE, so none brings a tab. A part that is a member of a structure is dropped into one.
const NO_TAB_MASTERS: [(&str, Option<&str>); 19] = [
    ("xfunc.frame", Some("cross-functional")),
    ("xfunc.lane-list", Some("cross-functional")),
    ("xfunc.phase-list", Some("cross-functional")),
    ("xfunc.swimlane", Some("cross-functional")),
    ("xfunc.swimlane-vertical", Some("cross-functional")),
    ("xfunc.separator", Some("cross-functional")),
    ("xfunc.separator-vertical", Some("cross-functional")),
    ("bpmn.pool", None),
    ("bpmn.lane", None),
    ("uml-activity.cff-container", None),
    ("uml-activity.swimlane", None),
    ("uml-activity.swimlane-vertical", None),
    ("uml-activity.separator", None),
    ("uml-activity.separator-vertical", None),
    ("uml-activity.swimlane-list", None),
    ("uml-activity.phase-list", None),
    ("data-legend.outer-list", None),
    ("data-legend.inner-list", None),
    ("data-legend.field-container", None),
];

fn format_tab(s: &mut Session, id: u32) -> bool {
    info(s, &[id]).first().unwrap_or_else(|| panic!("{id} is no container"))["format_tab"].as_bool().expect("format_tab is true or false")
}

fn number(v: &serde_json::Value) -> u32 {
    u32::try_from(v.as_u64().expect("an id")).unwrap()
}

/// Puts `User.<row>` with `formula` on the shape `id` as a person's Edit Formula does.
fn set_user(s: &mut Session, id: u32, row: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": format!("User.{row}.Value"), "formula": formula}));
}

/// Writes the text row `User.msvStructureType` of the shape `id`: what types a shape `List` or `Container`.
fn typed(s: &mut Session, id: u32, kind: &str) {
    s.edit("test: type", |d| {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")));
        let cell = diacraft_doc::Cell::with_formula(&format!("\"{kind}\""), Some(diacraft_doc::Value::from_text(kind)));
        d.counted_mut(&at).unwrap().set_cell(&CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value"), cell).unwrap();
        Ok(())
    })
    .unwrap();
}

#[test]
fn every_part_of_a_swimlane_structure_brings_no_format_tab() {
    for orientation in ["horizontal", "vertical"] {
        let (mut s, r) = made(orientation);
        let (frame, lane_list, phase_list) = (number(&r["frame"]), number(&r["lane_list"]), number(&r["phase_list"]));
        let (lanes, phases) = (ids(&r["lanes"]), ids(&r["phases"]));
        // The fixture: the five kinds hold the row.
        for id in [frame, lane_list, phase_list, lanes[0], phases[0]] {
            assert!(!user_text(doc(&s), id, "msvSDContainerNoRibbon").is_empty(), "{orientation}: {id} holds the row");
        }
        for id in [frame, lane_list, phase_list].into_iter().chain(lanes).chain(phases) {
            assert!(!format_tab(&mut s, id), "{orientation}: {id} brings no tab");
        }
    }
}

#[test]
fn the_masters_of_the_parts_the_census_read_bring_no_format_tab() {
    let mut problems = Vec::new();
    for (master, stencil) in NO_TAB_MASTERS {
        let mut s = blank_session();
        // A separator is put in a flowchart, past its last phase here: the part dropped is the phase it makes.
        let mut at = (4.0, 6.5);
        if master.starts_with("xfunc.separator") {
            run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2}));
            at = (20.0, 20.0);
        }
        let mut params = json!({"master": master, "page": 1, "x": at.0, "y": at.1});
        if let Some(stencil) = stencil {
            params["stencil"] = json!(stencil);
        }
        let dropped = match s.execute("shape.drop", &params) {
            Ok(dropped) => dropped,
            Err(refused) => {
                problems.push(format!("{master}: the drop is refused: {refused}"));
                continue;
            }
        };
        let id = id_of(&dropped);
        match info(&mut s, &[id]).first() {
            Some(container) if container["format_tab"] == false => {}
            Some(container) => problems.push(format!("{master}: {id} brings the tab: {container}")),
            None => problems.push(format!("{master}: {id} is no container")),
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn a_dropped_swimlane_list_and_phase_list_take_the_rule_from_their_masters_cells() {
    for master in ["xfunc.lane-list", "xfunc.phase-list"] {
        let mut s = blank_session();
        let list = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": "cross-functional", "page": 1, "x": 4.0, "y": 4.0})));
        assert!(!format_tab(&mut s, list), "{master}");
    }
}

#[test]
fn a_bpmn_pool_its_lane_and_its_list_bring_no_format_tab() {
    let mut s = blank_session();
    let pool = id_of(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0})));
    let lane = number(&crate::draw::container::swimlane::structure(&mut s)["lanes"][0]["id"]);
    let list = codes(doc(&s), lane).get(&5).and_then(|l| l.first().copied()).expect("the lane names its list");
    for (what, id) in [("the pool's lane list", list), ("the pool", pool), ("the lane", lane)] {
        assert!(!format_tab(&mut s, id), "{what}");
    }
}

#[test]
fn only_a_container_that_holds_the_row_true_brings_no_format_tab() {
    let mut s = blank_session();
    // A list nothing lays out, and a container nothing lays out: a rectangle typed `List`, a rectangle typed `Container`.
    for kind in ["List", "Container"] {
        let shape = drop_shape(&mut s, "rectangle", 2.0, 8.0);
        typed(&mut s, shape, kind);
        assert!(format_tab(&mut s, shape), "a {kind} without the row");
        run(&mut s, "sheet.add_row", json!({"id": shape, "section": "User", "name": "msvSDContainerNoRibbon"}));
        for (formula, shows) in [("FALSE", true), ("0", true), ("TRUE", false), ("1", false), ("GUARD(TRUE)", false)] {
            set_user(&mut s, shape, "msvSDContainerNoRibbon", formula);
            assert_eq!(format_tab(&mut s, shape), shows, "a {kind} that holds {formula}");
        }
    }
    // A container made here holds no such row, and a container that holds it FALSE is one of the program's: both bring the tab.
    let plain = add_container(&mut s, json!({"x": 4.0, "y": 3.0}));
    assert!(format_tab(&mut s, plain), "a container made here");
    let (mut s, r) = made("horizontal");
    let frame = number(&r["frame"]);
    set_user(&mut s, frame, "msvSDContainerNoRibbon", "FALSE");
    assert!(format_tab(&mut s, frame), "a frame that holds the row FALSE");
}

#[test]
fn the_window_acts_on_every_container_but_a_list_that_holds_the_row_and_a_classifier() {
    let (mut s, r) = made("horizontal");
    let (frame, lane_list, phase_list) = (number(&r["frame"]), number(&r["lane_list"]), number(&r["phase_list"]));
    let (lane, phase) = (ids(&r["lanes"])[0], ids(&r["phases"])[0]);
    let acts = |s: &mut Session, id: u32| {
        info(s, &[id]).first().unwrap_or_else(|| panic!("{id} is no container"))["window_acts"].as_bool().expect("window_acts is true or false")
    };
    for id in [frame, lane, phase] {
        assert!(acts(&mut s, id), "{id}: no tab, and the window's commands still act on it");
    }
    for id in [lane_list, phase_list] {
        assert!(!acts(&mut s, id), "list {id}: the window leaves it out, as before");
    }
    let plain = add_container(&mut s, json!({"x": 12.0, "y": 3.0}));
    assert!(acts(&mut s, plain), "a container made here");
    let class = id_of(&run(&mut s, "shape.drop", json!({"master": "uml-class.class", "page": 1, "x": 12.0, "y": 8.0})));
    assert!(!acts(&mut s, class), "a classifier");
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the three masters are indexed below three, exact in f64")]
fn a_classifier_brings_no_format_tab_whatever_its_row_says() {
    let mut s = blank_session();
    for (n, master) in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"].into_iter().enumerate() {
        let class = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 2.0 + 3.0 * n as f64, "y": 8.0})));
        assert!(!format_tab(&mut s, class), "{master}");
        set_user(&mut s, class, "msvSDContainerNoRibbon", "FALSE");
        assert!(!format_tab(&mut s, class), "{master} with the row FALSE");
    }
}
