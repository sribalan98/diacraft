use super::*;
use std::path::PathBuf;

/// The smallest flat drawing the reader takes: the root says it is a drawing, and the body holds a drawing with one page.
const SMALL_FLAT: &str = concat!(
    r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
    r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
    r#"<office:body><office:drawing><draw:page draw:name="p"/></office:drawing></office:body></office:document>"#
);

#[test]
fn wizard_host_installs_only_a_completed_diagram_from_the_builder() {
    use crate::{find_command, startup_wizard::Completion, stencil::Units};
    let spec = template::find("organization_chart_wizard").unwrap();
    let drop_shape = find_command("shape.drop").unwrap();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("page.rename", &json!({"id":1,"name":"Before"})).unwrap();
    let before = s.document().unwrap().clone();
    let revision = s.revision();
    let stencils = s.stencils().open_builtins().to_vec();
    // A key no master has: LDAP Objects holds a master named Unknown, and "unknown" would drop it.
    let refused = json!({"master":"no-such-master","page":1,"x":4,"y":8});
    assert!(start_builtin(&mut s, "file.new", spec, Units::Metric, Some(Completion::Input(drop_shape, &refused))).is_err());
    assert_eq!(s.document(), Some(&before));
    assert_eq!(s.revision(), revision);
    assert_eq!(s.stencils().open_builtins(), stencils);
    assert_eq!(s.history().unwrap().undo_len(), 1);
    // Exercise the builder boundary with a shipped operation that creates an editable
    // position. Only the template's own registered builder can be reached from JSON.
    let valid = json!({"master":"orgchart.executive","page":1,"x":4,"y":8});
    let (_, made) = start_builtin(&mut s, "file.new", spec, Units::Metric, Some(Completion::Input(drop_shape, &valid))).unwrap();
    assert!(made.unwrap()["id"].is_number());
    assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 1);
    assert_eq!(s.history().unwrap().undo_len(), 0);
    assert_eq!(s.stencils().open_builtins(), ["orgchart"]);
}

#[test]
fn a_refusal_for_memory_says_what_is_held_when_something_is_and_is_otherwise_as_it_always_was() {
    use diacraft_vsdx::{LimitKind, VsdxError};
    let memory = VsdxError::Limit { kind: LimitKind::Memory, max: 1_000 };
    let other = VsdxError::Limit { kind: LimitKind::Items, max: 1_000 };
    let nothing = crate::HeldMemory::default();
    let held = crate::HeldMemory { drawing: 700, stencils: 30, process: 900 };
    // Nothing held: the words of `refused`, to the letter, and the problem it always was, whatever the refusal is.
    for alone in [Alone::MayFit, Alone::TooBig] {
        assert_eq!(refused_beside(&memory, &nothing, alone, 0, None), refused(&memory, None), "{alone:?}");
        assert_eq!(problem_beside(&memory, &nothing, alone), OpenProblem::TooBig, "{alone:?}");
    }
    assert_eq!(refused_beside(&other, &held, Alone::MayFit, 0, None), refused(&other, None), "only a refusal for memory is told what is held");
    assert_eq!(problem_beside(&other, &held, Alone::MayFit), package_problem(&other));
    // Something held (by this session or by another in the process): there is not enough memory beside it, what is held and what to do, in the engine's own numbers.
    let text = refused_beside(&memory, &held, Alone::MayFit, 0, None);
    assert!(text.starts_with("not enough memory beside what is open (too_much_memory)"), "{text}");
    assert!(text.ends_with(&held.words()), "{text}");
    assert!(text.contains("hold 700 bytes, the open stencils 30 and the rest of the process 170 of the 2600000000 bytes"), "{text}");
    assert_eq!(problem_beside(&memory, &held, Alone::MayFit), OpenProblem::OutOfMemory);
    let elsewhere = crate::HeldMemory { drawing: 0, stencils: 0, process: 5 };
    assert_eq!(problem_beside(&memory, &elsewhere, Alone::MayFit), OpenProblem::OutOfMemory, "what another session holds is held");
    // A file that is too big for the whole budget alone is told as it is told alone, and is the problem it is alone: closing what is open does not help.
    assert_eq!(problem_beside(&memory, &held, Alone::TooBig), OpenProblem::TooBig);
    let alone_text = refused_beside(&memory, &held, Alone::TooBig, 0, None);
    assert_eq!(alone_text, refused(&memory, None));
    assert!(
        alone_text.starts_with("this file is too big to open safely (too_much_memory)") && !alone_text.contains("close a stencil"),
        "{alone_text}"
    );
    // A file that is being read holds the budget: wait for it, and the words are not about closing the drawing.
    let waiting = refused_beside(&memory, &held, Alone::MayFit, 1_234, None);
    assert!(waiting.starts_with("not enough memory beside what is open (too_much_memory)"), "{waiting}");
    assert!(waiting.contains("another file is being read, and holds 1234 of the 2600000000 bytes"), "{waiting}");
    assert!(waiting.ends_with("wait for it to finish, and open this file again") && !waiting.contains("close a stencil"), "{waiting}");
    assert_eq!(problem_beside(&memory, &held, Alone::MayFit), OpenProblem::OutOfMemory);
}

