//! What a drawing holds beside its pages, masters and style sheets, as `drawing.compare` lists it: one item for each thing that changed, under its name, and
//! nothing for what is only view.

use diacraft_doc::{Cell, CellAddr, Document, RawAttrs, RawElement, RawNode, Style};
use diacraft_engine::Session;
use diacraft_engine::diff::{self, Request};
use serde_json::{Value, json};
use std::sync::Arc;

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// A drawing with one rectangle.
fn drawing() -> (Session, u32) {
    let mut s = blank_session();
    let rect = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    (s, rect)
}

/// The words of the items that tell how the drawing on view differs from `older`.
fn told_since(s: &Session, older: &Document) -> Vec<String> {
    diff::compare(doc(s), older, ("B", "A"), &Request::default()).items.into_iter().map(|item| item.words).collect()
}

/// Writes 1 into a cell of the drawing's own sheet, as a file may hold it: `sheet.set_cell` adds neither of these cells to a sheet without it.
fn view_cell(s: &mut Session, name: &str) {
    s.edit("test: view cell", |d| {
        Arc::make_mut(&mut d.sheet).set_cell(&CellAddr::direct(name), Cell::number(1.0)).unwrap();
        Ok(())
    })
    .unwrap();
}

/// Turns the box `word` of Protect Document on, as a file holds it: the drawing's settings hold an element of that name with 1.
fn protect(s: &mut Session, word: &str) {
    s.edit("test: protect", |d| {
        let child = RawNode::Element(RawElement { name: Arc::from(word), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from("1"))] });
        let settings = d
            .passthrough
            .nodes_mut()
            .iter_mut()
            .find_map(|p| if let RawNode::Element(el) = &mut p.node { (&*el.name == "DocumentSettings").then_some(el) } else { None });
        match settings {
            Some(el) => el.children.push(child),
            None => d
                .passthrough
                .push(0, RawNode::Element(RawElement { name: Arc::from("DocumentSettings"), attrs: RawAttrs::new(), children: vec![child] })),
        }
        Ok(())
    })
    .unwrap();
}

/// Makes a style named `Notes` and has the drawing's settings give it to new shapes, as a file holds it: an attribute of `DocumentSettings` with the style's `ID`.
fn default_line_style(s: &mut Session) {
    s.edit("test: default style", |d| {
        let name: Arc<str> = Arc::from("Notes");
        d.add_style(Style { id: 90, name: Some(name.clone()), name_u: Some(name), ..Style::default() }).unwrap();
        let mut attrs = RawAttrs::new();
        attrs.push("DefaultLineStyle", "90");
        let settings = d
            .passthrough
            .nodes_mut()
            .iter_mut()
            .find_map(|p| if let RawNode::Element(el) = &mut p.node { (&*el.name == "DocumentSettings").then_some(el) } else { None });
        match settings {
            Some(el) => {
                for (name, value) in el.attrs.iter().filter(|(name, _)| *name != "DefaultLineStyle") {
                    attrs.push(name, value);
                }
                el.attrs = attrs;
            }
            None => d.passthrough.push(0, RawNode::Element(RawElement { name: Arc::from("DocumentSettings"), attrs, children: Vec::new() })),
        }
        Ok(())
    })
    .unwrap();
}

/// Gives the second column of the imported data set another width and place, and hides it.
fn arrange_columns(s: &mut Session) {
    run(s, "data.columns", json!({"set": 1, "column": "Name", "width": 240, "order": 0, "visible": false}));
}

/// A text file of two rows imported into the drawing.
fn import(s: &mut Session, dir: &Dir) {
    let path = dir.write("parts.csv", b"Id,Name\n1,Pump\n2,Valve\n");
    run(s, "data.import", json!({"kind": "csv", "path": path}));
}

#[test]
fn each_thing_held_beside_the_pages_is_one_item_under_its_name() {
    let dir = Dir::new();
    let (mut s, _) = drawing();
    let mut wrong = Vec::new();
    let mut check = |s: &Session, older: &Document, name: &str| {
        let words = told_since(s, older);
        let wanted = format!("Document \u{b7} {name} changed");
        if words.iter().filter(|w| **w == wanted).count() != 1 {
            wrong.push(format!("{wanted:?} is not told once in {words:?}"));
        }
    };

    let older = doc(&s).clone();
    run(&mut s, "file.set_print_header_footer", json!({"header_left": "Draft"}));
    check(&s, &older, "Header and footer");

    let older = doc(&s).clone();
    run(&mut s, "shapedata.set_add", json!({"name": "Costs"}));
    check(&s, &older, "Shape data sets");

    let older = doc(&s).clone();
    run(&mut s, "process.import_rules", json!({"from": "diacraft"}));
    check(&s, &older, "Check Diagram rule sets");

    let older = doc(&s).clone();
    import(&mut s, &dir);
    check(&s, &older, "Data sets");

    let older = doc(&s).clone();
    arrange_columns(&mut s);
    check(&s, &older, "Data sets");

    let older = doc(&s).clone();
    run(&mut s, "data.columns", json!({"set": 1, "column": "Name", "lang_id": "fr-FR"}));
    check(&s, &older, "Data sets");

    let older = doc(&s).clone();
    run(&mut s, "snap.set", json!({"grid": false}));
    check(&s, &older, "Snap & Glue options");

    let older = doc(&s).clone();
    run(&mut s, "snap.set", json!({"dynamic_grid": false}));
    check(&s, &older, "Dynamic Grid");

    let older = doc(&s).clone();
    default_line_style(&mut s);
    check(&s, &older, "Default styles");

    let older = doc(&s).clone();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    check(&s, &older, "Themes");

    let older = doc(&s).clone();
    protect(&mut s, "ProtectStyles");
    check(&s, &older, "Protect Document");

    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn what_only_changes_how_the_drawing_is_looked_at_is_no_change() {
    let (mut s, _) = drawing();
    let older = doc(&s).clone();
    run(&mut s, "comment.markers", json!({"show": false}));
    view_cell(&mut s, "ViewMarkup");
    view_cell(&mut s, "PreviewQuality");
    assert_eq!(told_since(&s, &older), Vec::<String>::new());
}

#[test]
fn a_drawing_that_holds_all_of_these_is_the_same_as_its_own_saved_file() {
    let dir = Dir::new();
    for extension in ["vsdx", "diacraft"] {
        let (mut s, rect) = drawing();
        run(&mut s, "file.set_print_header_footer", json!({"header_left": "Draft"}));
        run(&mut s, "shapedata.set_add", json!({"name": "Costs"}));
        run(&mut s, "process.import_rules", json!({"from": "diacraft"}));
        import(&mut s, &dir);
        arrange_columns(&mut s);
        run(&mut s, "snap.set", json!({"grid": false, "dynamic_grid": false}));
        default_line_style(&mut s);
        run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
        protect(&mut s, "ProtectStyles");
        run(&mut s, "sheet.add_section", json!({"document": true, "section": "User"}));
        run(&mut s, "sheet.add_row", json!({"document": true, "section": "User", "name": "Tint"}));
        run(&mut s, "sheet.set_cell", json!({"document": true, "cell": "User.Tint", "formula": "RGB(255,0,0)"}));
        run(&mut s, "sheet.set_cell", json!({"id": rect, "cell": "FillForegnd", "formula": "TheDoc!User.Tint"}));
        let path = dir.path(&format!("own.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let answer: Value = run(&mut s, "drawing.compare", json!({"other": path}));
        assert_eq!(answer["same"], true, "{extension}: nothing changed since the save: {answer:#}");
    }
}
