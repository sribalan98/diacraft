//! A part of an `.odg` or of a newer `.diacraft` is a macro project by its name, in any spelling, and by no other rule than the one the whole program has: a VSDX type that allows no macros takes none, whether
//! the part is written into a file or read back from one.

use std::sync::Arc;

use diacraft_doc::{Document, Format, Part, PartRole, RawAttrs};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape};
use diacraft_vsdx::{Kind, Variant, WriteError, WriteOptions, write_with};

use crate::carry::carry::as_macro_free;
use crate::read_ok;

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

fn options(macros: bool) -> WriteOptions {
    WriteOptions { variant: macros.then_some(Variant { kind: Kind::Drawing, macro_enabled: true }), ..WriteOptions::default() }
}

/// A drawing of one rectangle that holds one part of an `.odg`, called `name`, with no role.
fn model_with(name: &str) -> Document {
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shape(1, &cell("PinX", "2")))).build();
    let (mut doc, _) = read_ok(&bytes);
    doc.parts.push(Arc::new(Part {
        format: Format::Odf,
        name: Arc::from(name),
        media_type: Arc::from("application/octet-stream"),
        role: PartRole::Other,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"never run"[..]),
    }));
    doc
}

#[test]
fn a_part_a_name_says_is_a_macro_project_goes_only_into_a_macro_enabled_type() {
    for name in MACRO_NAMES {
        let model = model_with(name);
        let refused = write_with(&model, None, &options(false)).expect_err(name);
        assert_eq!(refused, WriteError::MacroProject, "{name}");
        let dropped = write_with(&model, None, &WriteOptions { drop_macros: true, ..options(false) }).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(dropped.macros_dropped, vec![name.to_owned()], "{name}");
        assert!(dropped.warnings.iter().any(|w| w.contains("macro project")), "{name}: {:?}", dropped.warnings);
    }
}

#[test]
fn a_name_that_only_looks_like_a_macro_part_is_an_ordinary_part() {
    for name in ORDINARY_NAMES {
        let model = model_with(name);
        let written = write_with(&model, None, &options(false)).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(written.macros_dropped.is_empty(), "{name}: {:?}", written.macros_dropped);
        let (back, _) = read_ok(&written.bytes);
        assert!(back.parts.iter().any(|p| &*p.name == name), "{name} rides");
    }
}

#[test]
fn a_part_a_name_says_is_a_macro_project_is_not_read_from_a_file_of_a_type_that_allows_none() {
    for name in ["vbaProject.bin", "Object 1/VBAData.xml", "vbaProjectSignature.bin"] {
        let written = write_with(&model_with(name), None, &options(true)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (back, report) = read_ok(&as_macro_free(&written.bytes));
        assert!(back.parts.iter().all(|p| &*p.name != name), "{name} is not in the model");
        assert_eq!(report.warning_count("diacraft_macro_refused"), 1, "{name}: {:?}", report.warnings);
        // The type that allows macros reads it.
        let (back, _) = read_ok(&written.bytes);
        assert!(back.parts.iter().any(|p| &*p.name == name), "{name} comes back");
    }
}
