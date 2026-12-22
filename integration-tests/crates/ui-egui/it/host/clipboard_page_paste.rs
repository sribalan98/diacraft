//! A paste the page raises itself: the browser version's host takes the browser's paste event, which eframe would turn into a paste only when
//! it holds text, and hands the window a paste the next frame takes. What is checked is that such a paste reads the clipboard once and pastes what it holds
//! (clipboard-interop V5: a picture copied after DiaCraft's shapes), never twice beside egui's own paste event, never into a text box, and never in a
//! later frame; and that the host is told after each frame whether the drawing takes the clipboard's keys. The clipboard is the tests' own.

use std::sync::{Arc, Mutex};

use diacraft_clipboard::Item;
use diacraft_engine::doc::ShapeType;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{PendingOffer, Put, Wake};
use diacraft_ui_egui::{DiacraftApp, SystemClipboard};
use egui::{Event, Key, Modifiers};

use crate::edit::clipboard::clipboard_shapes::{Host, Shared, copy_all, drawing, key_event, select, send, settle, shapes};
use crate::host::clipboard_external::png;
use crate::support::{Rest, Window, fast_window};

const PNG: &str = "image/png";

/// What the page did and was told.
#[derive(Default)]
struct Page {
    /// A paste the page raised and no frame has taken.
    raised: bool,
    /// What the window told the host after each frame.
    told: Vec<bool>,
}

/// The tests' clipboard, with the page's side of a browser: it raises pastes of its own.
struct PageHost {
    desk: Host,
    page: Arc<Mutex<Page>>,
}

impl SystemClipboard for PageHost {
    fn put(&mut self, item: Item, wake: Wake) -> Put {
        self.desk.put(item, wake)
    }

    fn read_shapes(&mut self, trust_own: bool, wake: Wake) -> Option<Box<dyn PendingOffer>> {
        self.desk.read_shapes(trust_own, wake)
    }

    fn take_page_paste(&mut self) -> bool {
        std::mem::take(&mut self.page.lock().unwrap().raised)
    }

    fn drawing_takes_clipboard(&mut self, takes: bool) {
        self.page.lock().unwrap().told.push(takes);
    }
}

fn page_window(desk: &Shared, page: &Arc<Mutex<Page>>) -> Window {
    let host = PageHost { desk: Host(1, Arc::clone(desk)), page: Arc::clone(page) };
    let app = DiacraftApp::new(drawing(false), None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(host));
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    w
}

fn raise(page: &Arc<Mutex<Page>>) {
    page.lock().unwrap().raised = true;
}

fn reads(desk: &Shared) -> usize {
    desk.lock().unwrap().reads
}

/// The kinds of the shapes of page 1.
fn kinds(w: &Window) -> Vec<ShapeType> {
    w.state().session().document().unwrap().page(1).unwrap().shapes.iter().map(|s| s.kind.clone()).collect()
}

#[test]
fn a_picture_copied_after_the_shapes_is_pasted_by_the_pages_own_paste() {
    let desk = Shared::default();
    let page = Arc::new(Mutex::new(Page::default()));
    let mut w = page_window(&desk, &page);
    // DiaCraft's shapes are copied, then an image editor copies a PNG: the browser's paste event holds the picture and no text.
    copy_all(&mut w);
    desk.lock().unwrap().other_program_puts(&[(PNG, &png(8, 4))]);
    raise(&page);
    w.step();
    settle(&mut w);
    assert_eq!(reads(&desk), 1, "the page's paste reads the clipboard once");
    assert_eq!(shapes(&w), 4, "a picture beside the drawing's three shapes: {:?}", w.state().notice());
    assert_eq!(kinds(&w).last(), Some(&ShapeType::Foreign), "the picture, not the shapes copied before");
}

#[test]
fn the_pages_paste_and_egui_paste_in_one_frame_are_one_paste() {
    let desk = Shared::default();
    let page = Arc::new(Mutex::new(Page::default()));
    let mut w = page_window(&desk, &page);
    copy_all(&mut w);
    desk.lock().unwrap().other_program_puts(&[(PNG, &png(8, 4))]);
    raise(&page);
    send(&mut w, Event::Paste("words".to_owned()));
    settle(&mut w);
    assert_eq!(reads(&desk), 1, "one read for one paste");
    assert_eq!(shapes(&w), 4, "one picture: {:?}", w.state().notice());
}

#[test]
fn a_pages_paste_while_a_text_box_is_open_is_dropped_and_never_pasted_later() {
    let desk = Shared::default();
    let page = Arc::new(Mutex::new(Page::default()));
    let mut w = page_window(&desk, &page);
    desk.lock().unwrap().other_program_puts(&[(PNG, &png(8, 4))]);
    select(&mut w, &[1]);
    send(&mut w, key_event(Key::F2, Modifiers::NONE, false));
    w.rest();
    assert!(w.state().edited_text().is_some(), "a label is being typed");
    assert_eq!(page.lock().unwrap().told.last(), Some(&false), "the host is told the drawing does not take the keys");
    raise(&page);
    w.step();
    send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
    settle(&mut w);
    assert!(w.state().edited_text().is_none(), "the box is closed");
    assert_eq!(page.lock().unwrap().told.last(), Some(&true), "and then that it does");
    for _ in 0..4 {
        w.step();
    }
    assert_eq!(reads(&desk), 0, "the paste went with its frame");
    assert_eq!(shapes(&w), 3);
}

#[test]
fn the_host_is_told_after_every_frame_that_the_drawing_takes_the_keys() {
    let desk = Shared::default();
    let page = Arc::new(Mutex::new(Page::default()));
    let mut w = page_window(&desk, &page);
    let told_before = page.lock().unwrap().told.len();
    w.step();
    w.step();
    let page = page.lock().unwrap();
    assert!(page.told.len() >= told_before + 2, "{} then {}", told_before, page.told.len());
    assert!(page.told.iter().skip(told_before).all(|takes| *takes));
}
