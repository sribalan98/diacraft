//! The phases of the new-shape tests: the cells, sections and text a flattened copy carries, and the text a style sheet gives it.

use super::super::flatten::TEXT_FORMAT;
use super::*;

fn row(name: &str) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.insert(CellName::new("Value"), Cell::constant(Value::from_text("1")));
    Arc::new(row)
}

fn section(name: &str, rows: &[&str]) -> Arc<Section> {
    let mut section = Section::new(name, None);
    for r in rows {
        section.rows.push(row(r));
    }
    Arc::new(section)
}

fn made(edit: &dyn Fn(&mut Shape)) -> (u16, Vec<String>, Shape) {
    let (mut s, dir) = opened(1);
    let made = s.execute("shape.drop", &json!({ "master": "rectangle", "page": 0, "x": 4.0, "y": 2.0 })).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.edit("Test edit", |doc: &mut Document| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|x| x.id == id).unwrap();
        edit(Arc::make_mut(page.shapes.get_mut(at).unwrap()));
        Ok(())
    })
    .unwrap();
    let flat = flat_of(&s, &Flattened::default()).0.unwrap();
    let _ = std::fs::remove_dir_all(dir);
    let copy = flat.doc.as_ref().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| x.id == id).unwrap().clone();
    (flat.made.lost(0, id).unwrap(), flat.notes, Shape::clone(&copy))
}

pub(super) fn cells_and_sections_are_carried_or_inert() {
    // The cells, and whether the copy holds each.
    let cells: [(&str, bool); 12] = [
        ("ResizeMode", false),
        ("TextBkgnd", true),
        ("TextBkgndTrans", true),
        ("TextDirection", true),
        ("LayerMember", true),
        ("LockMoveX", true),
        ("Comment", true),
        ("FillBkgnd", true),
        ("ShdwForegnd", true),
        ("BeginArrowSize", false),
        ("Rounding", true),
        ("ShdwPattern", true),
    ];
    let sections: [(&str, &[&str]); 11] = [
        ("Character", &["Row_1"]),
        ("Paragraph", &["Row_1"]),
        ("Tabs", &["Row_1"]),
        ("Property", &["Row_1"]),
        ("Prop", &["Row_1"]),
        ("User", &["Row_1"]),
        ("User", &["DiaCraftRoute"]),
        ("Hyperlink", &["Row_1"]),
        ("Actions", &["Row_1"]),
        ("Scratch", &["Row_1"]),
        ("Controls", &["Row_1"]),
    ];
    for (name, held) in cells {
        let value = if name == "Rounding" || name == "ShdwPattern" { "2" } else { "1" };
        let (lost, notes, copy) = made(&|shape| {
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
        });
        assert_eq!(lost, 0, "the cell {name} is no loss: {notes:?}");
        assert!(notes.is_empty(), "the cell {name} is not said: {notes:?}");
        assert_eq!(
            copy.sheet.cell(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()),
            held.then(|| value.to_owned()),
            "the cell {name} in the copy"
        );
    }
    for (name, rows) in sections {
        let (lost, notes, copy) = made(&|shape| Arc::make_mut(&mut shape.sheet).sections.push(section(name, rows)));
        assert_eq!(lost, 0, "the section {name} {rows:?}: {notes:?}");
        assert!(notes.is_empty(), "{notes:?}");
        let held: Vec<Option<String>> = copy
            .sheet
            .sections
            .iter()
            .filter(|g| g.name.as_str() == name)
            .flat_map(|g| g.rows.iter().map(|r| r.name.as_deref().map(str::to_owned)))
            .collect();
        assert_eq!(held, rows.iter().map(|r| Some((*r).to_owned())).collect::<Vec<_>>(), "the section {name} in the copy");
    }
}

pub(super) fn text_is_carried_whole() {
    // The text is carried whole: the markers of a run and its fields are no loss.
    let text = diacraft_doc::Text {
        parts: vec![diacraft_doc::TextPart::Cp(0), diacraft_doc::TextPart::Chars(Arc::from("hello")), diacraft_doc::TextPart::Cp(1)],
        ..Default::default()
    };
    let (lost, notes, copy) = made(&|shape| shape.text = Some(Arc::new(text.clone())));
    assert_eq!((lost, notes.is_empty()), (0, true), "the markers of a run");
    assert_eq!(copy.text.as_deref(), Some(&text), "the text, whole");
}

fn style(id: u32, text_link: Option<u32>, rows: bool, cells: &[&str]) -> Arc<diacraft_doc::Style> {
    let mut sheet = diacraft_doc::Sheet::default();
    sheet.links.text = text_link;
    if rows {
        let mut section = Section::new("Character", None);
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert(CellName::new("Size"), Cell::constant(Value::from_text("0.25")));
        section.rows.push(Arc::new(row));
        sheet.sections.push(Arc::new(section));
    }
    for c in cells {
        sheet.cells.insert(CellName::new(c), Cell::constant(Value::from_text("1")));
    }
    Arc::new(diacraft_doc::Style { id, sheet: Arc::new(sheet), ..diacraft_doc::Style::default() })
}

