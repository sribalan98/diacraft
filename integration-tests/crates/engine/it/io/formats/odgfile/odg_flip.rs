//! Groups turned and flipped: made by the commands a person uses, saved to an `.odg`, read back as made, edited after the reopen as before it, and saved
//! again with no edit. The unit vectors with exact markup are in the `odg` crate (`write_groups_flip.rs`). `ODGFLIP_OUT` names a folder into which the files are written, for a look by LibreOffice.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_render::View;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, four, frame_at, save};
use crate::run;
use crate::support::odg_build::{Dir, content_of, open_drawing};

/// The first page drawn at 50 pixels to the inch, on white paper.
fn drawn(doc: &Document) -> (u32, u32, Vec<u8>) {
    let page = doc.pages.get(0).unwrap().id;
    let view = View::fit_page(doc, page, 50.0).unwrap();
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let frame = renderer.render(doc, page, &view);
    assert!(frame.skipped.is_empty(), "everything was drawn: {:?}", frame.skipped);
    (frame.width, frame.height, frame.rgba_premul)
}

#[track_caller]
fn assert_draws_alike(made: &Document, read: &Document, what: &str) {
    let (a, b) = (drawn(made), drawn(read));
    assert_eq!((a.0, a.1), (b.0, b.1), "{what}: the picture's size");
    // The renderer's antialiasing of a path written to hundredths of a millimetre differs at a few edge pixels only.
    let off = a.2.iter().zip(&b.2).filter(|(x, y)| (i32::from(**x) - i32::from(**y)).abs() > 24).count();
    assert!(off <= a.2.len() / 2000, "{what}: the file draws it differently from the session: {off} channels");
}

fn reopened(dir: &Dir) -> Session {
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
    again
}

fn id(v: &serde_json::Value) -> u32 {
    u32::try_from(v["id"].as_u64().unwrap()).unwrap()
}

/// A shape of `master` whose box is `(x, y, w, h)` inches, y up.
fn boxed(s: &mut Session, master: &str, (x, y, w, h): (f64, f64, f64, f64)) -> u32 {
    let made = id(&run(s, "shape.drop", json!({ "master": master, "page": 0, "x": x + w / 2.0, "y": y + h / 2.0 })));
    run(s, "shape.resize", json!({ "id": made, "x": x, "y": y, "width": w, "height": h }));
    made
}

fn set_cell(s: &mut Session, shape: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({ "id": shape, "cell": cell, "formula": formula }));
}

/// The frame (pin, size, turn and flips) of the shape at place 4 of the first page and of its members at every depth, each as the engine reads it, a master's values merged in.
fn frames(doc: &Document) -> Vec<[f64; 7]> {
    let page = doc.pages.get(0).unwrap();
    let mut out = Vec::new();
    let mut stack = vec![&**page.shapes.get(4).unwrap()];
    while let Some(shape) = stack.pop() {
        let f = diacraft_engine::draw::shape_frame(doc, page.id, shape.id).unwrap();
        let flag = |on: bool| f64::from(u8::from(on));
        out.push([f.pin_x, f.pin_y, f.width, f.height, f.angle, flag(f.flip_x), flag(f.flip_y)]);
        stack.extend(shape.children.iter().rev().map(|c| &**c));
    }
    out
}

#[track_caller]
fn assert_frames(made: &Document, read: &Document, what: &str) {
    let (a, b) = (frames(made), frames(read));
    assert_eq!(a.len(), b.len(), "{what}: the shapes");
    for (k, (x, y)) in a.iter().zip(&b).enumerate() {
        assert!(x.iter().zip(y).all(|(p, q)| (p - q).abs() < 1e-6), "{what}: shape {k}: {x:?} against {y:?}");
    }
}

/// The file, and the session's own picture of the page beside it to compare another program's with.
fn keep_for_a_look(s: &mut Session, name: &str, bytes: &[u8]) {
    if let Ok(folder) = std::env::var("ODGFLIP_OUT") {
        std::fs::write(std::path::Path::new(&folder).join(name), bytes).unwrap();
        run(s, "file.export", json!({ "path": std::path::Path::new(&folder).join(format!("{name}.session.png")) }));
    }
}

