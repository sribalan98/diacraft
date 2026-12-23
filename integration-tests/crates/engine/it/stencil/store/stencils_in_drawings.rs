//! The built-in stencils a drawing had open come back when it is opened: a drawing started from the Basic Network Diagram
//! template and saved reopens with those stencils, so `window.stencil` finds `network`. The list rides in DiaCraft's data (`template::STENCILS_CHILD`), which `.diacraft`, `.vsdx` and
//! `.odg` all carry; a file with no list opens the stencils its masters came from.
//!
//! Every package is made by the engine's own writer; no file from another application is used (AGENTS.md).

use std::sync::Arc;

use diacraft_doc::{DIACRAFT_URN, Document, RawAttrs, RawElement, RawNode};
use diacraft_engine::Session;
use diacraft_engine::template::{self, STENCILS_CHILD};
use diacraft_native::{State, WriteOptions as NativeWriteOptions};
use diacraft_vsdx::{Kind, Variant, WriteOptions, write_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

const DEFAULTS: [&str; 7] = ["basic", "flowchart", "decorative", "arrows", "gane-sarson", "cross-functional", "orgchart"];

/// The ids of the built-in stencils that are open, in the order the Shapes window lists them (the stencil files, `file-1` and the like, are left out).
fn open_ids(s: &mut Session) -> Vec<String> {
    let listed = run(s, "stencil.list", json!({}));
    listed["stencils"].as_array().unwrap().iter().filter(|st| st["builtin"] == true).map(|st| st["id"].as_str().unwrap().to_owned()).collect()
}

fn started_from_network() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": "basic_network" }));
    run(&mut s, "shape.drop", json!({ "master": "network.router", "page": 1, "x": 3.0, "y": 4.0 }));
    s
}

/// The bytes of a drawing (a `.vsdx`) whose DiaCraft data holds `list` as the `open` attribute of the `stencils` child, put there as it is: a file somebody sent could say anything.
fn vsdx_with_list(list: &str) -> Vec<u8> {
    let mut document = Document::new_blank();
    assert!(document.set_diacraft_child(STENCILS_CHILD, Some(&[("open", list)])));
    let options = WriteOptions { variant: Some(Variant { kind: Kind::Drawing, macro_enabled: false }), ..WriteOptions::default() };
    write_with(&document, None, &options).unwrap().bytes
}

