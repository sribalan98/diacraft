//! **The text a shape holds with no paragraph or run row of its own looks in other programs as it does in
//! DiaCraft**. DiaCraft's root style centres such a paragraph and spaces its
//! lines 1.2 to the line; the markup of the shape says neither, and alone it has LibreOffice draw the words left and at a single line (measured in
//! headless 26.8.3.1: a plain rectangle's "Hello", and a Class's keyword line, `«Interface»`). So a new package says the root's two on its default
//! graphic style, which LibreOffice applies to the text of every shape and which the reader makes the root from, so DiaCraft reads the same root
//! back. The size of a run is not said there: LibreOffice takes none from the default graphic style, and a text property on it makes the reader build
//! the root's `Character` row from that property alone.

use diacraft_container::xml::El;
use diacraft_doc::{CellAddr, Document, Lookup, RowKey};
use serde_json::json;

use crate::io::check::save_check_misses::parse;
use crate::support::odg_build::{Dir, part_of};
use crate::{blank_session, run};

/// The number the root style holds in row 0 of `section`'s cell `name`.
fn root_cell(d: &Document, section: &str, name: &str) -> Option<f64> {
    match d.style(0)?.sheet.lookup(&CellAddr::in_row(section, None, RowKey::Ix(0), name)) {
        Lookup::Found(cell) => cell.value.as_ref()?.number(),
        _ => None,
    }
}

/// The attributes of `element` (`style:paragraph-properties` or `style:text-properties`) of the default graphic style of a `styles.xml`.
fn default_graphic_properties(styles: &str, element: &str) -> Option<Vec<(String, String)>> {
    fn find<'a>(el: &'a El, name: &str, out: &mut Vec<&'a El>) {
        if el.name == name {
            out.push(el);
        }
        for kid in el.elements() {
            find(kid, name, out);
        }
    }
    let root = parse(styles);
    let mut defaults = Vec::new();
    find(&root, "style:default-style", &mut defaults);
    let graphic = defaults.into_iter().find(|d| d.attr("style:family") == Some("graphic"))?;
    graphic.elements().find(|e| e.name == element).map(|e| e.attrs.clone())
}

#[test]
fn a_new_odg_says_the_roots_alignment_and_line_spacing_on_its_default_graphic_style() {
    let mut s = blank_session();
    let dir = Dir::new();
    let path = dir.path("root.odg");
    let said = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    let styles = part_of(&dir.read("root.odg"), "styles.xml");
    let paragraph = default_graphic_properties(&styles, "style:paragraph-properties").expect("a default graphic style with paragraph properties");
    assert!(default_graphic_properties(&styles, "style:text-properties").is_none(), "no run size is said on the default graphic style: {styles}");
    let value = |attrs: &[(String, String)], name: &str| attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
    assert_eq!(value(&paragraph, "fo:text-align").as_deref(), Some("center"), "the root centres a paragraph");
    assert_eq!(value(&paragraph, "fo:line-height").as_deref(), Some("120%"), "the root spaces the lines 1.2 to the line");
    // DiaCraft reads the same root back.
    let mut back = diacraft_engine::Session::new();
    run(&mut back, "file.open", json!({ "path": path }));
    let (had, now) = (crate::draw::shapes::edit::doc(&s), crate::draw::shapes::edit::doc(&back));
    for (section, name) in [("Paragraph", "HorzAlign"), ("Paragraph", "SpLine")] {
        let (was, is) = (root_cell(had, section, name), root_cell(now, section, name));
        assert!(was.is_some() && is.is_some_and(|v| (v - was.unwrap_or(f64::NAN)).abs() < 1e-9), "{section}.{name}: {was:?} read back as {is:?}");
    }
    // A save of what was read is no edit, and the default style is not made twice.
    let second = run(&mut back, "file.save", json!({}));
    assert_eq!(second["edited"], json!(false), "{second}");
}
