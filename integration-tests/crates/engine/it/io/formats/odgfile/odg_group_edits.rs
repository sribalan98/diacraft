//! An edit of a group of a drawing opened from an `.odg`, saved as an `.odg` again: the file holds what the session shows, and no save is refused for what DiaCraft itself put on the group.
//! The drawings are written by hand from the standard (`odg_build.rs`), and every edit is a command.

use diacraft_doc::{Document, SectionKey, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, rect};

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

/// A connector drawn to a group is saved into the file, flat or packaged, whether the group has a name or none: what the routing marks the group with is no data a person gave it.
#[test]
fn a_connector_drawn_to_a_group_is_saved_into_the_file() {
    let mut refused = Vec::new();
    for (file, name) in [("a.odg", ""), ("a.fodg", ""), ("a.fodg", r#" draw:name="G""#)] {
        let dir = Dir::new();
        let [a, b, c] = [("A", 1.0), ("B", 4.0), ("C", 12.0)].map(|(name, x)| rect(name, (x, 1.0, 2.0, 1.0), ""));
        let drawing = Drawing::new().page(&format!("<draw:g{name}>{a}{b}</draw:g>{c}"));
        let mut s = open_bytes_in(&dir, file, &if file.ends_with(".fodg") { drawing.flat_bytes() } else { drawing.bytes() });
        let group = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap().id;
        let c = id_of(s.document().unwrap(), 0, "C");
        run(&mut s, "connector.add", json!({ "from": { "id": c }, "to": { "id": group }, "page": 0 }));
        if let Err(e) = s.execute("file.save", &json!({ "force": true })) {
            refused.push(format!("{file}, group{name}: {e}"));
        }
    }
    assert!(refused.is_empty(), "{refused:#?}");
}

/// The label of a slanted connector stays level when the connector is put in a group and the file is read again.
#[test]
fn the_label_of_a_slanted_connector_stays_level_after_it_is_grouped() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        &format!(
            r#"<draw:connector draw:style-name="gr1" draw:name="k" draw:type="line" svg:x1="2cm" svg:y1="2cm" svg:x2="7cm" svg:y2="6cm" svg:d="M2000 2000 7000 6000" svg:viewBox="0 0 5001 4001"><text:p>label</text:p></draw:connector>{}"#,
            rect("R", (12.0, 12.0, 3.0, 2.0), "")
        ),
    );
    let ids = ["k", "R"].map(|name| id_of(s.document().unwrap(), 0, name));
    let turn = |doc: &Document| shape(doc, "k").sheet.cell("TxtAngle").and_then(|c| c.value.as_ref()?.number());
    run(&mut s, "shape.group", json!({ "ids": ids }));
    let session = turn(s.document().unwrap()).expect("the label is turned against its line in the session");
    assert!(session.abs() > 0.5, "{session}");
    run(&mut s, "file.save", json!({}));
    let read = turn(again(&dir, "a.odg").document().unwrap());
    assert!(read.is_some_and(|t| (t - session).abs() < 1.0e-6), "the label's turn read again: {read:?}, and {session} in the session");
}

/// A label that turns with its line in a group of the file turns with it still when the group is taken apart and the file is read again.
#[test]
fn the_label_of_a_slanted_connector_keeps_its_turn_after_its_group_is_taken_apart() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        &format!(
            r#"<draw:g draw:name="G"><draw:connector draw:style-name="gr1" draw:name="k" draw:type="line" svg:x1="2cm" svg:y1="2cm" svg:x2="7cm" svg:y2="6cm" svg:d="M2000 2000 7000 6000" svg:viewBox="0 0 5001 4001"><text:p>label</text:p></draw:connector>{}</draw:g>"#,
            rect("R", (12.0, 12.0, 3.0, 2.0), "")
        ),
    );
    let group = id_of(s.document().unwrap(), 0, "G");
    let turn = |doc: &Document| shape(doc, "k").sheet.cell("TxtAngle").and_then(|c| c.value.as_ref()?.number()).unwrap_or_default();
    run(&mut s, "shape.ungroup", json!({ "ids": [group] }));
    let session = turn(s.document().unwrap());
    run(&mut s, "file.save", json!({}));
    let read = turn(again(&dir, "a.odg").document().unwrap());
    assert!((read - session).abs() < 1.0e-6, "the label's turn read again: {read}, and {session} in the session");
}

/// A format given to the words a group shows itself is in the file: they are bold when the file is read again.
#[test]
fn a_format_given_to_the_words_of_a_group_is_saved_with_them() {
    let dir = Dir::new();
    let members = [rect("A", (1.0, 1.0, 3.0, 2.0), "a"), rect("B", (6.0, 1.0, 3.0, 2.0), "b")].concat();
    let mut s = opened(&dir, &format!(r#"<draw:g draw:name="G">{members}</draw:g>"#));
    let group = id_of(s.document().unwrap(), 0, "G");
    run(&mut s, "shape.set_text", json!({ "id": group, "text": "Words" }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "text.format", json!({ "ids": [group], "bold": true }));
    let style = |doc: &Document| {
        let section = shape(doc, "G").sheet.section(&SectionKey::new("Character", None))?;
        section.rows.iter().next()?.cells.get("Style")?.value.as_ref()?.number()
    };
    assert_eq!(style(s.document().unwrap()), Some(1.0), "the words are bold in the session");
    run(&mut s, "file.save", json!({}));
    assert_eq!(style(again(&dir, "a.odg").document().unwrap()), Some(1.0), "the words of the group are bold when the file is read again");
}
