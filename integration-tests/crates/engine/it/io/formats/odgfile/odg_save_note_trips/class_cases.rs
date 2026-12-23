use super::*;

/// Makes the `.odg` to `.diacraft` to VSDX to `.diacraft` to `.odg` crossing of one class and holds each piece of its markup, its entries and its document properties to what it was.
pub(super) fn assert_class_comes_back(class: &str, drawing: Odg, kept: Vec<&str>) {
    let source = drawing.bytes();
    let dir = Dir::new();
    dir.write("a.odg", &source);
    // A macro project goes into a macro-enabled VSDX type only (Call 17).
    let vsdx = if class == "macro project" { "c.vsdm" } else { "c.vsdx" };
    let said = trip(&dir, &["a.odg", "b.diacraft", vsdx, "d.diacraft", "e.odg"]).unwrap_or_else(|e| panic!("{class}: {e}"));
    let named = said[1]["carried"]["classes"].as_array().unwrap().iter().any(|c| c.as_str() == Some(class));
    assert!(named, "{class}: the VSDX leg names it: {}", said[1]["carried"]);
    let back = dir.read("e.odg");
    let all = format!("{}{}", crate::support::odg_build::part_of(&back, "content.xml"), crate::support::odg_build::part_of(&back, "styles.xml"));
    let was = format!("{}{}", crate::support::odg_build::part_of(&source, "content.xml"), crate::support::odg_build::part_of(&source, "styles.xml"));
    for markup in kept {
        assert!(was.contains(markup), "{class}: the source holds {markup}");
        assert!(all.contains(markup), "{class}: {markup} comes back: {all}");
    }
    if class == "fill images" {
        assert_eq!(crate::support::odg_build::part_bytes(&back, "Pictures/img1.png"), Some(png()), "{class}: the picture");
    }
    // The entries of the class, byte for byte.
    let entries: Vec<(String, Vec<u8>)> = match class {
        "unknown parts" => vec![("foo/bar.dat".to_owned(), b"0123456789".to_vec())],
        "macro project" => macro_files().into_iter().map(|(n, _, b)| (n, b)).collect(),
        _ => Vec::new(),
    };
    for (name, bytes) in entries {
        assert_eq!(crate::support::odg_build::part_bytes(&back, &name), Some(bytes), "{class}: the entry {name} comes back as it was");
    }
    if class == "document properties" {
        let meta = crate::support::odg_build::part_of(&back, "meta.xml");
        for field in [
            "<dc:title>A title</dc:title>",
            "<dc:subject>A subject</dc:subject>",
            "<meta:keyword>words</meta:keyword>",
            "<dc:description>About it</dc:description>",
        ] {
            assert!(meta.contains(field), "{class}: {field} comes back: {meta}");
        }
    }
}
