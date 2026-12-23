//! Containers **saved and opened again in the three formats** (`.diacraft`, VSDX and `.odg`): from a new drawing (the model writers) and from a drawing read from a
//! file and saved in its own format (the splice). A container is cells: `User.msvStructureType` and the settings rows, the `Relationships` cell on both sides of each tie, and its
//! own geometry; a file holds them in the format's own way (VSDX: the User and Shape Layout sections; `.diacraft`: the model; `.odg`: DiaCraft's markup beside the shapes, since
//! OpenDocument has no container, and the save note says what a LibreOffice save would drop).

use std::sync::Arc;

use diacraft_doc::{CellAddr, Owner, Resolver, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{add_container, boxed, info, members, ties};
use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// A page with two squares round which a container with a heading is put (locked, with a wide margin and its heading on the left), and a second container inside the first.
fn made() -> Session {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let c = add_container(&mut s, json!({"ids": [a, b], "heading": "Stage", "style": "tint-strip"}));
    run(&mut s, "container.margin", json!({"ids": [c], "margin": "wide"}));
    run(&mut s, "container.heading", json!({"ids": [c], "side": "left"}));
    run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": "fit"}));
    let inner = add_container(&mut s, json!({"x": 4.5, "y": 4.0, "width": 1.0, "height": 1.0, "heading": "Inner"}));
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    assert_eq!(members(&mut s, c).len(), 3, "the two squares and the inner container: {:?} {inner}", info(&mut s, &[c]));
    s
}

/// What a container says of itself and its box, as one value to compare.
fn state(s: &mut Session) -> Json {
    let ids: Vec<u32> = doc(s).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect();
    let infos = info(s, &ids);
    // To six places: an `.odg` writes a length to six, and a fit works one out to the last bit of a double.
    let six = |v: f64| (v * 1.0e6).round() / 1.0e6;
    let boxes: Vec<Json> = ids
        .iter()
        .map(|id| {
            let b = boxed(doc(s), *id);
            json!([six(b.0), six(b.1), six(b.2), six(b.3)])
        })
        .collect();
    let formulas: Vec<Json> = ids.iter().map(|id| json!(ties(doc(s), *id))).collect();
    json!({"containers": infos, "boxes": boxes, "ties": formulas})
}

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

#[test]
fn containers_and_their_ties_come_back_from_a_new_drawing_saved_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = made();
        let want = state(&mut s);
        let dir = Dir::new();
        let path = dir.path(&format!("drawing.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        let got = state(&mut back);
        assert_eq!(got["containers"], want["containers"], "{ext}: the containers, their settings and members");
        assert_eq!(got["ties"], want["ties"], "{ext}: both sides of each tie");
        assert_eq!(got["boxes"], want["boxes"], "{ext}: the boxes");
    }
}

#[test]
fn a_container_read_from_a_file_and_edited_keeps_its_settings_and_ties_in_its_own_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut first = made();
        let dir = Dir::new();
        let path = dir.path(&format!("source.{ext}"));
        run(&mut first, "file.save_as", json!({ "path": path }));
        // Read from the file: the container is unlocked, its margin is narrower and it fits its members, and the drawing is saved in place.
        let mut s = reopened(&path);
        let c = first_container(&mut s);
        run(&mut s, "container.lock", json!({"ids": [c], "locked": false}));
        run(&mut s, "container.margin", json!({"ids": [c], "margin": "narrow"}));
        run(&mut s, "container.fit", json!({"ids": [c]}));
        let want = state(&mut s);
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        assert_eq!(state(&mut back), want, "{ext}: the settings and the box after an edit in place");
        // A member deleted: no tie names it in the file that was saved.
        let mut s = reopened(&path);
        let c = first_container(&mut s);
        let gone = members(&mut s, c)[0];
        run(&mut s, "shape.delete", json!({"ids": [gone]}));
        let want = state(&mut s);
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        assert_eq!(state(&mut back), want, "{ext}: a member deleted and saved in place");
        let at = back.document().unwrap();
        let text: String = at.pages.iter().flat_map(|p| p.shapes.iter()).map(|sh| ties(at, sh.id)).collect::<Vec<_>>().join(" ");
        assert!(!text.contains(&format!("Sheet.{gone}!")), "{ext}: a tie still names the deleted shape: {text}");
    }
}