/// The save, the read back with the same frames, turns and flips and the same picture, and no edit on either side after it. The file is kept as `name`.
#[track_caller]
fn assert_saved_as_made(dir: &Dir, s: &mut Session, name: &str) {
    let saved = save(s);
    assert_eq!((saved["edited"].clone(), saved["warning_count"].clone()), (json!(true), json!(0)), "{name}: {saved}");
    keep_for_a_look(s, name, &dir.read("a.odg"));
    let again = reopened(dir);
    assert_frames(s.document().unwrap(), again.document().unwrap(), name);
    assert_draws_alike(s.document().unwrap(), again.document().unwrap(), name);
    assert_saves_again_as_no_edit(dir, s, "a.odg");
    let mut other = reopened(dir);
    assert_eq!(save(&mut other)["edited"], false, "{name}: a save of what was read is no edit");
}

/// V118 by commands: a group 2 by 2 inches of a right triangle (the upper half) and a small square (the lower left), a word in its upper half, flipped down.
fn v118(s: &mut Session) -> u32 {
    let t = boxed(s, "right_triangle", (4.5, 5.0, 2.0, 1.0));
    let b = boxed(s, "rectangle", (4.5, 4.0, 0.5, 0.5));
    let g = id(&run(s, "shape.group", json!({ "page": 0, "ids": [t, b] })));
    run(s, "shape.set_text", json!({ "id": g, "text": "WORD" }));
    set_cell(s, g, "TxtWidth", "Width");
    set_cell(s, g, "TxtPinX", "Width*0.5");
    set_cell(s, g, "TxtHeight", "Height*0.5");
    set_cell(s, g, "TxtPinY", "Height*0.75");
    run(s, "shape.flip", json!({ "ids": [g], "axis": "vertical" }));
    g
}

#[test]
fn v118_a_flipped_group_with_a_word_saves_and_reads_back_flipped() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    v118(&mut s);
    assert_saved_as_made(&dir, &mut s, "v118-engine.odg");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"draw:mirror-vertical="true""#), "{content}");
    assert!(content.contains(r#"draw:text-areas="0 0 21600 10800""#), "the block of the face is the upper half: {content}");
    assert!(content.contains(r#"draw:text-rotate-angle="180""#), "{content}");
}

/// The edit after a reopen: the flipped group resized to twice its width after the reopen comes to what the same edit comes to on a twin that was never saved.
#[test]
fn a_flipped_group_resized_after_a_reopen_is_what_the_same_edit_makes_of_one_never_saved() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let g = v118(&mut s);
    save(&mut s);
    let mut again = reopened(&dir);
    let group = again.document().unwrap().pages.get(0).unwrap().shapes.get(4).unwrap().id;
    let wider = |s: &mut Session, id: u32| {
        let frame = frame_at(s.document().unwrap(), 0, 4);
        let [px, py, w, h, _] = frame;
        run(s, "shape.resize", json!({ "id": id, "x": px - w / 2.0, "y": py - h / 2.0, "width": w * 2.0, "height": h }));
    };
    wider(&mut s, g);
    wider(&mut again, group);
    assert_frames(s.document().unwrap(), again.document().unwrap(), "after the resize");
    assert_draws_alike(s.document().unwrap(), again.document().unwrap(), "after the resize");
    assert_saved_as_made(&dir, &mut again, "v118-resized.odg");
}

/// The turned and nested forms: a group turned a quarter turn (the General figures' form), and a flipped group inside a flipped group.
#[test]
fn a_quarter_turned_group_and_a_flipped_group_in_a_flipped_group_save_and_read_back() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let r = boxed(&mut s, "rectangle", (3.0, 3.0, 3.0, 1.0));
    let t = boxed(&mut s, "right_triangle", (3.0, 4.0, 0.5, 0.5));
    let h = id(&run(&mut s, "shape.group", json!({ "page": 0, "ids": [r, t] })));
    run(&mut s, "shape.rotate", json!({ "ids": [h], "angle": 90 }));
    assert_saved_as_made(&dir, &mut s, "v119-engine.odg");
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let m = boxed(&mut s, "right_triangle", (3.0, 4.0, 1.0, 1.0));
    let n = boxed(&mut s, "rectangle", (3.0, 3.0, 0.5, 0.5));
    let i = id(&run(&mut s, "shape.group", json!({ "page": 0, "ids": [m, n] })));
    run(&mut s, "shape.flip", json!({ "ids": [i], "axis": "horizontal" }));
    let q = boxed(&mut s, "ellipse", (4.5, 3.0, 1.0, 1.0));
    let o = id(&run(&mut s, "shape.group", json!({ "page": 0, "ids": [i, q] })));
    run(&mut s, "shape.flip", json!({ "ids": [o], "axis": "vertical" }));
    run(&mut s, "shape.rotate", json!({ "ids": [o], "angle": 20 }));
    assert_saved_as_made(&dir, &mut s, "v120-engine.odg");
}

/// A Down Ribbon built as its Up master flipped down, and the masters whose own group is turned.
#[test]
fn v124_the_masters_that_turn_or_flip_their_group_save_and_read_back_as_made() {
    for (name, master, flip) in [
        ("ribbon-down.odg", "decorative.ribbon", true),
        ("curved-ribbon-down.odg", "decorative.curved-up-ribbon", true),
        ("up-arrow.odg", "blocks-raised.up-arrow", false),
        ("horizontal-scroll.odg", "decorative.horizontal-scroll", false),
        ("nacre-clasp.odg", "embellishments.nacre-clasp", false),
        ("paper-burr.odg", "embellishments.paper-burr", false),
    ] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &four());
        let dropped = id(&run(&mut s, "shape.drop", json!({ "master": master, "page": 0, "x": 4.0, "y": 4.0 })));
        if flip {
            run(&mut s, "shape.flip", json!({ "ids": [dropped], "axis": "vertical" }));
        }
        assert_saved_as_made(&dir, &mut s, name);
    }
}

