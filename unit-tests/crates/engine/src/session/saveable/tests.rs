//! How often the guard of an edit checks a whole drawing: once when it is near the end of its room, and then only as far as the edits have used up what the check found left.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, ForeignData, Media, Page, Section, Shape, ShapeList, ShapeType, Sheet, Value};
use diacraft_sheetxml::model::{OPEN_POOL_BYTES, SaveCaps, save_growth, save_room_within};
use serde_json::json;

use super::{CHARGE_PER_HELD, Room};
use crate::Session;
use crate::error::Result;
use crate::test_support::save_check;

/// A small generator of numbers, for a run that is the same each time.
struct Numbers(u64);

/// What a run of edits near the end of the room did.
#[derive(Debug, Default)]
struct Run {
    made: u32,
    refused: u32,
    saved: u32,
    /// The file of the last save is still there: the store of the browser's files gives a drawing up at its first read.
    written: bool,
}

impl Numbers {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// A drawing of `n` shapes that each have a sheet of their own, with nothing in one equal to another's.
fn unshared(n: u32) -> Document {
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec((1..=n).map(|id| Arc::new(shape(id))).collect());
    doc.pages.push(Arc::new(page));
    doc
}

fn shape(id: u32) -> Shape {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("c"), Cell::constant(Value::from_text(&format!("a{id}"))));
    for k in 0..10 {
        let mut section = Section::new(&format!("s{k}"), None);
        section.cells.insert(CellName::new("c"), Cell::constant(Value::from_text(&format!("{id}.{k}"))));
        sheet.sections.push(Arc::new(section));
    }
    let mut shape = Shape::new(id);
    shape.sheet = Arc::new(sheet);
    shape
}

fn opened(doc: Document) -> Session {
    let mut s = Session::new();
    s.replace_document("file.new", doc).expect("a document");
    s
}

/// The edit of shape `i` that writes its cell `c`.
fn write(s: &mut Session, i: usize, text: &str) -> Result<()> {
    s.edit("write", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
        let shape = Arc::make_mut(page.shapes.get_mut(i).expect("the shape"));
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("c"), Cell::constant(Value::from_text(text)));
        Ok(())
    })
}

/// The edit that puts one more shape, equal to none, on the page.
fn add_shape(s: &mut Session, id: u32) -> Result<()> {
    s.edit("add", |doc| {
        Arc::make_mut(doc.pages.get_mut(0).expect("the page")).shapes.push(Arc::new(shape(id)));
        Ok(())
    })
}

/// The figures of the guard made small: judged from the first edit, and an open's pool of `pool` bytes that a check may spend.
fn small(step: u64, pool: u64) -> Room {
    Room { threshold: 1, step, margin: OPEN_POOL_BYTES - pool, ..Room::default() }
}

/// The least pool of an open that the save's check of `doc` passes in.
fn least_pool(doc: &Document) -> u64 {
    let (mut low, mut high) = (0u64, 256 << 20);
    while low < high {
        let mid = (low + high) / 2;
        if save_check(doc, OPEN_POOL_BYTES - mid).is_ok() { high = mid } else { low = mid + 1 }
    }
    low
}

/// Four hundred shapes put one by one on a drawing of a hundred, with a step of a few shapes and room for many thousands: a check finds how much of the room is left, so a drawing that
/// grows to five times its size is checked a few times and not once for each step.
#[test]
fn a_drawing_with_most_of_its_room_left_is_not_checked_again_at_each_step_it_grows_by() {
    let mut s = opened(unshared(100));
    s.save_room = small(256 << 10, 256 << 20);
    for id in 1_000..1_400 {
        add_shape(&mut s, id).expect("a shape there is room for");
    }
    assert!(s.save_checks <= 8, "{} checks of the whole drawing while it grew from 100 to 500 shapes", s.save_checks);
}

/// A drawing the save writes, with less room left than an edit's step may take: twenty edits of one value each make it no larger, and the check of the first of them holds for the rest.
#[test]
fn edits_that_make_a_drawing_near_the_end_of_its_room_no_larger_are_not_each_checked() {
    let mut s = opened(unshared(100));
    s.save_room = small(256 << 10, least_pool(&unshared(100)) - 1);
    for i in 0..20 {
        write(&mut s, i, &format!("b{}", i + 1)).expect("an edit of a value for one as long");
    }
    assert!(s.save_checks <= 4, "{} checks of the whole drawing for 20 edits of one value each", s.save_checks);
}

