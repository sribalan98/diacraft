use std::sync::Arc;

use diacraft_doc::{Document, Format, MAX_SHAPE_DEPTH, Master, Page, Part, PartRole, RawAttrs, Rel, Shape, SharedVec, VSDX_OBJECT_FOLDERS, VsdxHeld};

use super::super::tests::{chain, group, list_of};
use super::super::{MAX_STEPS, TOO_BIG};
use super::{each_shape_within, without_objects};

/// The package's folder of embedded objects, and the package's own folder above it.
fn folders() -> (&'static str, &'static str) {
    let embeddings = VSDX_OBJECT_FOLDERS[0];
    (embeddings, embeddings.trim_end_matches("embeddings/"))
}

/// The embedded object of a VSDX package at `name` (a part name, decoded as the package reader gives it).
fn embedding(name: &str) -> Arc<Part> {
    Arc::new(Part {
        format: Format::Vsdx,
        name: Arc::from(name),
        media_type: Arc::from("application/vnd.openxmlformats-officedocument.oleObject"),
        role: PartRole::Embedding,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"object"[..]),
    })
}

/// A relationship of the first page, with `target` as the relationships part writes it.
fn page_row(id: &str, target: &str) -> Rel {
    Rel {
        source: Arc::from(format!("{}pages/page1.xml", folders().1)),
        id: Arc::from(id),
        kind: Arc::from("http://schemas.openxmlformats.org/officeDocument/2006/relationships/oleObject"),
        target: Arc::from(target),
        external: false,
    }
}

/// A relationship's target is a URI, so a part whose name holds a space is named with `%20` by every relationship that leads to it (OPC: the
/// target is resolved and percent-decoded, `diacraft_opc::name::resolve`). When the objects are left out of an `.odg`, every relationship that
/// led to one of them goes with it, however its target is written.
#[test]
fn the_relationships_to_the_objects_left_out_go_whatever_way_their_targets_are_written() {
    let mut doc = Document::empty();
    let (embeddings, _) = folders();
    doc.parts = SharedVec::from_vec(vec![embedding(&format!("{embeddings}oleObject1.bin")), embedding(&format!("{embeddings}ole Object2.bin"))]);
    doc.vsdx = Some(Arc::new(VsdxHeld {
        rels: vec![page_row("rId1", "../embeddings/oleObject1.bin"), page_row("rId2", "../embeddings/ole%20Object2.bin")],
        ..VsdxHeld::default()
    }));
    let (out, left) = without_objects(&doc, Format::Odf).unwrap().expect("two objects of a VSDX package are left out of an .odg");
    assert_eq!(left.parts, 2, "both objects' parts went");
    let kept: Vec<String> = out.vsdx.as_ref().map(|held| held.rels.iter().map(|r| format!("{} -> {}", r.id, r.target)).collect()).unwrap_or_default();
    assert!(kept.is_empty(), "relationships kept that lead to a part that went: {kept:?}");
}

/// The `ID`s of the shapes `each_shape_within` visits, in the order it visits them, and what it returns.
fn visited(doc: &Document, masters: bool, max: u64) -> (Vec<u32>, Result<u64, &'static str>) {
    let mut ids = Vec::new();
    let result = each_shape_within(doc, masters, max, |shape| ids.push(shape.id));
    (ids, result)
}

/// A drawing of one page that holds `shapes` and no master.
fn page_of(shapes: Vec<Shape>) -> Document {
    let mut page = Page::new(1, "Page-1");
    page.shapes = list_of(shapes);
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn each_shape_visits_a_shape_then_its_members_then_the_next_and_refuses_past_the_count_before_it_visits() {
    let mut doc = page_of(vec![Shape::new(1), group(2, vec![Shape::new(3), group(4, vec![Shape::new(5)])]), Shape::new(6)]);
    doc.masters.push(Arc::new(Master { id: 1, shapes: list_of(vec![Shape::new(7)]), ..Master::default() }));
    assert_eq!(visited(&doc, true, 7), (vec![1, 2, 3, 4, 5, 6, 7], Ok(7)));
    assert_eq!(visited(&doc, false, 6), (vec![1, 2, 3, 4, 5, 6], Ok(6)), "the masters' shapes are left");
    assert_eq!(visited(&doc, true, 6), (vec![1, 2, 3, 4, 5, 6], Err(TOO_BIG)), "the seventh is refused before it is visited");
    assert_eq!(visited(&doc, true, 3), (vec![1, 2, 3], Err(TOO_BIG)));
}

#[test]
fn each_shape_refuses_a_group_past_the_depth_of_the_model_after_it_visits_the_deepest_it_allows() {
    let most = u32::try_from(MAX_SHAPE_DEPTH).unwrap();
    assert_eq!(visited(&page_of(vec![chain(most)]), false, MAX_STEPS).1, Ok(u64::from(most)));
    let (ids, result) = visited(&page_of(vec![chain(most + 1)]), false, MAX_STEPS);
    assert_eq!(result, Err(TOO_BIG));
    assert_eq!(ids, (1..=most).collect::<Vec<_>>(), "the group at the deepest level is visited, its member is not");
}

/// How many parts of a macro project and how many of objects `hold` counts in a drawing that holds one part of `format` called `name`, with no role.
fn counted(format: Format, name: &str) -> (usize, usize) {
    let mut doc = Document::empty();
    doc.parts = SharedVec::from_vec(vec![Arc::new(Part {
        format,
        name: Arc::from(name),
        media_type: Arc::from("application/octet-stream"),
        role: PartRole::Other,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"never run"[..]),
    })]);
    let held = super::hold(&doc).unwrap();
    (held.macro_parts, held.object_parts)
}

#[test]
fn a_name_says_a_part_is_a_macro_project_in_any_spelling_and_in_any_format() {
    let macro_names = [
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
    for name in macro_names {
        for format in [Format::Odf, Format::Vsdx, Format::Native] {
            assert_eq!(counted(format, name).0, 1, "{format:?} {name}");
        }
    }
    let ordinary = [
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
        "",
    ];
    for name in ordinary {
        for format in [Format::Odf, Format::Vsdx, Format::Native] {
            assert_eq!(counted(format, name).0, 0, "{format:?} {name}");
        }
    }
}

#[test]
fn a_name_says_a_part_is_a_file_of_an_object_in_any_format() {
    let object_names = [
        "Object 1",
        "Object 12/content.xml",
        "ObjectReplacements/Object 1",
        "/visio/embeddings/oleObject1.bin",
        "/VISIO/Embeddings/x.bin",
        "visio/activeX/activeX1.xml",
    ];
    for name in object_names {
        for format in [Format::Odf, Format::Vsdx, Format::Native] {
            assert_eq!(counted(format, name).1, 1, "{format:?} {name}");
        }
    }
    for name in ["Object", "Object x", "Object 1.png", "Objects/1", "/visio/embeddingsX/a", "Pictures/a.png", ""] {
        for format in [Format::Odf, Format::Vsdx, Format::Native] {
            assert_eq!(counted(format, name).1, 0, "{format:?} {name}");
        }
    }
}