#[test]
fn a_shape_dropped_into_a_container_read_from_a_file_is_saved_in_place_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut first = made();
        let dir = Dir::new();
        let path = dir.path(&format!("drop.{ext}"));
        run(&mut first, "file.save_as", json!({ "path": path }));
        let before = std::fs::read(&path).unwrap();
        let mut s = reopened(&path);
        let c = first_container(&mut s);
        run(&mut s, "container.lock", json!({"ids": [c], "locked": false}));
        let extra = drop_shape(&mut s, "rectangle", 3.5, 4.2);
        assert!(members(&mut s, c).contains(&extra), "{ext}: dropped inside the container read from the file");
        run(&mut s, "container.heading", json!({"ids": [c], "rotate": true}));
        let want = state(&mut s);
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        assert_eq!(state(&mut back), want, "{ext}: the new member and the heading after an edit in place");
        let c = first_container(&mut back);
        assert!(members(&mut back, c).contains(&extra), "{ext}: the rectangle is still a member after the reopen");
        // The undo of the three edits, saved, writes the file's bytes (nothing was saved).
        std::fs::write(&path, &before).unwrap();
        let mut undone = reopened(&path);
        let c = first_container(&mut undone);
        run(&mut undone, "container.lock", json!({"ids": [c], "locked": false}));
        drop_shape(&mut undone, "rectangle", 3.5, 4.2);
        run(&mut undone, "container.heading", json!({"ids": [c], "rotate": true}));
        for _ in 0..3 {
            run(&mut undone, "edit.undo", json!({}));
        }
        run(&mut undone, "file.save", json!({}));
        // (A `.diacraft` or a VSDX save is written from the model, with a clock; an `.odg` splice of no edit is the file's own bytes.)
        if ext == "odg" {
            assert!(std::fs::read(&path).unwrap() == before, "{ext}: the undo saves the file's bytes");
        }
    }
}

/// The outermost container of the first page: the one no other container holds.
fn first_container(s: &mut Session) -> u32 {
    let ids: Vec<u32> = doc(s).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect();
    for c in info(s, &ids) {
        if c["inside"].as_array().is_some_and(Vec::is_empty) && c["members"].as_array().is_some_and(|m| m.len() >= 3) {
            return u32::try_from(c["id"].as_u64().unwrap()).unwrap();
        }
    }
    panic!("no outer container among {ids:?}");
}

#[test]
fn an_odg_save_of_a_drawing_with_a_container_says_what_a_libreoffice_save_would_drop() {
    // OpenDocument has no container: the ties are cross-shape formulas and the settings are data DiaCraft keeps beside the shapes (`odfile/note.rs`), and the save says so.
    let mut s = made();
    let dir = Dir::new();
    let path = dir.path("note.odg");
    let r = run(&mut s, "file.save_as", json!({ "path": path }));
    let notes = r["notes"].as_array().cloned().unwrap_or_default();
    assert!(
        notes.iter().any(|n| n["class"] == "libreoffice_would_drop" && n["cross_shape_formulas"].as_u64().unwrap_or(0) > 0),
        "the save note names the ties as cross-shape formulas: {r}"
    );
}

/// What B shows of itself that must be unchanged after its frame went: its place and size, its lock, its text and its format. To six places, as an `.odg`
/// writes a length.
fn locked_member_state(s: &mut Session, id: u32) -> Json {
    let six = |v: f64| (v * 1.0e6).round() / 1.0e6;
    let cells: Vec<f64> = ["PinX", "PinY", "Width", "Height", "LockDelete"].iter().map(|c| six(num(doc(s), id, c))).collect();
    let looks = run(s, "shape.formatting", json!({"ids": [id], "page": 1}))["shapes"][0].clone();
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    let text: String = shown_parts_with(&Resolver::new(doc(s)), &at)
        .iter()
        .filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None })
        .collect();
    json!({"cells": cells, "text": text.trim(), "fill": looks["fill"], "line": looks["line"], "weight": looks["weight"]})
}