/// A page adds a part to the file and next to nothing to the drawing: ten empty pages put on a drawing with most of its room left ask for no more than the first check of it.
#[test]
fn a_page_put_on_a_drawing_with_room_for_it_does_not_check_the_whole_drawing_again() {
    let mut s = opened(unshared(100));
    s.save_room = small(4 << 20, 256 << 20);
    for id in 2..12 {
        s.edit("add page", |doc| {
            doc.pages.push(Arc::new(Page::new(id, &format!("P{id}"))));
            Ok(())
        })
        .expect("a page there is room for");
    }
    assert!(s.save_checks <= 2, "{} checks of the whole drawing for 10 empty pages", s.save_checks);
}

/// The save has just written the whole drawing, so it fits: the next edit, which makes it no larger than a step, asks for no check of it.
#[test]
fn the_first_edit_after_a_save_does_not_check_the_drawing_the_save_has_just_written() {
    crate::memfs::use_on_this_thread(true);
    let mut s = Session::new();
    s.pin_clock(Some(1_720_000_000));
    s.execute("file.new", &json!({})).unwrap();
    s.save_room = small(256 << 10, 64 << 20);
    let rectangle = json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0});
    s.execute("shape.drop", &rectangle).unwrap();
    assert_eq!(s.save_checks, 1, "the first edit of a drawing nothing has checked");
    s.execute("file.save_as", &json!({"path": "/web/written.diacraft"})).unwrap();
    s.execute("shape.drop", &rectangle).unwrap();
    assert_eq!(s.save_checks, 1, "checks of the whole drawing once the file is written and one more shape is on it");
    crate::memfs::use_on_this_thread(false);
}

/// A picture put on a drawing adds bytes of its own to the file: ten of them on a drawing with most of its room left ask for no more than the first check of it.
#[test]
fn a_picture_put_on_a_drawing_with_room_for_it_does_not_check_the_whole_drawing_again() {
    let mut s = opened(unshared(100));
    s.save_room = small(4 << 20, 256 << 20);
    for id in 200..210 {
        let picture = picture_shape(id);
        s.edit("add picture", |doc| {
            Arc::make_mut(doc.pages.get_mut(0).expect("the page")).shapes.push(Arc::new(picture.clone()));
            Ok(())
        })
        .expect("a picture there is room for");
    }
    assert!(s.save_checks <= 2, "{} checks of the whole drawing for 10 small pictures", s.save_checks);
}

/// A shape that shows a picture of 1,000 bytes that no other shows.
fn picture_shape(id: u32) -> Shape {
    let bytes: Vec<u8> = (0..1_000u32).map(|k| (k.wrapping_mul(31).wrapping_add(id) % 251) as u8).collect();
    let media = Media { part: Arc::from("/pictures/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) };
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Foreign;
    shape.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() }));
    shape
}

/// An open that took a file has proved that the drawing fits: the edit after it, which makes it no larger than a step, asks for no check of it.
#[test]
fn the_first_edit_after_an_open_does_not_check_the_drawing_the_open_took() {
    crate::memfs::use_on_this_thread(true);
    let rectangle = json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0});
    let mut writer = Session::new();
    writer.pin_clock(Some(1_720_000_000));
    writer.execute("file.new", &json!({})).unwrap();
    writer.execute("shape.drop", &rectangle).unwrap();
    writer.execute("file.save_as", &json!({"path": "/web/taken.diacraft"})).unwrap();
    let mut s = Session::new();
    s.pin_clock(Some(1_720_000_000));
    s.execute("file.open", &json!({"path": "/web/taken.diacraft"})).unwrap();
    s.save_room = small(256 << 10, 64 << 20);
    s.execute("shape.drop", &rectangle).unwrap();
    assert_eq!(s.save_checks, 0, "checks of the whole drawing after an open and one more shape on it");
    crate::memfs::use_on_this_thread(false);
}