/// The model path (a drawing saved as `.diacraft`, then as another `.odg`): plain `draw:rect`s an `.odg` read, grouped and the group flipped, are written mirrored and the save names nothing lost.
#[test]
fn plain_rectangles_of_a_read_drawing_in_a_flipped_group_are_saved_through_the_model_path_with_nothing_lost() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    run(&mut s, "file.save_as", json!({ "path": dir.path("held.diacraft") }));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path("held.diacraft") }));
    let page = s.document().unwrap().pages.get(0).unwrap();
    let ids = [page.shapes.get(0).unwrap().id, page.shapes.get(1).unwrap().id];
    let g = id(&run(&mut s, "shape.group", json!({ "page": 0, "ids": ids })));
    run(&mut s, "shape.flip", json!({ "ids": [g], "axis": "vertical" }));
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("held.odg") }));
    assert_eq!(saved["warning_count"], 0, "{saved}");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("held.odg") }));
    let top = |doc: &Document| {
        let shape = doc.pages.get(0).unwrap().shapes.iter().find(|s| !s.children.is_empty()).unwrap();
        let n = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0);
        (n("FlipY"), n("PinX"), n("PinY"))
    };
    let (a, b) = (top(s.document().unwrap()), top(again.document().unwrap()));
    assert!(a.0 == 1.0 && b.0 == 1.0 && (a.1 - b.1).abs() < 1e-6 && (a.2 - b.2).abs() < 1e-6, "{a:?} against {b:?}");
}

/// A drawn line flipped on its own and then grouped, by the commands: it saves and reads back still flipped. The refused case of a connector member with its own flip is in the
/// `odg` crate (`write_groups.rs`).
#[test]
fn a_group_that_holds_a_flipped_line_saves_and_reads_back_with_the_line_still_flipped() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let r = boxed(&mut s, "rectangle", (4.5, 5.0, 2.0, 1.0));
    let line = crate::draw::shapes::edit::id_of(&run(&mut s, "shape.draw", json!({ "page": 0, "tool": "line", "points": [[4.5, 3.5], [6.5, 4.5]] })));
    run(&mut s, "shape.flip", json!({ "ids": [line], "axis": "vertical" }));
    run(&mut s, "shape.group", json!({ "page": 0, "ids": [r, line] }));
    let flipped = frames(s.document().unwrap()).iter().filter(|f| f[6] == 1.0).count();
    assert_eq!(flipped, 1, "the premise: the line, a member, is flipped");
    assert_saved_as_made(&dir, &mut s, "flipped-line-engine.odg");
}