/// B is the page's one shape, holds the cells it held, is tied to nothing, and no formula of the page names the frame or the free member.
fn only_the_locked_member(s: &mut Session, b: u32, gone: [u32; 2], was: &Json, ext: &str) {
    let page = doc(s).pages.iter().find(|p| !p.background).unwrap();
    assert_eq!(page.shapes.iter().map(|sh| sh.id).collect::<Vec<_>>(), [b], "{ext}: one shape, B");
    let member = page.shapes.iter().next().unwrap();
    for cell in member.sheet.cells.values() {
        let formula = cell.formula.text().unwrap_or_default();
        assert!(!gone.iter().any(|g| formula.contains(&format!("Sheet.{g}!"))), "{ext}: {formula} names a shape that went");
    }
    assert!(member.sheet.cell("Relationships").is_none(), "{ext}: B names no frame");
    assert_eq!(locked_member_state(s, b), *was, "{ext}: B's cells");
}

/// A drawing with a container holding a free rectangle A and a rectangle B with `LockDelete` 1, a text and a red fill. → (session, C, A, B)
fn locked_in_a_container() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "shape.set_text", json!({"id": b, "text": "Kept"}));
    run(&mut s, "shape.format", json!({"ids": [b], "page": 1, "fill": "#ff0000"}));
    let c = add_container(&mut s, json!({"ids": [a, b], "heading": "Stage"}));
    crate::draw::protect::protect::lock(&mut s, b, "LockDelete", "1");
    (s, c, a, b)
}

/// The locked member that outlives its container comes back from each format as it was, from a new drawing and from a drawing read from a
/// `.vsdx` and from an `.odg`, edited and saved in place.
#[test]
fn a_locked_member_that_outlives_its_container_comes_back_from_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut s, c, a, b) = locked_in_a_container();
        let was = locked_member_state(&mut s, b);
        run(&mut s, "shape.delete", json!({"ids": [c], "page": 1}));
        only_the_locked_member(&mut s, b, [c, a], &was, ext);
        let dir = Dir::new();
        let path = dir.path(&format!("new.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        only_the_locked_member(&mut reopened(&path), b, [c, a], &was, ext);
        if ext == "diacraft" {
            continue;
        }
        let (mut first, c, a, b) = locked_in_a_container();
        let path = dir.path(&format!("source.{ext}"));
        run(&mut first, "file.save_as", json!({ "path": path }));
        let mut s = reopened(&path);
        let was = locked_member_state(&mut s, b);
        run(&mut s, "shape.delete", json!({"ids": [c], "page": 1}));
        only_the_locked_member(&mut s, b, [c, a], &was, ext);
        run(&mut s, "file.save", json!({}));
        only_the_locked_member(&mut reopened(&path), b, [c, a], &was, ext);
    }
}

/// Observed: the list that stays with its locked lane comes back from each format as it was after the delete.
#[test]
fn a_list_that_stays_with_its_locked_lane_comes_back_from_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut s, made) = crate::draw::container::swimlane::made("horizontal");
        let lanes = crate::draw::container::swimlane::ids(&made["lanes"]);
        let list = u32::try_from(made["lane_list"].as_u64().unwrap()).unwrap();
        crate::draw::protect::protect::lock(&mut s, lanes[1], "LockDelete", "1");
        run(&mut s, "shape.delete", json!({"ids": [list], "page": 1}));
        let want = (locked_member_state(&mut s, lanes[1]), ties(doc(&s), list), ties(doc(&s), lanes[1]));
        assert!(!want.1.contains(&format!("Sheet.{}!", lanes[0])), "{ext}: {}", want.1);
        let dir = Dir::new();
        let path = dir.path(&format!("list.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        assert!(doc(&back).find_shape(Owner::Page(1), lanes[0]).is_none(), "{ext}: the free lane is gone");
        let got = (locked_member_state(&mut back, lanes[1]), ties(doc(&back), list), ties(doc(&back), lanes[1]));
        assert_eq!(got, want, "{ext}");
    }
}