/// The 64-character limit of [`crate::error::shown`] stays for the text around a refusal that is not the legacy one, while the legacy sentence is whole.
#[test]
fn a_clients_text_in_a_refusal_is_still_cut_at_64_characters() {
    let e = diacraft_vsdx::VsdxError::NoDrawingParts(
        "the document part, the pages index and the masters index are all missing, and no part of this package is one DiaCraft reads",
    );
    let words = refused(&e, None);
    assert_eq!(words.chars().count(), 65, "{words}");
    assert!(words.ends_with('…'), "{words}");
    assert!(!older_binary_words(Some("vsd")).contains('…'));
    assert!(older_binary_words(Some("vsd")).chars().count() > 64);
}

/// The report of a read that was refused: the file and the package it inflated, how far it got (bytes of XML taken in and of pictures kept), and the most it had charged.
fn refused_report(file: u64, package: u64, xml: u64, media: u64, peak: u64) -> ReadReport {
    let stats = diacraft_vsdx::Stats {
        file_bytes: file,
        uncompressed_bytes: package,
        xml_bytes: xml,
        media_bytes: media,
        memory_peak: peak,
        ..Default::default()
    };
    ReadReport { stats, ..Default::default() }
}

#[test]
fn a_refused_read_is_judged_too_big_alone_when_its_xml_scaled_to_the_whole_xml_of_the_package_passes_the_budget_clearly_and_otherwise_the_doubt_is_for_the_file()
 {
    const BUDGET: u64 = diacraft_vsdx::MAX_MEMORY;
    // The file and the package inflated are what a read holds before it builds anything: the whole budget or more is too big, whatever else is said.
    assert_eq!(judged_alone(&refused_report(1, BUDGET - 1, 0, 0, 0), None), Alone::TooBig);
    assert_eq!(judged_alone(&refused_report(u64::MAX, 5, 0, 0, 0), Some(1)), Alone::TooBig);
    // The XML of the package not known, or none: nothing is scaled, and the doubt is for the file.
    assert_eq!(judged_alone(&refused_report(1, BUDGET - 2, 5, 0, BUDGET), None), Alone::MayFit);
    assert_eq!(judged_alone(&refused_report(1, 100, 100, 0, BUDGET), Some(0)), Alone::MayFit);
    assert_eq!(judged_alone(&refused_report(1, BUDGET - 2, 0, 0, 0), Some(10)), Alone::MayFit, "a read that took nothing in says nothing");
    assert_eq!(judged_alone(&ReadReport::default(), Some(10)), Alone::MayFit, "and one that never began says nothing");
    // Less than an eighth of the XML in is too little to scale from: 100 MB of 800 MB is the eighth.
    let xml = 800_000_000;
    assert_eq!(judged_alone(&refused_report(0, xml, 99_999_999, 0, 2_000_000_000), Some(xml)), Alone::MayFit);
    assert_eq!(
        judged_alone(&refused_report(0, xml, 100_000_000, 0, 2_000_000_000), Some(xml)),
        Alone::TooBig,
        "an eighth in and 2 GB charged: eight times that is more than the budget"
    );
    // Scaled at the same rate to the end of the XML, with the file and the package beside it: a half in and 1.4 GB charged is 2.8 GB, and 1.2 GB is 2.4 GB.
    assert_eq!(judged_alone(&refused_report(2_000_000, 100_000_000, 50_000_000, 0, 1_400_000_000), Some(100_000_000)), Alone::TooBig);
    assert_eq!(judged_alone(&refused_report(2_000_000, 100_000_000, 50_000_000, 0, 1_200_000_000), Some(100_000_000)), Alone::MayFit);
    // **Pictures are not XML**: a package of 100 MB of XML and 100 MB of pictures, refused 60 MB of XML in and with no picture kept, is 1.0 GB charged for
    // 60 MB of XML. Scaled against the whole package it was told too big (3.3 GB); against the XML it is 1.67 GB, and the file opens alone.
    assert_eq!(judged_alone(&refused_report(100_000_000, 200_000_000, 60_000_000, 0, 1_000_000_000), Some(100_000_000)), Alone::MayFit);
    // The pictures that were kept are added once, and not scaled: 50 MB of them in 1.25 GB charged is 1.2 GB for the XML, which is 2.4 GB for all of it, and the pictures are 50 MB.
    assert_eq!(
        judged_alone(&refused_report(0, 150_000_000, 50_000_000, 50_000_000, 1_250_000_000), Some(100_000_000)),
        Alone::MayFit,
        "2.6 GB, which is the budget"
    );
    assert_eq!(judged_alone(&refused_report(0, 150_000_000, 50_000_000, 50_000_000, 1_450_000_000), Some(100_000_000)), Alone::TooBig, "3.0 GB");
    // **The pictures kept are in the figure**: 500 MB of them in 2.0 GB charged is 1.5 GB for the XML, which is all of it (it is all in), and the
    // package of 700 MB and the 500 MB of pictures beside it are 2.7 GB, past the budget and the margin; without the pictures it is 2.2 GB, and the file would not be told too big.
    assert_eq!(judged_alone(&refused_report(0, 700_000_000, 100_000_000, 500_000_000, 2_000_000_000), Some(100_000_000)), Alone::TooBig);
    // And they are added once: the same pictures with the XML at 1.0 GB are 2.2 GB (700 MB, 1.0 GB and 500 MB), which fits.
    assert_eq!(judged_alone(&refused_report(0, 700_000_000, 100_000_000, 500_000_000, 1_500_000_000), Some(100_000_000)), Alone::MayFit);
    // More XML taken in than the package has is all of it, and not more: the figure is the charge and the package.
    assert_eq!(judged_alone(&refused_report(0, 100_000_000, 900_000_000, 0, 2_600_000_000), Some(100_000_000)), Alone::TooBig);
    // A file is told too big only when it is clearly past the budget: not at it, not within a thirty-second of it.
    let at = |peak: u64| judged_alone(&refused_report(0, 100_000_000, 100_000_000, 0, peak), Some(100_000_000));
    assert_eq!(at(BUDGET - 100_000_000), Alone::MayFit, "exactly the budget");
    assert_eq!(at(BUDGET - 100_000_000 + BUDGET / 32), Alone::MayFit, "a thirty-second past it");
    assert_eq!(at(BUDGET - 100_000_000 + BUDGET / 32 + BUDGET / 20), Alone::TooBig, "clearly past it");
    // Nothing wraps, and nothing divides by nothing.
    assert_eq!(judged_alone(&refused_report(0, u64::MAX / 2, u64::MAX, u64::MAX, u64::MAX), Some(u64::MAX)), Alone::TooBig);
    assert_eq!(judged_alone(&refused_report(0, 0, 0, 0, u64::MAX), Some(1)), Alone::MayFit);
    assert_eq!(judged_alone(&refused_report(0, 5, 5, u64::MAX, u64::MAX), Some(u64::MAX)), Alone::MayFit);
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "the noise's random byte is the top eight bits of the seeded xorshift")]
fn the_xml_of_a_package_is_the_inflated_bytes_of_its_xml_and_relationships_parts_and_no_picture_is_in_it() {
    use diacraft_testkit::package::{PageSpec, Pkg, VsdxBuilder, typical_shape};
    let package = |picture: usize| {
        let page = PageSpec::new(1, "P").shapes(&(0..30).map(typical_shape).collect::<String>()).rel(
            "rId1",
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            "../media/image1.png",
        );
        // Bytes that do not compress, so that the file is as big as the picture.
        let mut seed = 0x2545_F491_4F6C_DD1D_u64;
        let noise: Vec<u8> = (0..picture)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                (seed >> 24) as u8
            })
            .collect();
        VsdxBuilder::new().page(page).with(Pkg::new().part("/visio/media/image1.png", "image/png", noise)).build()
    };
    let (small, big) = (package(10), package(500_000));
    let (xml_small, xml_big) = (xml_part_bytes(&small).expect("a package"), xml_part_bytes(&big).expect("a package"));
    assert_eq!(xml_small, xml_big, "a picture of 500,000 bytes instead of 10 changes none of the XML");
    assert!(xml_small > 30 * 100, "the 30 shapes of the page are in it: {xml_small}");
    assert!(big.len() > 400_000 && xml_big < 400_000, "and the pictures are not: {} bytes in all, {xml_big} of XML", big.len());
    assert_eq!(xml_part_bytes(&[7u8; 100]), None, "bytes that are no archive have no figure");
}

