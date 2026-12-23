//! What a save of a VSDX file lets go of to have its room, in a small address space: a session, files in memory, and the space set between what the save holds with something let go of and without.

use std::path::Path;

use diacraft_doc::Document;
use diacraft_sheetxml::model::SaveFigures;
use serde_json::{Value, json};

use super::{Needs, PAGE_BYTES, PAGE_ITEMS, PROCESS_BYTES, Room, SAVE_HAS_ROOM, STEPS_GONE, makes_room, save_peak};
use crate::session::let_go::LetGo;
use crate::tally::io::set_space_override;
use crate::{Session, memfs};

/// Files in memory for this thread; when the test ends, even by a failure, they are gone and the address space is the program's.
struct Small;

impl Small {
    fn on() -> Small {
        memfs::use_on_this_thread(true);
        Small
    }
}

impl Drop for Small {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
        set_space_override(None);
    }
}

/// The address space in which a save may hold `bytes` of model beside its fixed part.
fn space_of(bytes: u64) -> u64 {
    let most = bytes + PROCESS_BYTES;
    most + most.div_ceil(63)
}

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// Drops `n` rectangles in rows from the height `y`, and says their ids.
fn drop_boxes(s: &mut Session, n: u32, y: f64) -> Vec<u64> {
    (0..n)
        .map(|at| {
            let (x, y) = (f64::from(at % 20), y + f64::from(at / 20));
            run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": y }))["id"].as_u64().unwrap()
        })
        .collect()
}

/// A new drawing of `n` rectangles that was saved as the file `path`.
fn saved_drawing(n: u32, path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    drop_boxes(&mut s, n, 1.0);
    run(&mut s, "file.save_as", json!({ "path": path }));
    s
}

/// Moves every shape of the first page.
fn move_all(s: &mut Session, dx: f64) {
    let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    run(s, "shape.move", json!({ "ids": ids, "dx": dx, "dy": 0.0 }));
}

/// What a save of the drawing holds beside what the session holds.
fn beside(s: &Session) -> u64 {
    let doc = s.document().unwrap();
    Needs::to_write(doc, doc).least
}

/// What the session holds: all of it, without its steps, and the drawing alone.
fn held(s: &Session) -> [u64; 3] {
    [s.model_held().unwrap(), s.held_without(LetGo::Steps), s.held_without(LetGo::AllButTheDrawing)]
}

fn warnings(answer: &Value) -> Vec<String> {
    answer["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect()
}

/// Where the shapes of the first page stand, by their ids, in the file the command wrote at `path`.
fn places_in(path: &str) -> Vec<(u32, [i64; 2])> {
    let bytes = memfs::take(Path::new(path)).expect("a file");
    memfs::put(Path::new("/web/2/again.vsdx"), bytes, memfs::Keep::Once).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": "/web/2/again.vsdx" }));
    places(&s)
}

/// Where the shapes of the first page stand, by their ids, in millionths of an inch.
fn places(s: &Session) -> Vec<(u32, [i64; 2])> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let millionths = |inches: f64| (inches * 1e6).round() as i64;
    page.shapes
        .iter()
        .map(|shape| {
            let frame = crate::draw::shape_frame(doc, page.id, shape.id).unwrap();
            (shape.id, [millionths(frame.pin_x), millionths(frame.pin_y)])
        })
        .collect()
}

#[test]
fn the_least_space_a_save_fits_is_the_sum_of_what_is_held_what_the_save_adds_and_the_fixed_part() {
    let _small = Small::on();
    set_space_override(Some(space_of(5_000_000)));
    assert_eq!(save_peak(2_000_000, 2_999_990), Ok(Room { beside: 2_999_990 + PROCESS_BYTES, spare: 11 }));
    assert_eq!(save_peak(2_000_000, 3_000_002), Err(5_000_002 + PROCESS_BYTES));
}

#[test]
fn a_page_past_what_a_file_may_have_needs_no_more_room_than_the_largest_page_that_the_writer_makes() {
    let doc = Document::empty();
    let largest = SaveFigures { part_items: PAGE_ITEMS, part_bytes: PAGE_BYTES, package_bytes: PAGE_BYTES + 7, ..SaveFigures::default() };
    let past =
        SaveFigures { part_items: PAGE_ITEMS * 300, part_bytes: PAGE_BYTES * 900, package_bytes: PAGE_BYTES * 900 + 7, ..SaveFigures::default() };
    assert_eq!(Needs::of(&doc, &doc, &past).least, Needs::of(&doc, &doc, &largest).least);
    assert!(save_peak(0, Needs::of(&doc, &doc, &past).least).is_ok(), "the writer is asked, and refuses the page in words of its own");
}