/// A Cross-Functional Flowchart of two lanes, the second (B) with a heading and a red fill of its own and `LockDelete` 1. → (session, the frame, what goes with it, B)
fn a_chart_with_a_locked_lane() -> (Session, u32, Vec<u32>, u32) {
    let (mut s, made) = crate::draw::container::swimlane::made("horizontal");
    let one = |key: &str| u32::try_from(made[key].as_u64().unwrap()).unwrap();
    let (frame, list, phase_list) = (one("frame"), one("lane_list"), one("phase_list"));
    let lanes = crate::draw::container::swimlane::ids(&made["lanes"]);
    let b = lanes[1];
    run(&mut s, "shape.set_text", json!({"id": b, "text": "Kept lane"}));
    run(&mut s, "shape.format", json!({"ids": [b], "page": 1, "fill": "#ff0000"}));
    crate::draw::protect::protect::lock(&mut s, b, "LockDelete", "1");
    let gone = [frame, list, lanes[0], phase_list].into_iter().chain(crate::draw::container::swimlane::ids(&made["phases"])).collect();
    (s, frame, gone, b)
}

/// Every cell and the rest of B but its `Relationships`.
pub(crate) fn all_but_ties(s: &Session, id: u32) -> Shape {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    let mut shape = Shape::clone(doc(s).shape(&at).unwrap());
    Arc::make_mut(&mut shape.sheet).remove_cell(&CellAddr::direct("Relationships"));
    shape
}

/// What is left of a flowchart whose frame went: B is the page's one shape, tied to nothing, and nothing in it names a shape that went.
fn only_the_locked_lane(s: &mut Session, b: u32, gone: &[u32], was: &Json, ext: &str) {
    let page = doc(s).pages.iter().find(|p| !p.background).unwrap();
    assert_eq!(page.shapes.iter().map(|sh| sh.id).collect::<Vec<_>>(), [b], "{ext}: one shape, B");
    let lane = page.shapes.iter().next().unwrap();
    let text = format!("{lane:?}");
    for g in gone {
        assert!(!text.contains(&format!("Sheet.{g}!")), "{ext}: a formula of B names the shape {g} that went");
    }
    assert!(lane.sheet.cell("Relationships").is_none(), "{ext}: B is in no list and no frame");
    assert_eq!(locked_member_state(s, b), *was, "{ext}: B's cells");
}

/// What the commands say of what is left: the page lists no structure, a lane cannot be put beside B, a rectangle dropped in B joins it and moves with it, and a
/// new structure on the page leaves B alone.
fn the_commands_on_what_is_left(s: &mut Session, b: u32, ext: &str) {
    let found = run(s, "swimlane.info", json!({}));
    assert_eq!(found["structures"].as_array().map(Vec::len), Some(0), "{ext}: {found}");
    let words = s.execute("swimlane.insert", &json!({"lane": b, "where": "after"})).unwrap_err().to_string();
    assert!(words.contains(&format!("shape {b} is not a part of a cross-functional flowchart")), "{ext}: {words}");
    let (x0, y0, x1, y1) = boxed(doc(s), b);
    let r = drop_shape(s, "rectangle", (x0 + x1) / 2.0, (y0 + y1) / 2.0);
    assert!(members(s, b).contains(&r), "{ext}: the rectangle joins B");
    let was = (num(doc(s), r, "PinX"), num(doc(s), r, "PinY"));
    run(s, "shape.move", json!({"ids": [b], "dx": 0.5, "dy": -0.25}));
    let now = (num(doc(s), r, "PinX"), num(doc(s), r, "PinY"));
    assert!((now.0 - was.0 - 0.5).abs() < 1e-6 && (now.1 - was.1 + 0.25).abs() < 1e-6, "{ext}: it moves with B: {was:?} to {now:?}");
    let kept = all_but_ties(s, b);
    let made = run(s, "swimlane.create", json!({"x": 1.0, "y": 4.0, "length": 5.0, "thickness": 1.0, "lanes": 2}));
    let found = run(s, "swimlane.info", json!({}));
    assert_eq!(found["structures"].as_array().map(Vec::len), Some(1), "{ext}: {found}");
    let lanes = crate::draw::container::swimlane::ids(&made["lanes"]);
    assert!(!lanes.contains(&b), "{ext}: {made}");
    assert_eq!(all_but_ties(s, b), kept, "{ext}: B is left alone");
}

