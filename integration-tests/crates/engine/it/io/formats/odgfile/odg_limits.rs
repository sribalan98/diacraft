//! The General figures an `.odg` cannot hold as DiaCraft does (`docs/gaps.md` F25): ruled limits of the format's writer, held by an exact refusal that writes nothing and loses
//! nothing. The eleven figures whose drop turns their group are written (`odg_flip.rs`).

use std::path::Path;

use diacraft_doc::Shape;
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, four};
use crate::stencil::families::stencils2_support::{assert_reads_back_as_made, reopened};
use crate::support::native_common::Dir;
use crate::support::odg_build::open_drawing;
use crate::{blank_session, run};

/// The one-dimensional figures drawn as groups, which the writer does not write yet.
pub(crate) const LINE_GROUPS: [&str; 4] =
    ["blocks.1d-single", "blocks.1d-single-open", "blocks-perspective.1d-left-right-arrow", "blocks-perspective.1d-up-down-arrow"];

/// What the refusal of a one-dimensional group says.
pub(crate) const LINE_GROUP: &str = "a new line or connector that is a group";

/// The figures drawn as a group that draws a figure of its own beside its members (an end of a cylinder, a panel of a ribbon, a face's disc and mouth), whose own outline changes when the
/// group is resized. **An `.odg` they are saved in keeps them resized**: the group's own `Geometry` rides in its entry of DiaCraft's document file, and a `draw:g` holds
/// none, so the change is no edit of the group's element. Other programs draw only the members of each.
pub(crate) const OWN_FIGURE_GROUPS: [&str; 13] = [
    "cube",
    "can",
    "inverted_cone",
    "pyramid",
    "decorative.folded-corner",
    "decorative.ribbon",
    "decorative.down-ribbon",
    "decorative.curved-up-ribbon",
    "decorative.curved-down-ribbon",
    "decorative.vertical-scroll",
    "decorative.smiling-face",
    "decorative.neutral-face",
    "decorative.frowning-face",
];

/// The refusal of a figure an `.odg` cannot hold, if `master` is one.
pub(crate) fn refusal_of(master: &str) -> Option<&'static str> {
    LINE_GROUPS.contains(&master).then_some(LINE_GROUP)
}

/// Whether a drop of `master` makes a group.
pub(crate) fn drops_a_group(master: &str) -> bool {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 4.0}));
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().any(|shape| !shape.children.is_empty())
}

/// What a save keeps of each shape of the first page: its members and the numbers of its frame.
fn held(s: &Session) -> Vec<(usize, Vec<Option<String>>)> {
    let frame = |shape: &Shape| {
        ["PinX", "PinY", "Width", "Height", "Angle", "FlipX", "FlipY"]
            .iter()
            .map(|name| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()))
            .collect()
    };
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| (shape.children.len(), frame(shape))).collect()
}

/// Drops `master` alone and holds the `.odg` save to its refusal in words, with nothing written, the drawing and its undo as they were, and the `.diacraft` and `.vsdx` saves of the same
/// drawing, read again, to the shapes it had.
#[track_caller]
pub(crate) fn assert_refused_without_loss(master: &str, words: &str) {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 4.0}));
    let (steps, before) = (s.history().unwrap().undo_len(), held(&s));
    let dir = Dir::new();
    let odg = dir.path("refused.odg");
    let refused = s.execute("file.save_as", &json!({ "path": odg })).map(|said: Value| said.to_string()).expect_err(master).to_string();
    assert!(refused.contains(words) && refused.contains("Nothing was written"), "{master}: {refused}");
    assert!(!Path::new(&odg).exists(), "{master}: nothing is written");
    assert_eq!((s.history().unwrap().undo_len(), s.is_dirty()), (steps, true), "{master}: the drawing and its undo are as they were");
    assert_eq!(held(&s), before, "{master}");
    assert_kept_elsewhere(&mut s, master);
}