#[test]
fn a_save_with_no_room_beside_the_undo_steps_lets_go_of_them_and_says_so() {
    let _small = Small::on();
    let mut s = saved_drawing(4, "/web/1/a.vsdx");
    // Shapes that only the steps hold: drawn after the save and taken away again.
    let ids = drop_boxes(&mut s, 60, 8.0);
    run(&mut s, "shape.delete", json!({ "ids": ids }));
    move_all(&mut s, 0.5);
    let [all, without, _] = held(&s);
    assert!(without + 50_000 < all, "the steps hold the sixty shapes: {all} bytes, and {without} without them");
    set_space_override(Some(space_of(without + beside(&s) + (all - without) / 2)));
    let answer = run(&mut s, "file.save", json!({}));
    let said = warnings(&answer);
    assert_eq!(said.first().map(String::as_str), Some(STEPS_GONE));
    assert!(!said.iter().any(|w| w.contains("written whole")), "the file is changed in place: {said:?}");
    let history = s.history().unwrap();
    assert_eq!((history.undo_len(), history.redo_len()), (0, 0));
    assert!(!s.is_dirty());
    assert_eq!(places_in("/web/1/a.vsdx"), places(&s));
}

#[test]
fn a_save_with_no_room_beside_the_model_of_its_file_writes_the_file_whole_and_says_so() {
    let _small = Small::on();
    let mut s = saved_drawing(60, "/web/1/a.vsdx");
    // Every shape is moved, so the drawing shares none with the model the last save kept.
    move_all(&mut s, 0.5);
    let [_, without, alone] = held(&s);
    assert!(alone + 50_000 < without, "the kept model holds shapes of its own: {without} bytes, and {alone} for the drawing alone");
    set_space_override(Some(space_of(alone + beside(&s) + (without - alone) / 2)));
    let said = warnings(&run(&mut s, "file.save", json!({})));
    assert_eq!(said.first().map(String::as_str), Some(STEPS_GONE));
    assert!(said.get(1).is_some_and(|w| w.contains("written whole from the drawing")), "{said:?}");
    assert!(!s.is_dirty());
    assert_eq!(s.path(), Some(Path::new("/web/1/a.vsdx")), "the drawing keeps its file");
    assert_eq!(places_in("/web/1/a.vsdx"), places(&s));
    // The next save has a model to compare with again: it changes the file in place.
    set_space_override(None);
    move_all(&mut s, 0.25);
    let answer = run(&mut s, "file.save", json!({}));
    assert!(answer["parts"]["kept"].as_u64().unwrap() > 0, "{answer}");
    assert!(!warnings(&answer).iter().any(|w| w.contains("written whole")), "{answer}");
    assert_eq!(places_in("/web/1/a.vsdx"), places(&s));
}

#[test]
fn a_save_that_has_no_room_for_the_drawing_alone_lets_go_of_nothing() {
    let _small = Small::on();
    let mut s = saved_drawing(60, "/web/1/a.vsdx");
    move_all(&mut s, 0.5);
    let before = (s.document().cloned(), s.history().unwrap().undo_len(), held(&s));
    set_space_override(Some(space_of(beside(&s))));
    let refused = s.execute("file.save", &json!({})).expect_err("no room").to_string();
    assert!(refused.contains("holds a second copy of the largest page beside the drawing"), "{refused}");
    assert_eq!((s.document().cloned(), s.history().unwrap().undo_len(), held(&s)), before);
    assert!(s.is_dirty() && s.save_inputs().unwrap().baseline.is_some());
    // The steps are there to be undone, and the save is made when there is room.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.redo", json!({}));
    set_space_override(None);
    assert!(!warnings(&run(&mut s, "file.save", json!({}))).iter().any(|w| w == STEPS_GONE));
}

#[test]
fn a_check_before_a_save_lets_go_of_nothing_and_says_that_the_save_has_the_room() {
    let _small = Small::on();
    let mut s = saved_drawing(60, "/web/1/a.vsdx");
    move_all(&mut s, 0.5);
    let before = held(&s);
    set_space_override(Some(space_of(before[2] + beside(&s) + (before[1] - before[2]) / 2)));
    let refused = s.execute("file.check_compatibility", &json!({})).expect_err("no room for the check").to_string();
    assert!(refused.contains(SAVE_HAS_ROOM), "{refused}");
    assert_eq!(held(&s), before);
    assert!(s.is_dirty() && s.history().unwrap().undo_len() > 0);
    run(&mut s, "file.save", json!({}));
}

/// A stencil goes back to the document its file holds when its editing ends, and the package data of an `.odg` is judged by it.
#[test]
fn a_stencil_and_a_drawing_that_stands_on_an_odg_let_go_of_their_steps_alone() {
    let _small = Small::on();
    for (path, steps_alone) in [("/web/1/a.vsdx", false), ("/web/1/a.vssx", true), ("/web/1/a.odg", true)] {
        let mut s = saved_drawing(60, path);
        assert_eq!(s.is_stencil(), path.ends_with("vssx"), "{path}");
        move_all(&mut s, 0.5);
        let [_, without, alone] = held(&s);
        assert!(alone + 50_000 < without, "{path}: {without} bytes, and {alone} for the drawing alone");
        let more = beside(&s);
        set_space_override(Some(space_of(without + more)));
        assert_eq!(makes_room(&s, more), Some(LetGo::Steps), "{path}");
        set_space_override(Some(space_of(alone + more)));
        assert_eq!(makes_room(&s, more), (!steps_alone).then_some(LetGo::AllButTheDrawing), "{path}");
        set_space_override(None);
    }
}