/// Project rule: the locked lane that outlives its frame keeps every cell but `Relationships`, and comes back from each format as it was, from a
/// new drawing and from a drawing read from a `.vsdx` and from an `.odg`, edited and saved in place. Then it is a container on its own.
#[test]
fn a_locked_lane_that_outlives_its_frame_comes_back_from_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut s, frame, gone, b) = a_chart_with_a_locked_lane();
        let (was, cells) = (locked_member_state(&mut s, b), all_but_ties(&s, b));
        run(&mut s, "shape.delete", json!({"ids": [frame], "page": 1}));
        assert_eq!(all_but_ties(&s, b), cells, "{ext}: every cell of B but Relationships");
        only_the_locked_lane(&mut s, b, &gone, &was, ext);
        let dir = Dir::new();
        let path = dir.path(&format!("new.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        only_the_locked_lane(&mut back, b, &gone, &was, ext);
        the_commands_on_what_is_left(&mut back, b, ext);
        if ext == "diacraft" {
            continue;
        }
        let (mut first, frame, gone, b) = a_chart_with_a_locked_lane();
        let path = dir.path(&format!("source.{ext}"));
        run(&mut first, "file.save_as", json!({ "path": path }));
        let mut s = reopened(&path);
        let was = locked_member_state(&mut s, b);
        run(&mut s, "shape.delete", json!({"ids": [frame], "page": 1}));
        only_the_locked_lane(&mut s, b, &gone, &was, ext);
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        only_the_locked_lane(&mut back, b, &gone, &was, ext);
        the_commands_on_what_is_left(&mut back, b, ext);
    }
}

/// A flowchart of two lanes with a rectangle R in the first, with a text, a red fill and `LockDelete` 1. → (session, the frame, the list of lanes, R)
fn a_chart_with_a_locked_shape_in_a_free_lane() -> (Session, u32, u32, u32) {
    let (mut s, made) = crate::draw::container::swimlane::made("horizontal");
    let one = |key: &str| u32::try_from(made[key].as_u64().unwrap()).unwrap();
    let (frame, list) = (one("frame"), one("lane_list"));
    let lane = crate::draw::container::swimlane::ids(&made["lanes"])[0];
    let (x0, y0, x1, y1) = boxed(doc(&s), lane);
    let r = drop_shape(&mut s, "rectangle", x0 + (x1 - x0) * 0.4, (y0 + y1) / 2.0);
    assert!(members(&mut s, lane).contains(&r), "the fixture: R stands in the lane");
    run(&mut s, "shape.set_text", json!({"id": r, "text": "Kept shape"}));
    run(&mut s, "shape.format", json!({"ids": [r], "page": 1, "fill": "#ff0000"}));
    crate::draw::protect::protect::lock(&mut s, r, "LockDelete", "1");
    (s, frame, list, r)
}

/// The `ID`s of the shapes of the first page, in drawing order.
fn page_ids(s: &Session) -> Vec<u32> {
    doc(s).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect()
}

/// What a drawing holds after the delete, to be found again: its shapes, R's cells but its ties, and the ties of every shape.
fn kept_state(s: &mut Session, r: u32) -> (Vec<u32>, Json, Vec<String>) {
    let ids = page_ids(s);
    let formulas = ids.iter().map(|id| ties(doc(s), *id)).collect();
    (ids, locked_member_state(s, r), formulas)
}