/// The `.diacraft` and `.vsdx` saves of the drawing of `s`, read again, hold the shapes it has: the `.diacraft` file their frames too.
#[track_caller]
fn assert_kept_elsewhere(s: &mut Session, master: &str) {
    let before = held(s);
    let members = |of: &[(usize, Vec<Option<String>>)]| of.iter().map(|(members, _)| *members).collect::<Vec<_>>();
    let dir = Dir::new();
    for path in [dir.path("kept.diacraft"), dir.path("kept.vsdx")] {
        run(s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(members(&held(&again)), members(&before), "{master} {path}");
        if path.ends_with(".diacraft") {
            assert_eq!(held(&again), before, "{master}: the .diacraft file keeps the shapes");
        }
    }
}

/// A quarter wider and a quarter lower, about the same pin.
fn resize(s: &mut Session, id: u32) {
    let doc = s.document().unwrap();
    let frame = diacraft_engine::draw::shape_frame(doc, doc.pages.get(0).unwrap().id, id).unwrap();
    let (width, height) = (frame.width * 1.25, frame.height * 0.75);
    run(s, "shape.resize", json!({"id": id, "x": frame.pin_x - width / 2.0, "y": frame.pin_y - height / 2.0, "width": width, "height": height}));
}

fn dropped(s: &mut Session, master: &str, page: u32) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 2.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The shapes of page 0 of `doc` from place `from` on, each with its frame and the frames of its members, to the depth of the tree.
fn frames_from(doc: &diacraft_doc::Document, from: usize) -> Vec<[f64; 4]> {
    let page = doc.pages.get(0).unwrap();
    let mut out = Vec::new();
    let mut stack: Vec<&Shape> = page.shapes.iter().skip(from).rev().map(|s| &**s).collect();
    while let Some(shape) = stack.pop() {
        let n = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN);
        out.push([n("PinX"), n("PinY"), n("Width"), n("Height")]);
        stack.extend(shape.children.iter().rev().map(|c| &**c));
    }
    out
}

/// Each figure drawn as a group with a figure of its own, dropped twice into an opened `.odg`, saved, and one of the two resized (moved first or not): **the file saves the
/// resize** (in place and as another file of the drawing), reads back in DiaCraft as the same picture with the same connection points, and keeps the untouched one as it was; a second save is no
/// edit.
#[test]
fn a_resized_figure_that_draws_a_figure_of_its_own_is_saved_by_an_opened_odg_and_reads_back_as_the_same_picture() {
    for master in OWN_FIGURE_GROUPS {
        for moved_first in [false, true] {
            let said = format!("{master}, moved first: {moved_first}");
            let dir = crate::support::odg_build::Dir::new();
            let mut s = open_drawing(&dir, &four());
            let id = dropped(&mut s, master, 0);
            let untouched = run(&mut s, "shape.drop", json!({"master": master, "page": 0, "x": 6.0, "y": 7.0}));
            assert!(untouched["id"].as_u64().is_some(), "{said}");
            run(&mut s, "file.save", json!({}));
            assert_reads_back_as_made(s.document().unwrap(), reopened(&dir).document().unwrap(), 4, &said);
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
            let kept = frames_from(reopened(&dir).document().unwrap(), 5);
            if moved_first {
                run(&mut s, "shape.move", json!({"ids": [id], "dx": 1.5, "dy": 0.5}));
                run(&mut s, "file.save", json!({}));
                assert_reads_back_as_made(s.document().unwrap(), reopened(&dir).document().unwrap(), 4, &said);
            }
            resize(&mut s, id);
            let saved = run(&mut s, "file.save", json!({}));
            assert_eq!(saved["edited"], true, "{said}: the resize is saved: {saved}");
            assert_eq!(saved["warning_count"], 0, "{said}: and the save says nothing of it: {saved}");
            let again = reopened(&dir);
            assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 4, &format!("{said}, resized"));
            assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 5, &format!("{said}, the untouched one"));
            let now = frames_from(again.document().unwrap(), 5);
            assert_eq!(now.len(), kept.len(), "{said}: the untouched one and its members");
            for (a, b) in kept.iter().zip(&now) {
                assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9), "{said}: the untouched one is as it was: {a:?} against {b:?}");
            }
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
            // As another file of the drawing it opened, too.
            let other = dir.path("b.odg");
            run(&mut s, "file.save_as", json!({ "path": other }));
            let mut read = Session::isolated();
            run(&mut read, "file.open", json!({ "path": other }));
            assert_reads_back_as_made(s.document().unwrap(), read.document().unwrap(), 4, &format!("{said}, as another file"));
            assert!(Path::new(&other).exists(), "{said}");
        }
        // A drawing that was never an `.odg` holds the resized figure as it is.
        let mut s = blank_session();
        let id = dropped(&mut s, master, 1);
        resize(&mut s, id);
        let dir = crate::support::odg_build::Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        assert_reads_back_as_made(s.document().unwrap(), reopened(&dir).document().unwrap(), 0, &format!("{master} in a new drawing"));
    }
}
