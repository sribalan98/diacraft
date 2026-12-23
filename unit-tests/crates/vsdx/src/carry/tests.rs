use super::*;
use diacraft_doc::{is_macro_name, odf_role_of};

#[test]
fn entry_names_that_reach_outside_a_package_are_not_names() {
    for bad in [
        "",
        "/",
        "/abs",
        "..",
        "../x",
        "a/../b",
        "a/..",
        "a//b",
        "a\\b",
        "C:x",
        "c:/x",
        "x\u{0}y",
        "./x",
        "mimetype",
        "Content.XML",
        "META-INF/manifest.xml",
        "diacraft/x",
        "DiaCraft/",
        "DIACRAFT",
        // The two parts a package takes from the model are names only as the package spells them.
        "Meta.xml",
        "SETTINGS.XML",
        "meta.xml/",
    ] {
        assert!(!odf_entry_name_ok(bad), "{bad:?}");
    }
    for good in [
        "meta.xml",
        "settings.xml",
        "Object 1/content.xml",
        "Object 1/",
        "Basic/Standard/Module1.xml",
        "Pictures/a b.png",
        "META-INF/documentsignatures.xml",
        "ObjectReplacements/Object 1",
        "..a",
        "a..",
        "a.b/c",
    ] {
        assert!(odf_entry_name_ok(good), "{good:?}");
    }
    assert!(!odf_entry_name_ok(&"x".repeat(MAX_ENTRY_NAME_BYTES + 1)));
    assert!(odf_entry_name_ok(&"x".repeat(MAX_ENTRY_NAME_BYTES)));
}

#[test]
fn a_macro_project_is_known_by_its_name_in_any_case_and_a_role_is_made_from_the_name() {
    use diacraft_doc::PartRole;
    for name in [
        "Basic/Standard/m.xml",
        "Basic/",
        "Scripts/python/x.py",
        "basic/x",
        "BASIC/X",
        "SCRIPTS/y",
        "META-INF/macrosignatures.xml",
        "meta-inf/MacroSignatures.xml",
    ] {
        assert!(is_macro_name(name), "{name}");
    }
    for name in ["Pictures/p.png", "Object 1/content.xml", "basics/x", "xBasic/x", "META-INF/documentsignatures.xml", "ScriptsX/y", ""] {
        assert!(!is_macro_name(name), "{name}");
    }
    for (name, role) in [
        ("Basic/x.xml", PartRole::MacroProject),
        ("Scripts/x.py", PartRole::MacroProject),
        ("META-INF/macrosignatures.xml", PartRole::MacroSignature),
        ("META-INF/documentsignatures.xml", PartRole::Signature),
        ("Thumbnails/thumbnail.png", PartRole::Thumbnail),
        ("Thumbnails/", PartRole::Other),
        ("ObjectReplacements/Object 1", PartRole::ObjectReplacement),
        ("Object 12/content.xml", PartRole::ObjectFile),
        ("Object /x", PartRole::Other),
        ("Object 1", PartRole::Other),
        ("Fonts/a.ttf", PartRole::Font),
        ("Pictures/p.png", PartRole::Other),
    ] {
        assert_eq!(odf_role_of(name), role, "{name}");
    }
}

#[test]
fn only_a_part_under_the_folder_of_diacraft_is_one_of_its_own() {
    for name in ["/diacraft/blob1.bin", "/DiaCraft/Blob2.XML", "/diacraft/sub/x.png"] {
        assert!(is_blob_target(name), "{name}");
    }
    for name in [
        "/visio/pages/page1.xml",
        "/visio/document.xml",
        "/diacraft/",
        "/diacraft",
        "/diacraft/_rels/blob1.bin.rels",
        "/diacraftx/blob1.bin",
        "diacraft/blob1.bin",
        "/x/diacraft/blob1.bin",
        "",
    ] {
        assert!(!is_blob_target(name), "{name}");
    }
}

#[test]
fn a_native_part_may_be_named_as_an_odf_reserved_entry_but_not_outside_the_package() {
    assert!(native_entry_name_ok("content.xml") && native_entry_name_ok("extras/x.bin"));
    for bad in ["", "..", "../x", "/x", "a\\b", "c:\\x"] {
        assert!(!native_entry_name_ok(bad), "{bad:?}");
    }
}

#[test]
fn a_content_type_is_a_media_type_or_octet_stream() {
    assert_eq!(content_type_of("image/png"), "image/png");
    assert_eq!(content_type_of("application/vnd.sun.star.basic"), "application/vnd.sun.star.basic");
    for bad in ["", "x", "a/b/c", "a b/c", "text/xml; charset=utf-8", "/x", "x/", "a/\u{1}"] {
        assert_eq!(content_type_of(bad), "application/octet-stream", "{bad:?}");
    }
}

#[test]
fn a_text_attribute_round_trips_what_xml_cannot_hold() {
    for text in ["plain", "", "a \"quoted\" <name>", "ctrl\u{1}char", "ünï"] {
        let mut el = El { name: "x".into(), attrs: Vec::new(), children: Vec::new() };
        put_text(&mut el, "name", text);
        assert_eq!(get_text(&el, "name").as_deref(), Some(text), "{text:?}");
    }
}