/// A session that has opened `SMALL_FLAT` as a file of its own in a scratch folder: the session, the file's path and the folder.
fn flat_session(name: &str) -> (Session, PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("diacraft-engine-cmdfile-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("plan.fodg");
    std::fs::write(&file, SMALL_FLAT).unwrap();
    let mut s = Session::new();
    s.execute("file.open", &json!({ "path": file.to_str().unwrap() })).unwrap();
    (s, file, dir)
}

/// Open a copy: `file.open` with `as_copy` reads the file into a new drawing that has no file, is clean and has nothing to undo; the file is only read, and a plain Save
/// has nowhere to write. A value that is no flag is refused before anything is read.
#[test]
fn open_as_copy_makes_a_new_drawing_with_no_file() {
    let dir = std::env::temp_dir().join(format!("diacraft-engine-cmdfile-{}-as-copy", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("plan.fodg");
    std::fs::write(&file, SMALL_FLAT).unwrap();
    let mut s = Session::new();
    let opened = s.execute("file.open", &json!({ "path": file.to_str().unwrap(), "as_copy": true })).unwrap();
    assert_eq!(opened["file"]["as_copy"], true, "{opened}");
    assert_eq!(opened["pages"].as_array().map(Vec::len), Some(1), "{opened}");
    assert_eq!(opened["history"]["undo"], 0);
    assert!(s.document().is_some());
    assert!(s.path().is_none() && s.source().is_none(), "the copy has no file");
    assert!(!s.is_dirty(), "and is clean");
    assert!(s.execute("file.save", &json!({})).is_err(), "Save has nowhere to write");
    assert_eq!(std::fs::read(&file).unwrap(), SMALL_FLAT.as_bytes(), "the file is as it was");
    let plain = s.execute("file.open", &json!({ "path": file.to_str().unwrap() })).unwrap();
    assert!(plain["file"].get("as_copy").is_none(), "{plain}");
    assert_eq!(s.path(), Some(file.as_path()), "a plain open has the file");
    let refused = s.execute("file.open", &json!({ "path": file.to_str().unwrap(), "as_copy": "yes" })).unwrap_err().to_string();
    assert!(refused.contains("as_copy"), "{refused}");
    assert_eq!(s.path(), Some(file.as_path()), "a refusal changes nothing");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `save_to` of a Save As of a flat drawing writes it as the name says, from the model (a `.diacraft` file, an `.odg` package, a VSDX type), and the flat
/// file is left as it is; a `.fodg` is no Save As target, for a flat drawing as for any other, and writes nothing. Save, the file's own, writes the flat file.
#[test]
fn save_to_writes_a_save_as_of_a_flat_drawing_by_the_name_and_refuses_fodg() {
    let (mut s, file, dir) = flat_session("save-to");
    for target in ["other.fodg", "plan.fodg", "OTHER.FODG"] {
        match save_to(&mut s, "file.save_as", &dir.join(target), true, false, Options::default()) {
            Err(crate::EngineError::BadParams { cmd, msg }) => {
                assert_eq!((cmd.as_str(), msg.as_str()), ("file.save_as", crate::odgfile::FODG_NOT_OFFERED), "{target}");
            }
            other => panic!("{target}: {other:?}"),
        }
    }
    assert_eq!(std::fs::read(&file).unwrap(), SMALL_FLAT.as_bytes(), "the file is as it was");
    assert!(!dir.join("other.fodg").exists());
    for (target, variant) in [("other.odg", "odg"), ("other.diacraft", "diacraft"), ("other.vsdx", "vsdx")] {
        let (mut s, file, dir) = flat_session(target);
        let saved = save_to(&mut s, "file.save_as", &dir.join(target), true, false, Options::default()).unwrap_or_else(|e| panic!("{target}: {e}"));
        assert_eq!(saved["variant"], variant, "{target}: {saved}");
        assert_eq!(std::fs::read(&file).unwrap(), SMALL_FLAT.as_bytes(), "{target}: the flat file is as it was");
        assert!(dir.join(target).exists(), "{target}");
        assert!(!s.source().is_some_and(OpenFile::is_flat), "{target}: the drawing stands on the file it was saved as");
        let _ = std::fs::remove_dir_all(&dir);
    }
    // The file's own save is not a Save As: an unedited flat drawing writes its own bytes.
    let saved = save_to(&mut s, "file.save", &file, false, false, Options::default()).unwrap();
    assert_eq!((saved["form"].clone(), saved["edited"].clone()), (json!("flat"), json!(false)));
    assert_eq!(std::fs::read(&file).unwrap(), SMALL_FLAT.as_bytes());
    let _ = std::fs::remove_dir_all(&dir);
}

/// `file.save_as` is enabled wherever a document is open, a flat drawing included: its `enabled` is `has_document`, which says "no document open" for none.
#[test]
fn save_as_is_enabled_for_a_flat_drawing_and_says_no_document_open_for_none() {
    let mut s = Session::new();
    assert_eq!(has_document(&s), Err("no document open".to_owned()));
    let (flat, _, dir) = flat_session("can");
    assert_eq!(has_document(&flat), Ok(()));
    s.execute("file.new", &json!({})).unwrap();
    assert_eq!(has_document(&s), Ok(()));
    let listed = flat.commands().into_iter().find(|c| c.id == "file.save_as").expect("the command");
    assert!(listed.enabled && listed.disabled_reason.is_none(), "{listed:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A [`Loaded`] file drops its bytes before its room on every way out, whole or with a part of it moved, so that a read that waits for the room never
/// loads its file beside the bytes of the one before; and a function drops its later parameters first, so a reader that took the bytes and the room
/// as two parameters, the room last, would give the room back first. This pins the rules of the language the order rests on;
/// `every_way_a_file_is_read_gives_its_room_back_only_once_the_file_is_out_of_memory` holds every way a file is read to it.
#[test]
fn fields_drop_in_the_order_they_are_declared_whole_or_in_part_and_parameters_drop_the_last_first() {
    use std::cell::RefCell;
    struct Probe<'a>(&'static str, &'a RefCell<Vec<&'static str>>);
    impl Drop for Probe<'_> {
        fn drop(&mut self) {
            self.1.borrow_mut().push(self.0);
        }
    }
    // The shape of `Loaded`: bytes, stamp, room.
    struct Shape<'a> {
        bytes: Probe<'a>,
        _stamp: u8,
        room: Probe<'a>,
    }
    let order = RefCell::new(Vec::new());
    let shape = || Shape { bytes: Probe("bytes", &order), _stamp: 0, room: Probe("room", &order) };
    drop(shape());
    assert_eq!(order.take(), ["bytes", "room"], "whole");
    // On an early return by `?`, with the struct in a parameter.
    let refused = |loaded: Shape<'_>| -> std::result::Result<(), ()> {
        let _bytes = &loaded.bytes;
        Err(())?;
        drop(loaded.room);
        Ok(())
    };
    assert!(refused(shape()).is_err());
    assert_eq!(order.take(), ["bytes", "room"], "on an early return");
    // With the bytes moved out (into a drawing) and the room kept to the end.
    {
        let loaded = shape();
        let kept = loaded.bytes;
        drop(kept);
        order.borrow_mut().push("installed");
    }
    assert_eq!(order.take(), ["bytes", "installed", "room"], "the part that is left is dropped at the end");
    // Two parameters: the later one is dropped first. The room was the last.
    fn split(_bytes: Probe<'_>, _room: Probe<'_>) {}
    split(Probe("bytes", &order), Probe("room", &order));
    assert_eq!(order.take(), ["room", "bytes"], "the order the readers had");
}

fn vsdx(ext: &str) -> Variant {
    Variant::from_extension(ext).unwrap()
}

/// The table, row by row: what a save does for each working file and each name.
#[test]
fn the_save_path_table() {
    use FileFormat::{Diacraft, Odg, Vsdx};
    let own = |kind| Target::Diacraft(kind);
    // A `.diacraft` drawing is saved as `.diacraft` of any kind, as a VSDX type by the model writer, and as an `.odg` or `.otg` by the `.odg` model writer
    // with no refusal.
    let (drawing, template) = (diacraft_odg::Variant::Drawing, diacraft_odg::Variant::Template);
    for kind in NativeKind::ALL {
        assert_eq!(save_path(Some(Diacraft), false, own(kind)), SavePath::Native(kind));
        assert_eq!(save_path(Some(Diacraft), true, own(kind)), SavePath::Native(kind), "a stencil as any kind");
    }
    for ext in ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"] {
        assert_eq!(save_path(Some(Diacraft), false, Target::Vsdx(vsdx(ext))), SavePath::VsdxModel, "{ext}");
    }
    assert_eq!(save_path(Some(Diacraft), false, Target::Odg(drawing)), SavePath::OdgModel(drawing));
    assert_eq!(save_path(Some(Diacraft), false, Target::Odg(template)), SavePath::OdgModel(template));
    // A VSDX drawing: a VSDX type is the splice writer as before, `.diacraft` the package, and an `.odg` or `.otg` is written from the model by the `.odg` model writer, with what the
    // `.odg` cannot say riding in its carrier (a save across).
    assert_eq!(save_path(Some(Vsdx), false, Target::Vsdx(vsdx("vstx"))), SavePath::VsdxSplice(vsdx("vstx")));
    assert_eq!(save_path(Some(Vsdx), false, own(NativeKind::Template)), SavePath::Native(NativeKind::Template));
    for variant in [drawing, template] {
        assert_eq!(save_path(Some(Vsdx), false, Target::Odg(variant)), SavePath::OdgModel(variant));
    }
    // An `.odg`: its own type is the splice writer, `.diacraft` is the package (the model holds what the `.odg` holds), and a VSDX type is written from the model by the VSDX model writer
    // (a save across).
    assert_eq!(save_path(Some(Odg), false, Target::Odg(drawing)), SavePath::OdgSplice(drawing));
    assert_eq!(save_path(Some(Odg), false, Target::Odg(template)), SavePath::OdgSplice(template), "the kind a Save As names");
    assert_eq!(save_path(Some(Odg), false, own(NativeKind::Drawing)), SavePath::Native(NativeKind::Drawing));
    for ext in ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"] {
        assert_eq!(save_path(Some(Odg), false, Target::Vsdx(vsdx(ext))), SavePath::VsdxModel, "an .odg as {ext}");
    }
    // A new drawing (and one made from a template) keeps its model and no file's bytes (NP10): it is `.diacraft` in its own right, a VSDX type is written from the model
    // by the model writer (there is no file to splice into, as for a `.diacraft` drawing), and so is an `.odg` or `.otg`.
    for ext in ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"] {
        assert_eq!(save_path(None, false, Target::Vsdx(vsdx(ext))), SavePath::VsdxModel, "a new drawing as {ext}");
    }
    for kind in NativeKind::ALL {
        assert_eq!(save_path(None, false, own(kind)), SavePath::Native(kind));
    }
    assert_eq!(save_path(None, false, Target::Odg(drawing)), SavePath::OdgModel(drawing));
    assert_eq!(save_path(None, false, Target::Odg(template)), SavePath::OdgModel(template));
    // A stencil is no OpenDocument file, whatever it was.
    for working in [Some(Diacraft), Some(Vsdx), Some(Odg), None] {
        for variant in [drawing, template] {
            assert_eq!(save_path(working, true, Target::Odg(variant)), SavePath::Refused(Why::StencilToOdg), "{working:?}");
        }
    }
    // A name that is no type is refused, for each working file.
    for working in [Some(Diacraft), Some(Vsdx), Some(Odg), Some(FileFormat::Drawio), None] {
        assert_eq!(save_path(working, false, Target::Other), SavePath::Refused(Why::NoType(working)), "{working:?}");
    }
}