#[test]
fn a_drawing_started_from_the_network_template_reopens_with_the_stencils_it_had_open_in_every_format() {
    // The demo's steps: `file.new {template: "basic_network"}`, drop shapes, `file.save_as`, `file.new`, `file.open`, then `window.stencil {stencil: "network"}`.
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = started_from_network();
        assert_eq!(open_ids(&mut s), ["computers", "network"], "{extension}: the template's stencils");
        let path = dir.path(&format!("office-network.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        run(&mut s, "file.new", json!({}));
        assert_eq!(open_ids(&mut s), ["basic"], "{extension}: a blank drawing has Basic Shapes");
        let opened = run(&mut s, "file.open", json!({ "path": path }));
        assert_eq!(open_ids(&mut s), ["computers", "network"], "{extension}: the stencils the drawing had open are open again: {opened}");
        assert_eq!(opened["stencils"], json!({ "open": ["computers","network"], "ignored": 0 }), "{extension}: the answer says what was opened");
        assert_eq!(opened["file"]["warning_count"], 0, "{extension}: {opened}");
        check_session(&s).unwrap();
    }
}

/// A template names its stencils, the person then closes one and opens another, and Saves As: the file opens exactly what was open at that moment.
#[test]
fn a_save_as_keeps_the_stencils_opened_and_closed_after_a_template_in_every_format() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = started_from_network();
        run(&mut s, "stencil.close", json!({ "id": "computers" }));
        run(&mut s, "stencil.open", json!({ "id": "flowchart" }));
        run(&mut s, "shape.drop", json!({ "master": "decision", "page": 1, "x": 5.0, "y": 4.0 }));
        assert_eq!(open_ids(&mut s), ["network", "flowchart"], "{extension}");
        let path = dir.path(&format!("family.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        // A save into the file the Save As wrote, with nothing edited after it, writes the file as it is: the list the Save As recorded is not taken out again.
        let bytes = dir.read(&format!("family.{extension}"));
        run(&mut s, "file.save", json!({}));
        assert_eq!(dir.read(&format!("family.{extension}")), bytes, "{extension}: an unchanged save after the Save As writes the same file");
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(open_ids(&mut again), ["network", "flowchart"], "{extension}: what was open at the Save As, no more and no fewer");
    }
}

/// Every built-in stencil is closed by hand: the explicit empty list is kept by an `.odg` save, so the reopened drawing opens none and an unchanged save writes the same file.
#[test]
fn an_odg_saved_with_every_built_in_closed_opens_none_and_an_unchanged_save_writes_the_same_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    for id in DEFAULTS {
        run(&mut s, "stencil.close", json!({ "id": id }));
    }
    assert!(open_ids(&mut s).is_empty(), "every built-in stencil is closed");
    let path = dir.path("closed.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let bytes = dir.read("closed.odg");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("closed.odg"), bytes, "an unchanged save writes the same file");
    let mut t = Session::isolated();
    let opened = run(&mut t, "file.open", json!({ "path": path }));
    assert!(open_ids(&mut t).is_empty(), "an explicitly empty list opens none: {opened}");
    assert_eq!(template::stencil_names(doc(&t)).map(|n| n.ids), Some(Vec::new()), "the file holds the empty list");
}

/// The file's DiaCraft data is of a version this build does not read: it is kept as it is and no list is put in its place, and the save says so.
#[test]
fn a_later_builds_diacraft_data_is_kept_by_an_odg_save_and_the_stencils_are_not_recorded() {
    let child = RawElement { name: "dc:stencils".into(), attrs: RawAttrs::from_pairs([("open", "network")]), children: Vec::new() };
    let data = RawElement {
        name: "dc:Data".into(),
        attrs: RawAttrs::from_pairs([("xmlns:dc", DIACRAFT_URN), ("dc:version", "99")]),
        children: vec![RawNode::Element(child)],
    };
    let mut document = Document::new_blank();
    document.diacraft = Some(Arc::new(data));
    let bytes = diacraft_native::write(&document, &State::default(), None, &NativeWriteOptions::default()).unwrap().bytes;
    let dir = Dir::new();
    let path = dir.write("later.diacraft", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    assert_eq!(open_ids(&mut s), DEFAULTS, "a later build's list is not read");
    run(&mut s, "stencil.open", json!({ "id": "computers" }));
    let odg = dir.path("later.odg");
    let saved = run(&mut s, "file.save_as", json!({ "path": odg }));
    let words: Vec<&str> = saved["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
    assert!(words.iter().any(|w| w.contains("not recorded") && w.contains("version this build does not read")), "{words:?}");
    let mut t = Session::isolated();
    let opened = run(&mut t, "file.open", json!({ "path": odg }));
    assert_eq!(open_ids(&mut t), DEFAULTS, "the file keeps its data and got no list: {opened}");
    assert_eq!(doc(&t).diacraft.as_deref(), document.diacraft.as_deref(), "the later version's data is kept as it was");
    check_session(&t).unwrap();
}

#[test]
fn the_stencils_opened_by_hand_are_saved_with_the_drawing_and_open_again_in_a_diacraft_file_and_a_vsdx_file() {
    for extension in ["diacraft", "vsdx"] {
        let dir = Dir::new();
        let mut s = blank_session();
        run(&mut s, "stencil.open", json!({ "id": "computers" }));
        run(&mut s, "stencil.open", json!({ "id": "network" }));
        drop_shape(&mut s, "rectangle", 3.0, 3.0);
        let mut want: Vec<&str> = DEFAULTS.to_vec();
        want.extend(["computers", "network"]);
        assert_eq!(open_ids(&mut s), want);
        let path = dir.path(&format!("drawing.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        assert!(!s.is_dirty(), "{extension}: a save of the stencil list is no edit");
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({ "path": path }));
        assert_eq!(open_ids(&mut t), want, "{extension}: the stencils open when it was saved, in their order");
        // A save into the file keeps the list up to date: another stencil opened, saved, opened again.
        run(&mut t, "stencil.open", json!({ "id": "bpmn" }));
        run(&mut t, "file.save", json!({}));
        let mut u = Session::isolated();
        run(&mut u, "file.open", json!({ "path": path }));
        want.push("bpmn");
        assert_eq!(open_ids(&mut u), want, "{extension}: a Save into the file records the stencils open then");
        check_session(&u).unwrap();
    }
}

#[test]
fn a_drawing_that_is_saved_with_the_stencils_it_opened_with_has_no_list_and_an_unedited_save_changes_no_byte() {
    for extension in ["diacraft", "vsdx"] {
        let dir = Dir::new();
        let mut s = blank_session();
        drop_shape(&mut s, "rectangle", 3.0, 3.0);
        let path = dir.path(&format!("plain.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        assert!(template::stencil_names(doc(&s)).is_none(), "{extension}: the default stencils say nothing");
        let first = dir.read(&format!("plain.{extension}"));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({ "path": path }));
        assert_eq!(open_ids(&mut t), DEFAULTS);
        run(&mut t, "file.save", json!({}));
        assert_eq!(
            dir.read(&format!("plain.{extension}")),
            first,
            "{extension}: an unedited save of a drawing whose stencils did not change writes the same file"
        );
        assert!(template::stencil_names(doc(&t)).is_none());
    }
}

#[test]
fn a_file_that_names_no_stencil_opens_the_stencils_its_masters_came_from() {
    // A shape dropped by its master's id needs no stencil open: the drawing holds the master, whose fixed identity says which stencil it came from.
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = blank_session();
        run(&mut s, "shape.drop", json!({ "master": "network.router", "page": 1, "x": 3.0, "y": 4.0 }));
        assert_eq!(open_ids(&mut s), DEFAULTS, "{extension}: the stencil was not opened, only a master of it dropped");
        let document = doc(&s).clone();
        let bytes = match extension {
            "diacraft" => diacraft_native::write(&document, &State::default(), None, &NativeWriteOptions::default()).unwrap().bytes,
            "vsdx" => {
                write_with(
                    &document,
                    None,
                    &WriteOptions { variant: Some(Variant { kind: Kind::Drawing, macro_enabled: false }), ..WriteOptions::default() },
                )
                .unwrap()
                .bytes
            }
            _ => diacraft_odg::write_with(&document, None, &diacraft_odg::WriteOptions::default()).unwrap().bytes,
        };
        let path = dir.write(&format!("by-masters.{extension}"), &bytes);
        let mut t = Session::isolated();
        let opened = run(&mut t, "file.open", json!({ "path": path }));
        let mut want: Vec<&str> = DEFAULTS.to_vec();
        want.push("network");
        assert_eq!(open_ids(&mut t), want, "{extension}: the stencil the master came from is open: {opened}");
    }
}

#[test]
fn a_file_that_names_ten_thousand_stencils_or_names_that_are_not_built_in_opens_what_it_can_and_says_what_it_left() {
    let dir = Dir::new();
    // Ten thousand names: only the first 64 are looked at, and the words say so.
    let many = "network;".repeat(10_000);
    let path = dir.write("many.vsdx", &vsdx_with_list(&many));
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({ "path": path }));
    assert_eq!(open_ids(&mut s), ["network"]);
    let words: Vec<&str> = opened["file"]["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
    assert!(words.iter().any(|w| w.contains("only the first 64")), "the cap is told in words: {words:?}");
    assert_eq!(opened["file"]["warning_count"].as_u64(), Some(words.len() as u64), "{opened}");
    // Names that are not the id of a built-in stencil: a path, a stencil file's id, nothing. None is followed, and the file is told it was not.
    let path = dir.write("unknown.vsdx", &vsdx_with_list("/etc/passwd;C:\\Stencils\\Mine.vssx;file-1;nope"));
    let mut t = Session::isolated();
    let opened = run(&mut t, "file.open", json!({ "path": path }));
    assert_eq!(open_ids(&mut t), DEFAULTS, "names it cannot open: the stencils a new drawing has");
    assert_eq!(opened["stencils"], json!({ "open": DEFAULTS, "ignored": 4 }), "{opened}");
    let words: Vec<&str> = opened["file"]["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
    assert!(words.iter().any(|w| w.contains("never followed") && w.contains("in the file")), "{words:?}");
    assert!(t.document().is_some(), "the drawing is open all the same");
    // The same through a `.diacraft` file: saved from the drawing that opened, and opened again.
    let native = dir.path("many.diacraft");
    run(&mut s, "file.save_as", json!({ "path": native }));
    let mut u = Session::isolated();
    run(&mut u, "file.open", json!({ "path": native }));
    assert_eq!(open_ids(&mut u), ["network"]);
    check_session(&u).unwrap();
}

#[test]
fn data_of_a_later_version_is_not_read_for_stencils_and_a_save_says_it_did_not_record_them() {
    // The file's DiaCraft data is of a version this build does not read: it is kept as it is, no list is read from it, and the stencils opened later are told not to be recorded.
    let child = RawElement { name: "dc:stencils".into(), attrs: RawAttrs::from_pairs([("open", "network")]), children: Vec::new() };
    let data = RawElement {
        name: "dc:Data".into(),
        attrs: RawAttrs::from_pairs([("xmlns:dc".to_owned(), DIACRAFT_URN.to_owned()), ("dc:version".to_owned(), "99".to_owned())]),
        children: vec![RawNode::Element(child)],
    };
    let mut document = Document::new_blank();
    document.diacraft = Some(Arc::new(data));
    let options = WriteOptions { variant: Some(Variant { kind: Kind::Drawing, macro_enabled: false }), ..WriteOptions::default() };
    let bytes = write_with(&document, None, &options).unwrap().bytes;
    let dir = Dir::new();
    let path = dir.write("later.vsdx", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    assert_eq!(open_ids(&mut s), DEFAULTS, "a later build's list is not read");
    run(&mut s, "stencil.open", json!({ "id": "computers" }));
    let saved = run(&mut s, "file.save", json!({}));
    let words: Vec<&str> = saved["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
    assert!(words.iter().any(|w| w.contains("not recorded") && w.contains("version this build does not read")), "{words:?}");
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({ "path": path }));
    assert_eq!(open_ids(&mut t), DEFAULTS, "the file keeps the data it had, and no list was put in it");
}

/// The crop stencils are five, and **`openfarm-crops` is the id of no stencil: there is no alias**. A drawing that lists it, which only a
/// development build wrote, opens all the same, keeps its own masters, opens no crop stencil and says in words, with the other warnings of the open, that a name was not opened.
#[test]
fn a_drawing_that_lists_openfarm_crops_opens_with_a_notice_and_no_crop_stencil() {
    let mut with_defaults: Vec<&str> = DEFAULTS.to_vec();
    with_defaults.push("network");
    for (list, wanted) in [("openfarm-crops", &with_defaults[..]), ("network;openfarm-crops", &["network"][..])] {
        // A drawing that holds a master of its own, with the list put into its data as it is.
        let mut s = blank_session();
        run(&mut s, "shape.drop", json!({ "master": "network.router", "page": 1, "x": 3.0, "y": 4.0 }));
        let mut document = doc(&s).clone();
        assert!(document.set_diacraft_child(STENCILS_CHILD, Some(&[("open", list)])));
        let bytes = diacraft_native::write(&document, &State::default(), None, &NativeWriteOptions::default()).unwrap().bytes;
        let dir = Dir::new();
        let path = dir.write("old.diacraft", &bytes);

        let mut t = Session::isolated();
        let opened = run(&mut t, "file.open", json!({ "path": path }));
        let words: Vec<&str> = opened["file"]["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
        assert_eq!(opened["file"]["warning_count"], 1, "{list}: {opened}");
        assert!(words[0].starts_with("1 stencil name in the file was not opened"), "{list}: {words:?}");
        assert_eq!(opened["stencils"]["ignored"], 1, "{list}: {opened}");
        assert_eq!(open_ids(&mut t), wanted, "{list}: no crop stencil, and no alias");
        assert_eq!(doc(&t).masters.len(), doc(&s).masters.len(), "{list}: the drawing keeps its masters");
        assert!(t.execute("stencil.open", &json!({ "id": "openfarm-crops" })).is_err(), "{list}: no stencil of that id");
        check_session(&t).unwrap();
    }
}

/// **A garden saved and opened again has the stencils it started with**, Garden Planning, Vegetables and Flowers, and no warning. The stencils a drawing lists are opened after the drawing's
/// read has given its room back (`stencil_reopen.rs`), each in what the budget has left.
#[test]
fn a_saved_garden_reopens_with_the_stencils_of_its_template_and_no_warning() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "template": "raised_bed_garden" }));
        let wanted = open_ids(&mut s);
        assert_eq!(wanted, ["garden-planning", "crops-vegetables", "crops-flowers"], "{extension}");
        let path = dir.path(&format!("garden.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut t = Session::isolated();
        let opened = run(&mut t, "file.open", json!({ "path": path }));
        assert_eq!(opened["file"]["warning_count"], 0, "{extension}: {opened}");
        assert_eq!(open_ids(&mut t), wanted, "{extension}");
        check_session(&t).unwrap();
    }
}

/// A drawing saved with the stencils open at that moment keeps to them when it is opened again, even though its masters came from another stencil:
/// a person who dropped a Network master and closed that stencil does not see it open again after a save and a reopen.
#[test]
fn a_drawing_saved_with_the_default_stencils_keeps_them_closed_when_its_masters_came_from_network() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = blank_session();
        run(&mut s, "stencil.open", json!({ "id": "network" }));
        run(&mut s, "shape.drop", json!({ "master": "network.router", "page": 1, "x": 3.0, "y": 4.0 }));
        run(&mut s, "stencil.close", json!({ "id": "network" }));
        assert_eq!(open_ids(&mut s), DEFAULTS, "{extension}: the stencil that was closed is closed");
        let path = dir.path(&format!("closed-network.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut t = Session::isolated();
        let opened = run(&mut t, "file.open", json!({ "path": path }));
        assert_eq!(open_ids(&mut t), DEFAULTS, "{extension}: the drawing opens the stencils open at its save: {opened}");
        check_session(&t).unwrap();
    }
}

/// A drawing with a data graphic legend saved with the default stencils reads back as the model saved.
#[test]
fn a_legend_drawing_saved_with_the_default_stencils_reads_back_as_saved() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4, "y": 4 }));
    run(&mut s, "shapedata.define", json!({ "id": 1, "fields": [{ "label": "Progress", "name": "Progress", "type": "number", "value": "40" }] }));
    run(&mut s, "data_graphic.define", json!({ "name": "Sweep", "items": [{ "type": "data_bar", "field": "{Progress}" }] }));
    run(&mut s, "data_graphic.apply", json!({ "graphic": "Sweep", "ids": [1] }));
    run(&mut s, "data_graphic.legend", json!({ "direction": "horizontal" }));
    s.pin_clock(Some(crate::support::native_common::PINNED));
    let path = dir.path("legend.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut t = Session::isolated();
    t.pin_clock(Some(crate::support::native_common::PINNED));
    run(&mut t, "file.open", json!({ "path": path }));
    assert_eq!(doc(&s), doc(&t), "the model read back is the model saved");
    assert_eq!(open_ids(&mut t), DEFAULTS);
    check_session(&t).unwrap();
}
