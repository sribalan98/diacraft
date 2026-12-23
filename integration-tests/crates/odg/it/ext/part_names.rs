//! A part that a name says is a macro project is one whatever the name's case or folder, on the way into an `.odg` and on the way out of one: the choice to leave the project out leaves it out, and the role
//! an entry of an `.odg` is given is the role its name says. A part a name says is a file of an object is one the note names.

use std::sync::Arc;

use diacraft_doc::{Document, Format, Part, PartRole, RawAttrs};
use diacraft_odg::{Limits, SaveNote, WriteOptions, read, write_with};

use crate::support::build::{DRAWING, files, package};
use crate::write::model::document::model_write::blank;

/// Names a macro project's part has, in the spellings a package may give them: as they are, in capitals and in mixed case, with a leading slash and in a folder.
const MACRO_NAMES: [&str; 18] = [
    "vbaProject.bin",
    "VBAPROJECT.BIN",
    "VbaProject.Bin",
    "/vbaProject.bin",
    "/visio/vbaProject.bin",
    "Object 1/vbaData.xml",
    "visio/VBADATA.XML",
    "vbaProjectSignature.bin",
    "Basic/Standard/m.xml",
    "BASIC/X",
    "bAsIc/y",
    "/Basic/z",
    "Scripts/python/x.py",
    "SCRIPTS/y",
    "/scripts/a",
    "META-INF/macrosignatures.xml",
    "meta-inf/MacroSignatures.xml",
    "/META-INF/macrosignatures.xml",
];

/// Names that only look like one.
const ORDINARY_NAMES: [&str; 10] = [
    "vbaProjects.png",
    "vbaProject.bin.txt",
    "basics/x.xml",
    "xBasic/x",
    "sub/Basic/x",
    "ScriptsX/y",
    "META-INF/documentsignatures.xml",
    "sub/META-INF/macrosignatures.xml",
    "Object 1/content.xml",
    "Pictures/a.png",
];

/// A drawing that holds one part of a newer `.diacraft`, called `name`, with no role.
fn model_with(format: Format, name: &str) -> Document {
    let mut doc = blank(1);
    doc.parts.push(Arc::new(Part {
        format,
        name: Arc::from(name),
        media_type: Arc::from("application/octet-stream"),
        role: PartRole::Other,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"never run"[..]),
    }));
    doc
}

/// How many parts of a macro project the save left out, by its note.
fn left_out(doc: &Document) -> usize {
    let written = write_with(doc, None, &WriteOptions { drop_macros: true, ..WriteOptions::default() }).unwrap_or_else(|e| panic!("{e}"));
    let note = written.notes.iter().find_map(|note| match note {
        SaveNote::MacroProjectLeftOut { parts } => Some(*parts),
        _ => None,
    });
    note.unwrap_or(0)
}

#[test]
fn a_part_a_name_says_is_a_macro_project_is_left_out_when_the_choice_is_to() {
    for name in MACRO_NAMES {
        assert_eq!(left_out(&model_with(Format::Native, name)), 1, "{name}");
    }
    // A part of a VSDX package is named with a slash.
    for name in ["/META-INF/macrosignatures.xml", "/visio/vbaProject.bin", "/Basic/Standard/m.xml"] {
        assert_eq!(left_out(&model_with(Format::Vsdx, name)), 1, "{name}");
    }
}

#[test]
fn a_name_that_only_looks_like_a_macro_part_is_an_ordinary_part() {
    for name in ORDINARY_NAMES {
        assert_eq!(left_out(&model_with(Format::Native, name)), 0, "{name}");
    }
}

#[test]
fn an_entry_of_a_package_is_given_the_role_its_name_says_in_any_case() {
    let mut entries = files("");
    for name in ["basic/Standard/m.xml", "SCRIPTS/python/x.py", "meta-inf/MacroSignatures.xml", "basics/x.xml"] {
        entries.push((name.to_owned(), b"<x/>".to_vec()));
    }
    let (doc, report) = read(&package(DRAWING, entries), &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    let role = |name: &str| doc.parts.iter().find(|p| &*p.name == name).map(|p| p.role);
    assert_eq!(role("basic/Standard/m.xml"), Some(PartRole::MacroProject));
    assert_eq!(role("SCRIPTS/python/x.py"), Some(PartRole::MacroProject));
    assert_eq!(role("meta-inf/MacroSignatures.xml"), Some(PartRole::MacroSignature));
    assert_eq!(role("basics/x.xml"), Some(PartRole::Other));
    assert!(report.macros, "code under `basic/` is code under `Basic/`");
}

#[test]
fn a_part_of_a_vsdx_package_under_a_folder_of_objects_is_said_to_be_an_object() {
    for name in ["/visio/activeX/activeX1.xml", "/VISIO/Embeddings/oleObject1.bin"] {
        let written = write_with(&model_with(Format::Vsdx, name), None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
        let said = written.notes.iter().any(|n| matches!(n, SaveNote::Carried { objects: true, classes, .. } if !classes.contains(&"package parts")));
        assert!(said, "{name}: {:?}", written.notes);
    }
}