/// Project rule: after the list's case and after the frame's, the drawing saved as `.diacraft`, `.vsdx` and `.odg` and opened again holds the same shapes,
/// with R's cells as after the delete. A second Delete with the empty list still selected takes the list, as with any empty list of lanes, and after the
/// frame's case the page lists no structure.
#[test]
fn a_locked_shape_that_outlives_its_lanes_comes_back_from_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        for from_frame in [false, true] {
            let (mut s, frame, list, r) = a_chart_with_a_locked_shape_in_a_free_lane();
            let cells = all_but_ties(&s, r);
            run(&mut s, "shape.delete", json!({"ids": [if from_frame { frame } else { list }], "page": 1}));
            assert_eq!(all_but_ties(&s, r), cells, "{ext} {from_frame}: every cell of R but Relationships");
            let want = kept_state(&mut s, r);
            assert!(ties(doc(&s), r).is_empty(), "{ext} {from_frame}: R is in no container");
            assert_eq!(want.0.contains(&list), !from_frame, "{ext} {from_frame}: {:?}", want.0);
            let dir = Dir::new();
            let path = dir.path(&format!("kept.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = reopened(&path);
            assert_eq!(kept_state(&mut back, r), want, "{ext} {from_frame}: saved and opened again");
            if from_frame {
                assert_eq!(want.0, [r], "{ext}: R is all that stays");
                let found = run(&mut back, "swimlane.info", json!({}));
                assert_eq!(found["structures"].as_array().map(Vec::len), Some(0), "{ext}: {found}");
            }
        }
        // The empty list, still selected after the first Delete, goes with the second; the frame, the phases and R stay.
        let (mut s, frame, list, r) = a_chart_with_a_locked_shape_in_a_free_lane();
        run(&mut s, "shape.delete", json!({"ids": [list], "page": 1}));
        let was = page_ids(&s);
        let answer = run(&mut s, "shape.delete", json!({"ids": [list], "page": 1}));
        assert_eq!(answer["deleted"].as_u64(), Some(1), "{ext}: {answer}");
        let now = page_ids(&s);
        assert_eq!(now, was.iter().copied().filter(|i| *i != list).collect::<Vec<_>>(), "{ext}: {answer}");
        assert!(now.contains(&frame) && now.contains(&r), "{ext}");
    }
}

/// A shape that takes the number of one that is gone, after a save and a reopening, is no member of the container the other was in. Whatever command took the first shape
/// away: a delete, an operation on shapes, a layer removed with its shapes, or the group whose last member was taken out.
#[test]
fn a_new_shape_is_no_member_in_the_place_of_one_that_is_gone() {
    let mut taken = Vec::new();
    for ext in ["vsdx", "odg"] {
        for (command, grouped) in
            [("shape.delete", false), ("shape.subtract", false), ("layer.delete", false), ("shape.ungroup", true), ("shape.remove_from_group", true)]
        {
            let mut s = blank_session();
            let c = add_container(&mut s, json!({"x": 4.0, "y": 5.0, "width": 5.0, "height": 4.0}));
            let a = drop_shape(&mut s, "rectangle", 3.5, 5.0);
            let b = drop_shape(&mut s, "rectangle", 4.0, 5.0);
            run(&mut s, "layer.add", json!({"name": "Draft"}));
            run(&mut s, "layer.assign", json!({"ids": [a, b], "layers": ["Draft"]}));
            let params = if grouped {
                let group = run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].clone();
                run(&mut s, "container.add_member", json!({"ids": [group], "container": c}));
                if command == "shape.ungroup" { json!({"ids": [group]}) } else { json!({"ids": [a, b]}) }
            } else if command == "layer.delete" {
                json!({"layer": "Draft", "shapes": "delete"})
            } else {
                json!({"ids": [a, b]})
            };
            run(&mut s, command, params);
            let dir = Dir::new();
            let path = dir.path(&format!("drawing.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = reopened(&path);
            // Four shapes far from the container.
            let new: Vec<u32> = (0..4u8).map(|row| drop_shape(&mut back, "ellipse", 14.0, 1.0 + 2.0 * f64::from(row))).collect();
            let held = members(&mut back, c);
            if held.iter().any(|id| new.contains(id)) {
                taken.push(format!("{command}, {ext}: the new shapes {new:?}, the members {held:?}"));
            }
        }
    }
    assert!(taken.is_empty(), "a new shape is taken for a member that is gone: {taken:#?}");
}
