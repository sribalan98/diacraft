//! Ours: a fill whose pattern is a master (`FillPattern` 254, `USE("<name>")`) is written as a bitmap fill of the tile, which the engine draws and passes in
//! [`WriteOptions::pattern_tiles`]: a `draw:fill-image` of DiaCraft's own in `office:styles`, its picture in `Pictures/`, and `style:repeat` from the pattern's mode; the formula and the master
//! ride in DiaCraft's data, so DiaCraft reads its own pattern back. A line whose pattern is a master is written solid, and the save says so. Every input is built in code.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Master, Shape, Value};
use diacraft_odg::{Limits, PatternTile, SaveNote, TileRepeat, WriteOptions, read, write_with};

use crate::write::model::document::model_write::blank;
use crate::write::model::plan::model_safe::part;
use crate::write::plan::write_core::shape_mut;

/// The bytes of a small PNG: what the engine would draw. The writer takes them as they are.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
    0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x60, 0x60, 0xF8, 0x0F,
    0x00, 0x01, 0x04, 0x01, 0x00, 0x5F, 0xE5, 0xC3, 0x4B, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn put(shape: &mut Shape, name: &str, cell: Cell) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
}

/// A drawing with one rectangle whose `cell` is `USE("Gx1")` (value 254), and a master `Gx1` of `flags`.
fn patterned(cell: &str, flags: u32) -> Document {
    let mut doc = blank(1);
    let shape = shape_mut(&mut doc, 0, 1);
    put(shape, cell, Cell::with_formula("USE(\"Gx1\")", Some(Value::from_text("254"))));
    put(shape, "FillForegnd", Cell::constant(Value::from_text("#ff0000")));
    let master = Master {
        id: 1,
        name: Some(Arc::from("Gx1")),
        name_u: Some(Arc::from("Gx1")),
        unique_id: Some(Arc::from("{D1AC0000-0000-4000-8000-0000000000AA}")),
        pattern_flags: Some(flags),
        ..Master::default()
    };
    doc.add_master(master).unwrap();
    doc
}

fn tile(repeat: TileRepeat) -> PatternTile {
    PatternTile { name: "Gx1".to_owned(), png: Arc::from(PNG), repeat, width: 0.5, height: 0.25 }
}

fn saved(doc: &Document, tiles: Vec<PatternTile>) -> diacraft_odg::Written {
    let options = WriteOptions { pattern_tiles: tiles, ..WriteOptions::default() };
    write_with(doc, None, &options).unwrap_or_else(|e| panic!("the save was refused: {e}"))
}

fn formula_of(doc: &Document, cell: &str) -> (Option<String>, Option<String>) {
    let shape = doc.pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap();
    let found = shape.sheet.cell(cell);
    let formula = found.and_then(|c| match &c.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    });
    (formula, found.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()))
}

/// The package's parts, by name, with their bytes.
fn parts_of(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let package = diacraft_odg::Package::read(bytes, &Limits::default()).unwrap();
    package.entries().filter(|e| !e.folder).map(|e| (e.name.clone(), package.part(&e.name).unwrap_or_default().to_vec())).collect()
}

#[test]
fn a_fill_pattern_is_one_bitmap_fill_of_the_tile_with_the_repeat_its_mode_says_and_reads_back_as_the_use() {
    for (flags, repeat, word) in [(4, TileRepeat::Repeat, "repeat"), (4100, TileRepeat::Centre, "no-repeat"), (8196, TileRepeat::Stretch, "stretch")]
    {
        let doc = patterned("FillPattern", flags);
        let written = saved(&doc, vec![tile(repeat)]);
        let content = part(&written.bytes, "content.xml").unwrap();
        let styles = part(&written.bytes, "styles.xml").unwrap();
        assert!(content.contains("draw:fill=\"bitmap\""), "flags {flags}: a bitmap fill: {content}");
        assert!(content.contains(&format!("style:repeat=\"{word}\"")), "flags {flags}: {word}");
        let name = content.split("draw:fill-image-name=\"").nth(1).and_then(|r| r.split('"').next()).expect("the fill names its image").to_owned();
        assert!(name.starts_with("DiaCraft_20_tile_20_"), "{name}");
        // One definition in `office:styles`, and its picture in the package with exactly the tile's bytes.
        assert_eq!(styles.matches("<draw:fill-image ").count(), 1, "{styles}");
        let image = styles.split("<draw:fill-image ").nth(1).and_then(|r| r.split("/>").next()).unwrap().to_owned();
        let href = image
            .split(":href=\"")
            .nth(1)
            .and_then(|r| r.split('"').next())
            .unwrap_or_else(|| panic!("the image names its picture: {image}"))
            .to_owned();
        assert!(parts_of(&written.bytes).iter().any(|(n, b)| *n == href && b.as_slice() == PNG), "{href} is in the package with the tile's bytes");
        let manifest = part(&written.bytes, "META-INF/manifest.xml").unwrap();
        assert!(manifest.contains(&format!("manifest:full-path=\"{href}\"")), "the picture has a manifest row");
        // DiaCraft reads its own pattern back: the formula and the master's flags.
        let (back, _) = read(&written.bytes, &Limits::default()).unwrap();
        assert_eq!(formula_of(&back, "FillPattern"), (Some("USE(\"Gx1\")".to_owned()), Some("254".to_owned())), "flags {flags}");
        assert_eq!(back.masters.iter().find(|m| m.name_u.as_deref() == Some("Gx1")).and_then(|m| m.pattern_flags), Some(flags));
    }
}