/// **`.drawio` in the table**: written from the model for every working file, and refused for a stencil. A drawing that stands on one is written as any new drawing is: the
/// other formats from the model, with no file to splice into, and `.diacraft` as its package.
#[test]
fn the_save_path_table_has_drawio_as_a_target_and_as_a_working_file() {
    use FileFormat::{Diacraft, Odg, Vsdx};
    let own = |kind| Target::Diacraft(kind);
    let (drawing, template) = (diacraft_odg::Variant::Drawing, diacraft_odg::Variant::Template);
    for working in [Some(Diacraft), Some(Vsdx), Some(Odg), Some(FileFormat::Drawio), None] {
        assert_eq!(save_path(working, false, Target::Drawio), SavePath::DrawioModel, "{working:?}");
        assert_eq!(save_path(working, true, Target::Drawio), SavePath::Refused(Why::StencilToDrawio), "{working:?}");
    }
    for ext in ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"] {
        assert_eq!(save_path(Some(FileFormat::Drawio), false, Target::Vsdx(vsdx(ext))), SavePath::VsdxModel, "a .drawio drawing as {ext}");
    }
    for variant in [drawing, template] {
        assert_eq!(save_path(Some(FileFormat::Drawio), false, Target::Odg(variant)), SavePath::OdgModel(variant));
    }
    for kind in NativeKind::ALL {
        assert_eq!(save_path(Some(FileFormat::Drawio), false, own(kind)), SavePath::Native(kind));
    }
}

