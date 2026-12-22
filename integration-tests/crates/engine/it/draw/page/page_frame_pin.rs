//! A page-sized frame (S-R8) stands on its page's middle at its page's size, whatever route drops it, so every cell that reads the size or
//! the place the drop gives it follows.

use diacraft_calc::{Budget, EvalOptions, Scope, commit_in};
use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{read_setup, shape_corners, shape_frame};
use diacraft_engine::snap::{DropMaster, drop_preview};
use diacraft_engine::stencil::find_master;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run};

const FRAMES: [&str; 3] = ["title-blocks.frame", "title-blocks.zones-4", "title-blocks.zones-8"];

/// The pages: the fixture's US Letter, a metric page of another size turned each way, and US Letter drawn at 1 to 4.
const PAGES: [(&str, Setup); 4] = [
    ("US Letter", &[]),
    ("A3 landscape", &[("page.size", r#"{"preset":"a3"}"#)]),
    ("A5 portrait", &[("page.size", r#"{"preset":"a5"}"#), ("page.orientation", r#"{"orientation":"portrait"}"#)]),
    ("US Letter at 1 to 4", &[("page.scale", r#"{"paper":1.0,"drawing":4.0}"#)]),
];

/// The page of a stencil file's drop: neither the A4 the built-in masters are made at nor the drawing's own page.
const A3: Setup = &[("page.size", r#"{"preset":"a3"}"#)];

/// The setup of a page, in the commands that make it.
type Setup = &'static [(&'static str, &'static str)];

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

fn set_up(s: &mut Session, page: u32, setup: Setup) {
    for (command, params) in setup {
        let mut params: Value = serde_json::from_str(params).unwrap();
        params["page"] = json!(page);
        run(s, command, params);
    }
}

/// What a cell directly under the shape `id` of `page` is, by inheritance.
fn number(d: &Document, page: u32, id: u32, cell: &str) -> f64 {
    let at = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}")));
    let found = Resolver::new(d).resolve(&at, &CellAddr::direct(cell)).unwrap_or_else(|| panic!("shape {id} has no {cell}"));
    found
        .value
        .cell
        .and_then(|c| c.value.as_ref())
        .and_then(diacraft_doc::Value::number)
        .unwrap_or_else(|| panic!("shape {id}: {cell} holds no number"))
}

/// The shape `id` on `page` is the page's size and stands on its middle: its frame, its corners, its pins, and no cell of the page that a recalculation would write again.
fn assert_fills_the_page(s: &Session, page: u32, id: u32, what: &str) {
    let d = doc(s);
    let setup = read_setup(d, page).unwrap();
    let (w, h) = (setup.drawing_width, setup.drawing_height);
    let frame = shape_frame(d, page, id).unwrap();
    assert!(near(frame.width, w) && near(frame.height, h), "{what}: the frame is {} by {} on a page {w} by {h}", frame.width, frame.height);
    assert!(near(frame.x, 0.0) && near(frame.y, 0.0), "{what}: the frame's box starts at ({}, {}), not the page's corner", frame.x, frame.y);
    let corners = shape_corners(d, page, id).unwrap();
    for (got, want) in corners.iter().zip([(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]) {
        assert!(near(got.0, want.0) && near(got.1, want.1), "{what}: the corners {corners:?} on a page {w} by {h}");
    }
    for (cell, want) in [("LocPinX", w / 2.0), ("LocPinY", h / 2.0), ("PinX", w / 2.0), ("PinY", h / 2.0)] {
        let got = number(d, page, id, cell);
        assert!(near(got, want), "{what}: {cell} is {got}, not {want}");
    }
    // Every other cell that reads the size or the place follows too: a recalculation of the page has nothing left to write.
    let mut again = d.clone();
    let done = commit_in(&mut again, &Budget::default(), EvalOptions::default(), Scope::Page(page));
    assert!(!done.budget_exhausted && !done.memory_exhausted, "{what}: the recalculation ran out of budget");
    assert_eq!((done.written, done.added, done.refused), (0, 0, 0), "{what}: the drop left cells for a recalculation to write");
}

/// A drawing that holds `master` dropped on it, saved as `name`. → the path.
fn saved_with(dir: &Dir, master: &str, name: &str) -> String {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 2.0, "y": 3.0}));
    let path = dir.path(name);
    run(&mut s, "file.save_as", json!({"path": path}));
    path
}

/// A session of a drawing with the stencil file at `path` open, its page set up. → the session and the stencil's id.
fn with_stencil(path: &str, setup: Setup) -> (Session, String) {
    let mut s = blank_session();
    let opened = run(&mut s, "stencil.open", json!({"path": path}));
    set_up(&mut s, 1, setup);
    (s, opened["id"].as_str().unwrap().to_owned())
}

#[test]
fn a_page_sized_frame_stands_on_the_middle_of_its_page_at_the_pages_size() {
    for (page, setup) in PAGES {
        for master in FRAMES {
            let what = format!("{master} on {page}");
            let mut s = blank_session();
            set_up(&mut s, 1, setup);
            // The drop is off the middle: the frame goes there whatever the place.
            let out = run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 2.0, "y": 3.0}));
            let id = id_of(&out);
            assert_fills_the_page(&s, 1, id, &what);

            run(&mut s, "edit.undo", json!({}));
            assert!(shape_frame(doc(&s), 1, id).is_none(), "{what}: the undo takes the frame away");
            run(&mut s, "edit.redo", json!({}));
            assert_fills_the_page(&s, 1, id, &format!("{what}, after undo and redo"));
            check_session(&s).unwrap();
        }
    }
}

/// A drawing saved and opened again holds the master, and a drop of the built-in master takes that one (the drawing's own).
#[test]
fn a_frame_dropped_again_into_a_reopened_drawing_takes_that_pages_size() {
    let dir = Dir::new();
    for ext in ["vsdx", "diacraft"] {
        for master in FRAMES {
            let what = format!("{master} again, in a reopened .{ext}");
            let path = saved_with(&dir, master, &format!("{}.{ext}", master.replace('.', "-")));
            let mut s = Session::isolated();
            run(&mut s, "file.open", json!({"path": path}));
            let held = doc(&s).masters.len();
            let page = id_of(&run(&mut s, "page.add", json!({})));
            set_up(&mut s, page, A3);
            let out = run(&mut s, "shape.drop", json!({"master": master, "page": page, "x": 2.0, "y": 3.0}));
            assert_eq!(doc(&s).masters.len(), held, "{what}: the drop takes the drawing's own master");
            assert_fills_the_page(&s, page, id_of(&out), &what);
        }
    }
}

/// A stencil file that holds the masters (a drawing saved as a stencil): its drop and the preview of the drag give the page's size and middle, as the built-in stencil's do.
#[test]
fn a_frame_dropped_from_a_stencil_file_takes_the_pages_size() {
    let dir = Dir::new();
    for ext in ["vssx", "diacraft-stencil"] {
        for master in FRAMES {
            let what = format!("{master} from a .{ext}");
            let name = find_master(master).unwrap().name;
            let path = saved_with(&dir, master, &format!("{}.{ext}", master.replace('.', "-")));
            let (mut s, stencil) = with_stencil(&path, A3);
            let opened = s.stencils().get(&stencil).unwrap().clone();
            let preview = drop_preview(doc(&s), 1, DropMaster::File { stencil: &opened, key: name }, (2.0, 3.0)).unwrap();

            // A snap asked for moves nothing.
            let out = run(&mut s, "shape.drop", json!({"stencil": stencil, "master": name, "page": 1, "x": 2.0, "y": 3.0, "snap": true}));
            assert_fills_the_page(&s, 1, id_of(&out), &what);
            assert_eq!((out["snap"]["dx"].as_f64(), out["snap"]["dy"].as_f64()), (Some(0.0), Some(0.0)), "{what}: {out}");
            let setup = read_setup(doc(&s), 1).unwrap();
            let said = (out["width"].as_f64().unwrap(), out["height"].as_f64().unwrap());
            assert!(
                near(said.0, setup.width) && near(said.1, setup.height),
                "{what}: the drop says {said:?} on a page {} by {}",
                setup.width,
                setup.height
            );
            assert!(
                preview.page_sized() && near(preview.width(), setup.width) && near(preview.height(), setup.height),
                "{what}: the preview is {} by {}, page sized {}",
                preview.width(),
                preview.height(),
                preview.page_sized()
            );
            check_session(&s).unwrap();
        }
    }
}

/// AutoConnect drops the master too, from the built-in stencil and from a stencil file: the frame takes the page, and the connector is made.
#[test]
fn a_frame_dropped_by_autoconnect_takes_the_pages_size() {
    let dir = Dir::new();
    for master in FRAMES {
        let name = find_master(master).unwrap().name;
        let path = saved_with(&dir, master, &format!("{}.vssx", master.replace('.', "-")));
        for from_file in [false, true] {
            let what = format!("{master} by AutoConnect, from a file {from_file}");
            let (mut s, stencil) = with_stencil(&path, A3);
            let source = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 4.0})));
            let params = if from_file {
                json!({"from": source, "direction": "right", "stencil": stencil, "master": name})
            } else {
                json!({"from": source, "direction": "right", "master": master})
            };
            let out = run(&mut s, "connector.autoconnect", params);
            assert!(out["connector"].as_u64().is_some(), "{what}: {out}");
            assert_fills_the_page(&s, 1, id_of(&out), &what);
            check_session(&s).unwrap();
        }
    }
}
