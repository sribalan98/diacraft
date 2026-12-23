use std::sync::Arc;

use super::super::Format;
use super::*;
use crate::sheet::raw::RawAttrs;

/// A part of `format` called `name`, of the role `role`.
fn part(format: Format, name: &str, role: PartRole) -> Part {
    Part {
        format,
        name: Arc::from(name),
        media_type: Arc::from("application/octet-stream"),
        role,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"never run"[..]),
    }
}

#[test]
fn a_macro_project_is_known_by_its_name_in_any_spelling() {
    for name in [
        "vbaProject.bin",
        "VBAPROJECT.BIN",
        "VbaProject.Bin",
        "/vbaProject.bin",
        "/visio/vbaProject.bin",
        "//visio/vbaProject.bin",
        "Object 1/vbaData.xml",
        "visio/VBADATA.XML",
        "vbaProjectSignature.bin",
        "Basic/Standard/m.xml",
        "Basic/",
        "basic/x",
        "BASIC/X",
        "/Basic/z",
        "Scripts/python/x.py",
        "SCRIPTS/y",
        "META-INF/macrosignatures.xml",
        "meta-inf/MacroSignatures.xml",
        "/META-INF/macrosignatures.xml",
    ] {
        assert!(is_macro_name(name), "{name}");
        assert!(is_macro_part(&part(Format::Vsdx, name, PartRole::Other)), "{name}");
    }
}

#[test]
fn a_name_that_only_looks_like_a_macro_part_is_not_one() {
    for name in [
        "Pictures/p.png",
        "Object 1/content.xml",
        "vbaProjects.png",
        "vbaProject.bin.txt",
        "vbaProject",
        "basics/x",
        "basics/x.xml",
        "xBasic/x",
        "sub/Basic/x",
        "META-INF/documentsignatures.xml",
        "sub/META-INF/macrosignatures.xml",
        "ScriptsX/y",
        "",
        "/",
    ] {
        assert!(!is_macro_name(name), "{name}");
        assert!(!is_macro_part(&part(Format::Odf, name, PartRole::Other)), "{name}");
    }
}

#[test]
fn a_role_alone_says_a_part_is_a_macro_part() {
    for role in [PartRole::MacroProject, PartRole::MacroSignature, PartRole::MacroData] {
        assert!(is_macro_part(&part(Format::Native, "x/y.bin", role)), "{role:?}");
    }
}

#[test]
fn an_object_part_is_known_by_its_role_or_its_name_in_any_format() {
    for format in [Format::Odf, Format::Vsdx, Format::Native] {
        for role in [PartRole::Embedding, PartRole::ObjectFile, PartRole::ObjectReplacement] {
            assert!(is_object_part(&part(format, "x.bin", role)), "{format:?} {role:?}");
        }
        for name in [
            "Object 1",
            "OBJECT 1/content.xml",
            "Object 12/content.xml",
            "ObjectReplacements/Object 1",
            "objectreplacements/object 1",
            "/visio/embeddings/oleObject1.bin",
            "/VISIO/activeX/a.xml",
            "visio/Embeddings/x.bin",
        ] {
            assert!(is_object_part(&part(format, name, PartRole::Other)), "{format:?} {name}");
        }
        for name in ["Object", "Object x", "Object 1.png", "Objects/1", "sub/Object 1", "ObjectReplacementsX/1", "/visio/embeddingsX/a", ""] {
            assert!(!is_object_part(&part(format, name, PartRole::Other)), "{format:?} {name}");
        }
    }
}

#[test]
fn a_name_says_what_an_entry_is_for() {
    for (name, role) in [
        ("Thumbnails/thumbnail.png", PartRole::Thumbnail),
        ("Thumbnails/", PartRole::Other),
        ("Basic/Standard/Module1.xml", PartRole::MacroProject),
        ("Basic/", PartRole::MacroProject),
        ("basic/x", PartRole::MacroProject),
        ("Scripts/python/x.py", PartRole::MacroProject),
        ("SCRIPTS/x.py", PartRole::MacroProject),
        ("META-INF/macrosignatures.xml", PartRole::MacroSignature),
        ("meta-inf/MacroSignatures.xml", PartRole::MacroSignature),
        ("META-INF/documentsignatures.xml", PartRole::Signature),
        ("ObjectReplacements/Object 1", PartRole::ObjectReplacement),
        ("Object 1/content.xml", PartRole::ObjectFile),
        ("Object 12/", PartRole::ObjectFile),
        ("Object /content.xml", PartRole::Other),
        ("Object 1", PartRole::Other),
        ("Object x/y", PartRole::Other),
        ("Fonts/a.ttf", PartRole::Font),
        ("basics/x.xml", PartRole::Other),
        ("vbaProject.bin", PartRole::Other),
        ("Configurations2/accelerator/current.xml", PartRole::Other),
        ("manifest.rdf", PartRole::Other),
        ("", PartRole::Other),
    ] {
        assert_eq!(odf_role_of(name), role, "{name:?}");
    }
}
