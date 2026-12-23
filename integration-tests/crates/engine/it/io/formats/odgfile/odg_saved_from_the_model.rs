//! An `.odg` made from a `.diacraft` file kept in between says what the drawing says, and a save of it says that something is left out only when it is. The drawings are written by
//! hand from the standard (`odg_build.rs`), and every edit is a command.

use diacraft_doc::{Document, SectionKey, Shape};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::{Dir, Drawing, GR1, content_of, id_of, open_bytes_in, rect};

/// A page of `shapes` opened from the file `a.odg` of `dir`.
fn opened(dir: &Dir, shapes: &str) -> Session {
    open_bytes_in(dir, "a.odg", &Drawing::new().page(shapes).bytes())
}

/// The shape called `name` of the first page, at the top level or in a group of it.
fn shape<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    let page = doc.pages.get(0).unwrap();
    let members = page.shapes.iter().flat_map(|s| s.children.iter());
    page.shapes.iter().chain(members).find(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

/// The drawing read again from the file called `name`.
fn again(dir: &Dir, name: &str) -> Session {
    open_bytes_in(dir, "again.odg", &dir.read(name))
}

/// The drawing kept as a `.diacraft` file, and that file saved as `c.odg`: what the last save said.
fn through_a_diacraft_file(dir: &Dir, s: &mut Session) -> Value {
    run(s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let mut kept = Session::isolated();
    run(&mut kept, "file.open", json!({ "path": dir.path("b.diacraft") }));
    run(&mut kept, "file.save_as", json!({ "path": dir.path("c.odg") }))
}

/// The warnings of a save.
fn warnings(said: &Value) -> Vec<String> {
    said["warnings"].as_array().map_or_else(Vec::new, |list| list.iter().map(|w| w.as_str().unwrap_or_default().to_owned()).collect())
}

/// A paragraph style named by a shape and by no paragraph keeps what it says through a `.diacraft` file: the text is centred in the `.odg` made from it.
#[test]
fn a_paragraph_style_only_a_shape_names_keeps_its_alignment_through_a_diacraft_file() {
    let dir = Dir::new();
    let mut d = Drawing::new();
    d.auto =
        format!(r#"{GR1}<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#);
    let body = r#"<draw:rect draw:style-name="gr1" draw:text-style-name="P1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><text:p>Hi</text:p></draw:rect>"#;
    let mut s = open_bytes_in(&dir, "a.odg", &d.page(body).bytes());
    let align = |doc: &Document| -> Option<f64> {
        let section = shape(doc, "R").sheet.section(&SectionKey::new("Paragraph", None))?;
        section.rows.iter().next()?.cells.get("HorzAlign")?.value.as_ref()?.number()
    };
    let before = align(s.document().unwrap());
    assert_eq!(before, Some(1.0), "the text is centred as the file is opened");
    through_a_diacraft_file(&dir, &mut s);
    assert_eq!(align(again(&dir, "c.odg").document().unwrap()), before, "{}", content_of(&dir.read("c.odg")));
}

/// A text typed in place of a callout's or a dimension line's is the shape's one text in the `.odg` made from a `.diacraft` file: the text it had is not written after it.
#[test]
fn a_text_typed_on_a_callout_or_a_dimension_line_is_its_only_text_through_a_diacraft_file() {
    let kinds = [
        r#"<draw:caption draw:style-name="gr1" draw:name="Q" svg:x="4cm" svg:y="2cm" svg:width="3cm" svg:height="2cm" draw:caption-point-x="-1cm" draw:caption-point-y="3cm"><text:p>old</text:p></draw:caption>"#,
        r#"<draw:measure draw:style-name="gr1" draw:name="Q" svg:x1="2cm" svg:y1="2cm" svg:x2="6cm" svg:y2="3cm"><text:p>old</text:p></draw:measure>"#,
    ];
    for kind in kinds {
        let dir = Dir::new();
        let mut s = opened(&dir, kind);
        let id = id_of(s.document().unwrap(), 0, "Q");
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "new" }));
        through_a_diacraft_file(&dir, &mut s);
        let content = content_of(&dir.read("c.odg"));
        assert!(content.contains("new"), "{content}");
        assert!(!content.contains("old"), "the text that was replaced is written again: {content}");
    }
}

