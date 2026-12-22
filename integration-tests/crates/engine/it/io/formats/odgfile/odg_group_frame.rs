//! The groups whose frame is not the box of their members (the three faces, whose eyes are smaller than the disc the group draws, and the two Venn diagrams with a caption, whose
//! caption stands beside the circles). **`.diacraft` and VSDX keep their frames** (the controls); **an `.odg` keeps them** in DiaCraft's document file, on the first drop and after a
//! resize. Its standard markup places the members on the page and the figure the group draws itself as one more member, so other programs draw a face's disc and mouth
//! under its eyes (`odg_group_geom.rs`).

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::run;
use crate::stencil::families::stencils2_support::assert_reads_back_as_made;
use crate::support::odg_build::{Dir, content_of, part_of};

/// The groups whose members do not fill them, and how many members each has.
const ROOMY: [(&str, usize); 5] = [
    ("decorative.smiling-face", 2),
    ("decorative.neutral-face", 2),
    ("decorative.frowning-face", 2),
    ("venn.2-sets-venn-with-caption", 0),
    ("venn.3-sets-venn-with-caption", 0),
];

/// The frame of the first shape of page 0 and of each of its members, depth first, as the engine reads it (an instance's cells are its master's where it holds none).
fn frames(doc: &Document) -> Vec<[f64; 5]> {
    let page = doc.pages.get(0).unwrap();
    let mut out = Vec::new();
    let mut stack: Vec<&Shape> = vec![&**page.shapes.get(0).unwrap()];
    while let Some(shape) = stack.pop() {
        let f = diacraft_engine::draw::shape_frame(doc, page.id, shape.id).unwrap();
        out.push([f.pin_x, f.pin_y, f.width, f.height, f.angle]);
        stack.extend(shape.children.iter().rev().map(|c| &**c));
    }
    out
}

#[track_caller]
fn assert_same_frames(made: &Document, read: &Document, what: &str) {
    let (a, b) = (frames(made), frames(read));
    assert_eq!(a.len(), b.len(), "{what}: the group and its members");
    for (x, y) in a.iter().zip(&b) {
        assert!(x.iter().zip(y).all(|(p, q)| (p - q).abs() < 1e-6), "{what}: {x:?} in the session, {y:?} in the file");
    }
}

/// A new drawing of `master` alone, dropped at (4, 4) inches, and resized to half as wide again and three quarters as high when `resized`.
fn dropped(master: &str, resized: bool) -> Session {
    let mut s = diacraft_testkit::fixtures::blank_session();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let stencil = diacraft_engine::stencil::stencils().iter().find(|st| st.masters().iter().any(|m| m.id == master)).unwrap().id;
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "stencil": stencil, "page": page, "x": 4.0, "y": 4.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    if resized {
        let doc = s.document().unwrap();
        let f = diacraft_engine::draw::shape_frame(doc, page, id).unwrap();
        let (w, h) = (f.width * 1.5, f.height * 0.75);
        run(&mut s, "shape.resize", json!({ "id": id, "page": page, "x": f.pin_x - w / 2.0, "y": f.pin_y - h / 2.0, "width": w, "height": h }));
    }
    s
}

/// `s` saved as `name` in `dir` and read again.
fn saved_and_read(s: &mut Session, dir: &Dir, name: &str) -> (serde_json::Value, Session) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path(name) }));
    (saved, again)
}

/// The controls: a `.diacraft` file and a VSDX file keep each group's frame and draw it as the session does, on the first drop and after a resize. A VSDX
/// group has a frame of its own, and the native format holds the whole model.
#[test]
fn a_diacraft_and_a_vsdx_file_keep_the_frame_of_a_group_its_members_do_not_fill() {
    for (master, _) in ROOMY {
        for resized in [false, true] {
            let mut s = dropped(master, resized);
            for name in ["a.diacraft", "a.vsdx"] {
                let what = format!("{master}, resized {resized}, {name}");
                let dir = Dir::new();
                let (_, again) = saved_and_read(&mut s, &dir, name);
                assert_same_frames(s.document().unwrap(), again.document().unwrap(), &what);
                assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, &what);
            }
        }
    }
}

/// **An `.odg` keeps it**, on the first drop and after a resize: the save says nothing, the file reads back with the group's frame and its members' and draws as the session
/// does, and its document file's entry holds the frame (`box` and `frame`). **Its standard markup is the members and the group's own figure**: a face's `draw:g` holds the disc
/// and the mouth first, then its two eyes; a Venn diagram, which draws nothing of its own, holds its
/// members alone.
#[test]
fn an_odg_keeps_the_frame_of_a_group_its_members_do_not_fill_and_its_markup_is_the_members_and_the_groups_own_figure() {
    for (master, eyes) in ROOMY {
        for resized in [false, true] {
            let what = format!("{master}, resized {resized}");
            let mut s = dropped(master, resized);
            let dir = Dir::new();
            let (saved, again) = saved_and_read(&mut s, &dir, "a.odg");
            assert_eq!(saved["warning_count"], 0, "{what}: the save says nothing: {saved}");
            assert_same_frames(s.document().unwrap(), again.document().unwrap(), &what);
            assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, &what);
            let bytes = dir.read("a.odg");
            let docfile = part_of(&bytes, "DiaCraft/document.xml");
            assert!(docfile.contains(" box=\"") && docfile.contains(" frame=\""), "{what}: the entry keeps the frame: {docfile}");
            if eyes > 0 {
                let content = content_of(&bytes);
                let group = content.split("<draw:g").nth(1).unwrap().split("</draw:g>").next().unwrap().to_owned();
                assert_eq!(
                    group.matches("<draw:custom-shape").count(),
                    eyes + 1,
                    "{what}: the markup holds the face's own figure and the eyes: {group}"
                );
                assert_eq!(
                    group.matches("draw:enhanced-path=\"U 10800 10800 10800 10800 0 360 N\"").count(),
                    eyes,
                    "{what}: each an ellipse: {group}"
                );
            }
        }
    }
}