/// A drawing whose own file is a draw.io file is not saved by `file.save` into a name of another format; the words name the way out, and nothing is written.
#[test]
fn save_of_a_drawio_drawing_whose_name_is_another_formats_is_refused_with_the_way_out() {
    let dir = std::env::temp_dir().join(format!("diacraft-engine-cmdfile-{}-drawio-name", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["a.odg", "a.diacraft", "a.vsdx", "a.txt"] {
        let path = dir.join(name);
        let mut s = Session::new();
        let file =
            OpenFile::new(&path, Vec::new()).with_drawio(crate::file::DrawioState { compressed: false, image: None }).with_extension(Some("drawio"));
        s.replace_document_from("file.open", diacraft_doc::Document::new_blank(), file).unwrap();
        match s.execute("file.save", &json!({})) {
            Err(crate::EngineError::Failed { msg, .. }) => {
                assert_eq!(msg, "the drawing's file name must end in .drawio or .dio: use file.save_as to give it one", "{name}")
            }
            other => panic!("{name}: {other:?}"),
        }
        assert!(!path.exists(), "{name}: nothing is written");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_name_says_the_type_it_is_in_any_case() {
    assert_eq!(Target::of(Some("diacraft")), Target::Diacraft(NativeKind::Drawing));
    assert_eq!(Target::of(Some("DiaCraft-Stencil")), Target::Diacraft(NativeKind::Stencil));
    assert_eq!(Target::of(Some("diacraft-template")), Target::Diacraft(NativeKind::Template));
    assert_eq!(Target::of(Some("ODG")), Target::Odg(diacraft_odg::Variant::Drawing));
    assert_eq!(Target::of(Some("Otg")), Target::Odg(diacraft_odg::Variant::Template));
    assert_eq!(Target::of(Some("VSSM")), Target::Vsdx(vsdx("vssm")));
    // The engine's own list of OpenDocument types is the two this names, drawing first.
    let listed: Vec<Target> = crate::odgfile::SAVE_TYPES.iter().map(|extension| Target::of(Some(extension))).collect();
    assert_eq!(listed, [Target::Odg(diacraft_odg::Variant::Drawing), Target::Odg(diacraft_odg::Variant::Template)]);
    for (extension, variant) in crate::odgfile::SAVE_TYPES.iter().zip([diacraft_odg::Variant::Drawing, diacraft_odg::Variant::Template]) {
        assert_eq!(*extension, variant.extension());
    }
    for other in [None, Some(""), Some("txt"), Some("fodg"), Some("fotg"), Some("odt"), Some("diacraft-x"), Some("vsdx ")] {
        assert_eq!(Target::of(other), Target::Other, "{other:?}");
    }
}

/// Every refusal has words, in the two forms, and the words are the ones the save across formats has always had where it had them: Save As says the name is wrong and Save
/// says to use Save As, and **each says `.diacraft` where it is a way out**.
#[test]
fn every_refusal_has_words_that_name_the_way_out() {
    use FileFormat::{Diacraft, Drawio, Excalidraw, Odg, Vsdx};
    let whys = [
        Why::StencilToOdg,
        Why::StencilToDrawio,
        Why::StencilToExcalidraw,
        Why::NoType(None),
        Why::NoType(Some(Diacraft)),
        Why::NoType(Some(Vsdx)),
        Why::NoType(Some(Odg)),
        Why::NoType(Some(Drawio)),
        Why::NoType(Some(Excalidraw)),
    ];
    assert_eq!(save_words(Why::StencilToDrawio), ("a stencil is not saved as a draw.io diagram".to_owned(), None));
    assert!(
        save_words(Why::NoType(None)).0.ends_with(".odg, .otg, .drawio, .drawio.svg, .drawio.png or .excalidraw"),
        "{}",
        save_words(Why::NoType(None)).0
    );
    assert_eq!(
        save_words(Why::NoType(Some(Drawio))).1.as_deref(),
        Some("the drawing's file name must end in .drawio or .dio: use file.save_as to give it one")
    );
    for why in whys {
        let (as_param, as_failure) = save_words(why);
        assert!(!as_param.is_empty() && as_param.len() < 400, "{why:?}: {as_param}");
        assert!(as_failure.as_ref().is_none_or(|w| !w.is_empty() && w.len() < 400), "{why:?}");
        assert!(
            matches!(refused_save("file.save_as", why, true), crate::EngineError::BadParams { .. }),
            "{why:?}: Save As says the parameter is wrong"
        );
        assert!(matches!(refused_save("file.save", why, false), crate::EngineError::Failed { .. }), "{why:?}: Save is a failure");
    }
    // The ways out named in words.
    // A name that is no type says every type there is, the VSDX ones and `.odg` among them (the saves across are written).
    assert!(save_words(Why::NoType(Some(Odg))).0.contains(".diacraft") && save_words(Why::NoType(Some(Odg))).0.contains(".vsdx"));
    assert!(save_words(Why::NoType(Some(Vsdx))).0.contains(".diacraft") && save_words(Why::NoType(Some(Vsdx))).0.contains(".odg"));
    assert!(save_words(Why::StencilToOdg).0.contains("OpenDocument has no stencil format"));
    // `file.save` of an `.odg` named like another type, as it was.
    assert_eq!(
        save_words(Why::NoType(Some(Odg))).1.as_deref(),
        Some("this drawing's file name must end in .odg or .otg: use file.save_as to give it one")
    );
    assert_eq!(
        save_words(Why::NoType(Some(Vsdx))).1.as_deref(),
        Some("the drawing's file name must end in .vsdx, .vsdm, .vssx, .vssm, .vstx or .vstm: use file.save_as to give it one")
    );
}

fn reader(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("reader {i}")).collect()
}

/// An open lists at most [`WARNINGS_SHOWN`] warnings (the docs say "first 20"), **the notes the command makes itself in front of and behind the reader's, never cut**,
/// and the reader's fill the room that is left.
#[test]
fn an_open_lists_at_most_twenty_warnings_and_never_cuts_a_note_of_its_own() {
    let (first, last) = (Some("first note".to_owned()), Some("last note".to_owned()));
    for n in [0, 1, 17, 18, 19, 20, 21, 40, 1000] {
        let words = reader(n);
        let none = listed_warnings(None, &words, None);
        assert_eq!(none.len(), n.min(20), "no note, {n} of the reader's");
        assert_eq!(none, words.iter().take(20).cloned().collect::<Vec<_>>(), "the reader's, in order, as before");
        let one = listed_warnings(first.clone(), &words, None);
        assert_eq!(one.len(), (n + 1).min(20), "a first note, {n}");
        assert_eq!(one.first().map(String::as_str), Some("first note"), "{n}");
        assert_eq!(&one[1..], &words[..one.len() - 1], "the reader's follow the note: {n}");
        let end = listed_warnings(None, &words, last.clone());
        assert_eq!(end.len(), (n + 1).min(20), "a last note, {n}");
        assert_eq!(end.last().map(String::as_str), Some("last note"), "{n}");
        assert_eq!(&end[..end.len() - 1], &words[..end.len() - 1], "{n}");
        let both = listed_warnings(first.clone(), &words, last.clone());
        assert_eq!(both.len(), (n + 2).min(20), "both notes, {n}");
        assert_eq!((both.first().map(String::as_str), both.last().map(String::as_str)), (Some("first note"), Some("last note")), "{n}");
        assert_eq!(&both[1..both.len() - 1], &words[..both.len() - 2], "{n}");
    }
}

/// A copy of a stencil file is a stencil with no file: it is told as one and is refused where a stencil is refused, as the stencil it was read from is.
#[test]
fn a_stencil_opened_as_a_copy_is_still_a_stencil() {
    let dir = std::env::temp_dir().join(format!("diacraft-engine-cmdfile-{}-stencil-copy", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (file, drawing) = (dir.join("mine.vssx"), dir.join("copy.odg"));
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("file.save_as", &json!({ "path": file.to_str().unwrap() })).unwrap();
    for as_copy in [false, true] {
        s.execute("file.open", &json!({ "path": file.to_str().unwrap(), "as_copy": as_copy })).unwrap();
        assert!(s.is_stencil(), "opened with as_copy {as_copy}");
        let saved = s.execute("file.save_as", &json!({ "path": drawing.to_str().unwrap() }));
        assert!(saved.is_err(), "a stencil is no OpenDocument drawing, as_copy {as_copy}: {saved:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A copy of a `.diacraft` file holds the file's ledger of shape `ID`s: an `ID` that was a shape's before the file was saved is not given again in the copy.
#[test]
fn a_copy_of_a_drawing_does_not_give_an_id_that_the_file_has_given() {
    let dir = std::env::temp_dir().join(format!("diacraft-engine-cmdfile-{}-ledger-copy", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("mine.diacraft");
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    for x in [2, 4] {
        s.execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": x, "y": 3 })).unwrap();
    }
    s.execute("shape.delete", &json!({ "ids": [2] })).unwrap();
    s.execute("file.save_as", &json!({ "path": file.to_str().unwrap() })).unwrap();
    for as_copy in [false, true] {
        s.execute("file.open", &json!({ "path": file.to_str().unwrap(), "as_copy": as_copy })).unwrap();
        let dropped = s.execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": 6, "y": 3 })).unwrap();
        assert_eq!(dropped["id"], 3, "opened with as_copy {as_copy}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