/// A drawing with a copy of a page of the file, kept as a `.diacraft` file, can be saved as an `.odg`.
#[test]
fn a_drawing_with_a_duplicated_page_is_saved_as_an_odg_from_a_diacraft_file() {
    let dir = Dir::new();
    let mut s = opened(&dir, &rect("R", (1.0, 1.0, 3.0, 2.0), "R"));
    run(&mut s, "page.duplicate", json!({ "id": 0 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let mut kept = Session::isolated();
    run(&mut kept, "file.open", json!({ "path": dir.path("b.diacraft") }));
    let said = kept.execute("file.save_as", &json!({ "path": dir.path("c.odg") }));
    assert!(said.is_ok(), "the save as an .odg: {}", said.unwrap_err());
    assert_eq!(content_of(&dir.read("c.odg")).matches("draw:master-page-name=").count(), 2);
}

/// A copy of a shape of a file that binds the drawing namespace to another prefix is saved with no warning, as the same file with the usual prefix is.
#[test]
fn a_copy_of_a_shape_is_saved_with_no_warning_whatever_prefix_the_file_uses() {
    let body = r#"<draw:custom-shape draw:style-name="gr1" draw:name="h" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 100 100" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 100 0 100 100 0 100 Z N"/></draw:custom-shape>"#;
    let usual = String::from_utf8(Drawing::new().page(body).flat_bytes()).unwrap();
    let other = usual.replace("xmlns:draw=", "xmlns:d=").replace("<draw:", "<d:").replace("</draw:", "</d:").replace(" draw:", " d:");
    for (what, text) in [("the usual prefix", usual), ("another prefix", other)] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.fodg", text.as_bytes());
        let id = id_of(s.document().unwrap(), 0, "h");
        run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
        let said = run(&mut s, "file.save", json!({ "force": true }));
        assert_eq!(warnings(&said), Vec::<String>::new(), "{what}");
    }
}

/// A copy of a callout and of a dimension line of a file that binds the drawing and SVG namespaces to other prefixes is saved into that file with what they held, as one with the usual
/// prefixes is, and a callout flipped before it is copied is saved too.
#[test]
fn a_copy_of_a_callout_or_a_dimension_line_keeps_its_attributes_whatever_prefix_the_file_uses() {
    let kinds = [
        (
            r#"<draw:caption draw:style-name="gr1" draw:name="h" svg:x="4cm" svg:y="2cm" svg:width="3cm" svg:height="2cm" draw:caption-point-x="-1cm" draw:caption-point-y="3cm"/>"#,
            "caption-point-x=",
        ),
        (
            r#"<draw:measure draw:style-name="gr1" draw:name="h" draw:class-names="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="6cm" svg:y2="3cm"/>"#,
            "class-names=",
        ),
    ];
    for ((body, held), flipped) in kinds.into_iter().flat_map(|kind| [(kind, false), (kind, true)]) {
        let usual = String::from_utf8(Drawing::new().page(body).flat_bytes()).unwrap();
        let other = usual.replace("xmlns:draw=", "xmlns:d=").replace("<draw:", "<d:").replace("</draw:", "</d:").replace(" draw:", " d:");
        let other = other.replace("xmlns:svg=", "xmlns:s=").replace(" svg:", " s:");
        for (what, text) in [("the usual prefixes", usual), ("other prefixes", other)] {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.fodg", text.as_bytes());
            let id = id_of(s.document().unwrap(), 0, "h");
            if flipped {
                run(&mut s, "shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
            }
            run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
            let said = run(&mut s, "file.save", json!({ "force": true }));
            let saved = String::from_utf8(dir.read("a.fodg")).unwrap();
            assert_eq!(warnings(&said), Vec::<String>::new(), "{what}, flipped {flipped}: {saved}");
            assert_eq!(saved.matches(held).count(), 2, "{what}, flipped {flipped}: {saved}");
        }
    }
}

/// A copy of a callout saved into its file keeps naming its paragraph style, and the save writes no paragraph style: a style the file has stays the one of its name, and a name the file
/// has no style of is given none.
#[test]
fn a_paragraph_style_a_saved_copy_names_is_not_written_by_a_save_into_the_file() {
    let caption = r#"<draw:caption draw:style-name="gr1" draw:text-style-name="P7" draw:name="h" svg:x="4cm" svg:y="2cm" svg:width="3cm" svg:height="2cm" draw:caption-point-x="-1cm" draw:caption-point-y="3cm"/>"#;
    let held = r#"<style:style style:name="P7" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#;
    for styles in [held, ""] {
        let dir = Dir::new();
        let mut d = Drawing::new();
        d.auto = format!("{GR1}{styles}");
        let mut s = open_bytes_in(&dir, "a.odg", &d.page(caption).bytes());
        let id = id_of(s.document().unwrap(), 0, "h");
        run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
        run(&mut s, "file.save", json!({}));
        let content = content_of(&dir.read("a.odg"));
        assert_eq!(content.matches(r#"style:name="P7""#).count(), usize::from(!styles.is_empty()), "{content}");
        assert_eq!(content.matches(r#"draw:text-style-name="P7""#).count(), 2, "{content}");
    }
}

/// The skew of a connector's legs is written back from a `.diacraft` file, and the save does not say that it is left out.
#[test]
fn the_skew_of_a_connector_written_back_is_not_told_as_left_out() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        r#"<draw:connector draw:style-name="gr1" draw:name="k" draw:line-skew="0.5cm" svg:x1="2cm" svg:y1="2cm" svg:x2="7cm" svg:y2="6cm" svg:d="M2000 2000h3000v4000h2000" svg:viewBox="0 0 5001 4001"/>"#,
    );
    let said = through_a_diacraft_file(&dir, &mut s);
    let content = content_of(&dir.read("c.odg"));
    assert!(content.contains(r#"draw:line-skew="0.5cm""#), "{content}");
    assert_eq!(warnings(&said), Vec::<String>::new(), "{content}");
}

/// A copied shape saved as an `.odg` and then kept as a `.diacraft` file in the same session: a save of that file as an `.odg` does not say that styles are left out, when every shape is
/// written with its own.
#[test]
fn a_style_a_save_made_is_not_told_as_left_out_by_a_later_save() {
    let dir = Dir::new();
    let mut s = opened(&dir, &rect("R", (1.0, 1.0, 3.0, 2.0), "R"));
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
    run(&mut s, "file.save", json!({}));
    let said = through_a_diacraft_file(&dir, &mut s);
    assert_eq!(warnings(&said), Vec::<String>::new());
}

/// A drawing whose file binds the drawing and SVG namespaces to other prefixes is written through a `.diacraft` file as one with the usual prefixes is: its shapes keep their own
/// elements and its connection points their directions.
#[test]
fn a_file_with_other_prefixes_keeps_its_elements_and_point_directions_through_a_diacraft_file() {
    let body = concat!(
        r#"<draw:rect draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm">"#,
        r#"<draw:glue-point draw:id="4" svg:x="5cm" svg:y="0cm" draw:escape-direction="right"/></draw:rect>"#
    );
    let usual = String::from_utf8(Drawing::new().page(body).flat_bytes()).unwrap();
    let other =
        [("xmlns:draw=", "xmlns:d="), ("xmlns:svg=", "xmlns:s="), ("<draw:", "<d:"), ("</draw:", "</d:"), (" draw:", " d:"), (" svg:", " s:")]
            .iter()
            .fold(usual.clone(), |text, (from, to)| text.replace(from, to));
    let directions = |doc: &Document| -> Vec<Vec<Option<f64>>> {
        let section = shape(doc, "R").sheet.section(&SectionKey::new("Connection", None)).expect("a connection point");
        section.rows.iter().map(|row| ["DirX", "DirY"].map(|cell| row.cells.get(cell)?.value.as_ref()?.number()).to_vec()).collect()
    };
    for (what, text) in [("the usual prefixes", usual), ("other prefixes", other)] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.fodg", text.as_bytes());
        let before = directions(s.document().unwrap());
        assert!(before.iter().flatten().flatten().any(|v| *v != 0.0), "{what}: a direction: {before:?}");
        let said = through_a_diacraft_file(&dir, &mut s);
        assert_eq!(warnings(&said), Vec::<String>::new(), "{what}");
        let content = content_of(&dir.read("c.odg"));
        assert!(content.contains("<draw:rect ") || content.contains("<d:rect "), "{what}: {content}");
        assert_eq!(directions(again(&dir, "c.odg").document().unwrap()), before, "{what}: {content}");
    }
}

/// Each sample, saved as an `.odg`, opened and kept as a `.diacraft` file, is saved as an `.odg` again: a name a shape gives its paragraph style is not given to another style.
#[test]
fn each_sample_kept_as_a_diacraft_file_is_saved_as_an_odg_again() {
    for id in ["order_process", "organization_chart", "system_overview", "office_network", "office_floor_plan"] {
        let dir = Dir::new();
        let mut s = Session::new();
        run(&mut s, "file.new", json!({ "sample": id }));
        run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        let mut opened_first = Session::new();
        run(&mut opened_first, "file.open", json!({ "path": dir.path("a.odg") }));
        through_a_diacraft_file(&dir, &mut opened_first);
    }
}