/// A damaged package whose manifest lists a tile's picture and holds no entry for it gets the picture back **under the row it has**, not a second one.
#[test]
fn a_tile_the_manifest_lists_and_the_package_lacks_gets_one_row_only() {
    let patterned_file = saved(&patterned("FillPattern", 4), vec![tile(TileRepeat::Repeat)]);
    let name =
        parts_of(&patterned_file.bytes).into_iter().map(|(n, _)| n).find(|n| n.starts_with("Pictures/DiaCraft_tile_")).expect("the tile's picture");
    // A drawing with no pattern whose manifest lists the tile's picture, which the package does not hold.
    let plain = saved(&blank(1), Vec::new());
    let entries: Vec<(String, Vec<u8>)> = parts_of(&plain.bytes)
        .into_iter()
        .filter(|(n, _)| n != "mimetype")
        .map(|(n, data)| {
            if n != "META-INF/manifest.xml" {
                return (n, data);
            }
            let row = format!(r#"<manifest:file-entry manifest:full-path="{name}" manifest:media-type="image/png"/></manifest:manifest>"#);
            (n, String::from_utf8(data).unwrap().replace("</manifest:manifest>", &row).into_bytes())
        })
        .collect();
    let o = crate::write::plan::write_core::open_bytes(crate::support::build::write(Some(crate::support::build::DRAWING), &entries));
    // A new shape with the pattern, so that the save writes the tile's definition and adds its picture.
    let source = patterned("FillPattern", 4);
    let mut doc = o.doc.clone();
    for master in &source.masters {
        doc.add_master(Master::clone(master)).unwrap();
    }
    let mut new = Shape::clone(source.pages.get(0).unwrap().shapes.get(0).unwrap());
    new.id = o.index.next_id(0).unwrap();
    new.name = Some(Arc::from("Patterned"));
    new.name_u = Some(Arc::from("Patterned"));
    crate::write::shapes::write_new::push_shape(&mut doc, new);
    let options = WriteOptions { pattern_tiles: vec![tile(TileRepeat::Repeat)], ..WriteOptions::default() };
    let done = write_with(&doc, Some(&diacraft_odg::OriginalPackage { bytes: &o.bytes, index: &o.index }), &options)
        .unwrap_or_else(|e| panic!("the save was refused: {e}"));
    let manifest = part(&done.bytes, "META-INF/manifest.xml").unwrap();
    assert_eq!(manifest.matches(&name).count(), 1, "one row for the picture: {manifest}");
    assert!(parts_of(&done.bytes).iter().any(|(n, _)| *n == name), "the picture is back");
}

#[test]
fn a_fill_pattern_with_no_tile_given_keeps_its_formula_and_writes_no_bitmap() {
    // On save: a `USE` that names no master is kept, and no picture is made up for it.
    let doc = patterned("FillPattern", 4);
    let written = saved(&doc, Vec::new());
    let content = part(&written.bytes, "content.xml").unwrap();
    assert!(!content.contains("draw:fill=\"bitmap\""));
    let (back, _) = read(&written.bytes, &Limits::default()).unwrap();
    assert_eq!(formula_of(&back, "FillPattern"), (Some("USE(\"Gx1\")".to_owned()), Some("254".to_owned())));
}

#[test]
fn a_line_pattern_is_a_solid_stroke_the_save_names_and_the_formula_comes_back() {
    let doc = patterned("LinePattern", 65);
    let written = saved(&doc, Vec::new());
    let content = part(&written.bytes, "content.xml").unwrap();
    assert!(content.contains("draw:stroke=\"solid\""), "a solid stroke for another program: {content}");
    assert!(
        written.notes.iter().any(|n| matches!(n, SaveNote::LinePatternSolid { shape: 1, .. })),
        "the save says the line pattern is solid in the file: {:?}",
        written.notes
    );
    let (back, _) = read(&written.bytes, &Limits::default()).unwrap();
    assert_eq!(formula_of(&back, "LinePattern"), (Some("USE(\"Gx1\")".to_owned()), Some("254".to_owned())));
}
