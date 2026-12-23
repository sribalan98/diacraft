//! The guard of the drawing of a VSDX file: from the edit that makes a page too large for such a file, `.diacraft` is what is left to save it as.

use std::sync::Arc;

use diacraft_sheetxml::model::{OPEN_POOL_BYTES, save_figures};
use serde_json::json;

use super::Room;
use crate::error::Result;
use crate::{Session, memfs};

/// Files in memory for this thread, until the test ends, even by a failure.
struct InMemory;

impl InMemory {
    fn on() -> InMemory {
        memfs::use_on_this_thread(true);
        InMemory
    }
}

impl Drop for InMemory {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
    }
}

/// A drawing of one rectangle that stands on a `.vsdx` file, and the items of its page.
fn vsdx_drawing() -> (Session, u64) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    draw_rectangle(&mut s).unwrap();
    s.execute("file.save_as", &json!({ "path": "/web/page.vsdx" })).unwrap();
    let items = save_figures(s.document().unwrap()).part_items;
    (s, items)
}

fn draw_rectangle(s: &mut Session) -> Result<serde_json::Value> {
    s.execute("shape.draw", &json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [3.0, 3.0]] }))
}

fn shapes(s: &Session) -> Vec<u32> {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

#[test]
fn an_edit_that_makes_a_page_too_large_for_a_vsdx_file_is_refused_when_a_diacraft_file_has_no_room_for_the_drawing() {
    let _files = InMemory::on();
    let (mut s, items) = vsdx_drawing();
    let first = shapes(&s);
    // A `.diacraft` file whose open has next to no memory.
    s.save_room = Room { vsdx_page: (items, u64::MAX), threshold: 1, step: 1, margin: OPEN_POOL_BYTES - 1, ..Room::default() };
    let refused = draw_rectangle(&mut s).unwrap_err().to_string();
    assert!(refused.contains("the page would be too large for a .vsdx file") && refused.contains("on another page"), "{refused}");
    assert_eq!(shapes(&s), first, "nothing was changed");
    s.execute("shape.delete", &json!({ "ids": first, "page": 1 })).expect("an edit that makes the page smaller");
}

#[test]
fn an_edit_that_makes_a_page_too_large_for_a_vsdx_file_is_made_when_a_diacraft_file_takes_the_drawing() {
    let _files = InMemory::on();
    let (mut s, items) = vsdx_drawing();
    s.save_room = Room { vsdx_page: (items, u64::MAX), ..Room::default() };
    draw_rectangle(&mut s).unwrap();
    assert_eq!(shapes(&s).len(), 2);
    s.execute("file.save_as", &json!({ "path": "/web/page.diacraft" })).unwrap();
}

/// The figures say more of a page than a file has of it, and a page that is refused for them would be one a save writes.
#[test]
fn an_edit_whose_page_a_vsdx_file_takes_is_made_though_the_figures_say_more_of_the_page_and_the_page_is_made_once() {
    let _files = InMemory::on();
    let (mut s, _) = vsdx_drawing();
    for _ in 0..20 {
        draw_rectangle(&mut s).unwrap();
    }
    let mut larger = s.document().unwrap().clone();
    let page = Arc::make_mut(larger.pages.get_mut(0).unwrap());
    let one = page.shapes.get(0).unwrap().clone();
    page.shapes.push(one);
    let (of_a_file, by_the_figures) = (diacraft_vsdx::largest_part(&larger).unwrap().0, save_figures(&larger).part_items);
    // Between the two, with room for a small edit after. A `.diacraft` file has next to no memory.
    let most = u64::midpoint(of_a_file, by_the_figures);
    assert!(of_a_file + 100 < most, "{of_a_file} items of a file, {by_the_figures} by the figures");
    s.save_room = Room { vsdx_page: (most, u64::MAX), threshold: 1, step: 1, margin: OPEN_POOL_BYTES - 1, ..Room::default() };
    draw_rectangle(&mut s).expect("a page that a file takes");
    let made = s.judged.pages_made;
    let ids = shapes(&s);
    assert_eq!((ids.len(), made), (22, 1));
    s.execute("shape.move", &json!({ "ids": [ids[0]], "dx": 0.25, "dy": 0.0 })).expect("a small edit");
    assert_eq!(s.judged.pages_made, made, "what the page has is kept for the next edit");
}

#[test]
fn the_pages_of_a_vsdx_drawing_are_measured_whole_for_its_first_edit_and_not_for_the_ones_after_it() {
    let _files = InMemory::on();
    let (mut s, _) = vsdx_drawing();
    draw_rectangle(&mut s).unwrap();
    let walked = s.save_walks;
    for _ in 0..5 {
        draw_rectangle(&mut s).unwrap();
    }
    assert_eq!((s.save_walks, s.save_checks), (walked, 0));
}