/// One step of the run: an edit that grows, shrinks or writes the drawing, an undo, a save or an open of what was saved.
fn one_step(s: &mut Session, numbers: &mut Numbers, next_id: &mut u32, run: &mut Run) {
    let shapes = s.document().expect("a document").pages.get(0).expect("the page").shapes.len();
    let at = numbers.below(shapes);
    let done = match numbers.below(16) {
        0..=3 => {
            *next_id += 1;
            add_shape(s, *next_id)
        }
        4 | 5 => {
            *next_id += 1;
            add_twin(s, at, *next_id)
        }
        6 if shapes > 4 => s.edit("remove", |doc| {
            Arc::make_mut(doc.pages.get_mut(0).expect("the page")).shapes.remove(at);
            Ok(())
        }),
        7..=9 => write(s, at, &format!("b{}", numbers.below(9))),
        10 => write(s, at, &format!("a longer value than the one that was there, {}", numbers.below(1_000_000))),
        11 | 12 => s.execute("edit.undo", &json!({})).map(drop).or(Ok(())),
        13 => {
            s.execute("file.save_as", &json!({"path": "/web/run.diacraft"})).expect("the drawing the guard let through is saved");
            run.saved += 1;
            run.written = true;
            Ok(())
        }
        14 if run.written => {
            run.written = false;
            s.execute("file.open", &json!({"path": "/web/run.diacraft"})).map(drop)
        }
        _ => write(s, at, "c"),
    };
    match done {
        Ok(()) => run.made += 1,
        Err(why) => {
            assert!(why.to_string().contains("too large to save as a DiaCraft file"), "{why}");
            run.refused += 1;
        }
    }
}

/// The edit that puts a shape whose sheet is equal to that of shape `i`, which an open shares until one of them is written.
fn add_twin(s: &mut Session, i: usize, id: u32) -> Result<()> {
    s.edit("twin", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
        let sheet = Sheet::clone(&page.shapes.get(i).expect("the shape").sheet);
        let mut twin = Shape::new(id);
        twin.sheet = Arc::new(sheet);
        page.shapes.push(Arc::new(twin));
        Ok(())
    })
}

/// **The rule of the guard**: a drawing an edit is let make is one a save writes. Four hundred steps, near the end of a room made small (the save of the test's world holds back `cut` of the pool, and
/// the guard keeps a margin beyond that), with edits that grow, shrink, write and share the drawing, undos, saves and opens. An edit may move which of equal sheets an open reads first and so
/// start a chunk of their streams, which for a drawing of this size takes less than 160 KiB of the two kinds: no step takes more of the pool than its figures at the factor and those chunks.
#[test]
fn every_drawing_the_guard_lets_through_near_the_end_of_its_room_is_one_the_save_writes() {
    crate::memfs::use_on_this_thread(true);
    let cut = OPEN_POOL_BYTES - least_pool(&unshared(60));
    let step = 8 << 10;
    let caps = SaveCaps { held_back: cut, ..SaveCaps::open() };
    let room = Room { threshold: 1, step, margin: cut + 4 * step, chunks: 160 << 10, caps, ..Room::default() };
    let (mut run, mut checks) = (Run::default(), 0);
    for seed in [1u64, 0x9e37_79b9_7f4a_7c15] {
        let mut s = opened(unshared(45));
        s.pin_clock(Some(1_720_000_000));
        s.save_room = room;
        let (mut numbers, mut next_id) = (Numbers(seed), 10_000);
        for step in 0..200 {
            let before = Arc::clone(&s.state.as_ref().expect("a drawing").doc);
            let left = save_room_within(&before, &room.caps).expect("the drawing before the step");
            one_step(&mut s, &mut numbers, &mut next_id, &mut run);
            let doc = s.document().expect("a document");
            let Ok(now) = save_room_within(doc, &room.caps) else {
                panic!("seed {seed}, step {step}: the guard let through a drawing the save refuses")
            };
            let (took, figured) = (left.saturating_sub(now), CHARGE_PER_HELD * save_growth(&before, doc).charge);
            assert!(took <= figured + room.chunks, "seed {seed}, step {step}: {took} of the pool taken, {figured} by the figures");
        }
        checks += s.save_checks;
    }
    assert!(run.refused > 0, "the run reaches the end of the room: {run:?}");
    assert!(run.saved > 0 && checks < u64::from(run.made), "and the guard stands on what it proved: {checks} checks, {run:?}");
    crate::memfs::use_on_this_thread(false);
}