fn lost(styles: Vec<Arc<diacraft_doc::Style>>, link: Option<u32>, master: bool) -> (u16, Vec<String>) {
    let (mut s, dir) = opened(1);
    let made = s.execute("shape.drop", &json!({ "master": "rectangle", "page": 0, "x": 4.0, "y": 2.0 })).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.edit("Test edit", |doc: &mut Document| {
        for st in styles {
            doc.styles.push(st);
        }
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|x| x.id == id).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        if master {
            // The shape's master's shape holds the link, as a stencil master's does.
            let m = shape.master.unwrap();
            let masters: Vec<Arc<Master>> = doc.masters.iter().cloned().collect();
            let mut changed = Vec::new();
            for mut one in masters {
                if one.id == m {
                    let inner = Arc::make_mut(&mut one);
                    if let Some(top) = inner.shapes.get(0).cloned() {
                        let mut top = Shape::clone(&top);
                        Arc::make_mut(&mut top.sheet).links.text = link;
                        let mut list: Vec<Arc<Shape>> = vec![Arc::new(top)];
                        list.extend(inner.shapes.iter().skip(1).cloned());
                        inner.shapes = diacraft_doc::ShapeList::from_vec(list);
                    }
                }
                changed.push(one);
            }
            doc.masters = diacraft_doc::SharedVec::from_vec(changed);
        } else {
            Arc::make_mut(&mut shape.sheet).links.text = link;
        }
        Ok(())
    })
    .unwrap();
    let flat = flat_of(&s, &Flattened::default()).0.unwrap();
    let _ = std::fs::remove_dir_all(dir);
    (flat.made.lost(0, id).unwrap(), flat.notes)
}

pub(super) fn a_text_style_with_rows_is_said_once_as_text_formatting() {
    // A text style that holds the rows of a run: the loss is said, once, as text formatting.
    let (got, notes) = lost(vec![style(7, None, true, &[])], Some(7), false);
    assert_eq!(got, TEXT_FORMAT, "{notes:?}");
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("text formatting"), "{notes:?}");
}

pub(super) fn text_style_rows_through_the_masters_shape_are_said() {
    // The same through the link of the master's shape.
    let (got, notes) = lost(vec![style(7, None, true, &[])], Some(7), true);
    assert_eq!(got, TEXT_FORMAT, "{notes:?}");
}

pub(super) fn a_text_cell_with_no_rows_is_said_as_text_formatting() {
    // A cell that qualifies the text, with no rows.
    for cell in ["TextBkgnd", "TextDirection"] {
        let (got, _) = lost(vec![style(7, None, false, &[cell])], Some(7), false);
        assert_eq!(got, TEXT_FORMAT, "{cell}");
    }
}

pub(super) fn rows_in_a_style_the_chain_reaches_are_said() {
    // The rows are in a style the chain reaches: the style the shape links to is based on it.
    let (got, _) = lost(vec![style(7, Some(8), false, &[]), style(8, None, true, &[])], Some(7), false);
    assert_eq!(got, TEXT_FORMAT, "a chain");
}

pub(super) fn no_rows_no_style_no_link_and_the_root_style_lose_nothing() {
    // Nothing is lost: a style with no rows, a link that names no style, no link, and the root style whose rows are the defaults of every shape.
    for (styles, link) in [(vec![style(7, None, false, &[])], Some(7)), (Vec::new(), Some(99)), (Vec::new(), None), (Vec::new(), Some(0))] {
        let (got, notes) = lost(styles, link, false);
        assert_eq!(got, 0, "{link:?}: {notes:?}");
        assert!(notes.is_empty(), "{notes:?}");
    }
}

pub(super) fn only_sections_that_format_text_with_rows_are_said() {
    // A section of another name that holds rows, and a text section that holds none, are no formatting; the paragraph and tab sections that hold rows are.
    let section_style = |id: u32, name: &str, rows: bool| {
        let mut sheet = diacraft_doc::Sheet::default();
        let mut section = Section::new(name, None);
        if rows {
            let mut row = Row { ix: Some(0), ..Row::default() };
            row.cells.insert(CellName::new("Value"), Cell::constant(Value::from_text("1")));
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
        Arc::new(diacraft_doc::Style { id, sheet: Arc::new(sheet), ..diacraft_doc::Style::default() })
    };
    for (name, rows) in [("User", true), ("Geometry", true), ("Character", false), ("Paragraph", false), ("Tabs", false)] {
        let (got, notes) = lost(vec![section_style(7, name, rows)], Some(7), false);
        assert_eq!(got, 0, "{name}, rows {rows}: {notes:?}");
    }
    for name in ["Character", "Paragraph", "Tabs"] {
        let (got, _) = lost(vec![section_style(7, name, true)], Some(7), false);
        assert_eq!(got, TEXT_FORMAT, "{name} with a row");
    }
}

pub(super) fn a_cycle_of_links_is_followed_to_the_cap_and_says_nothing() {
    // A chain of links that goes round is followed to the cap and no further, and says nothing when no style on it holds a row.
    let (got, _) = lost(vec![style(7, Some(8), false, &[]), style(8, Some(7), false, &[])], Some(7), false);
    assert_eq!(got, 0, "a cycle");
}
